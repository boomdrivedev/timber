//! timber's own `cloudflare_workers` definition, its runs run whole with
//! the real bun, tar and git against a stand-in wrangler on disk: a
//! package of the test's own that the site's lockfile fixes by its path,
//! so `bun install` puts it in place with no network, and that keeps one
//! Worker's deployments in a file. Each test commits a scratch repository
//! that holds the site, publishes a version of that commit into a layout
//! of its own, and applies and reads it through the target over timber's
//! own definition. So the script that marks a finished deploy and the one
//! that reads the mark are each proven here, and what timber does around
//! them by the library's unit tests
//! (timber-meets-each-system-through-an-adapter,
//! timbers-unit-tests-answer-each-program-with-a-stand-in). Needs the
//! shell's bun, tar and git, so it is in the tools layer.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use serde_json::{json, Value};
use tempfile::TempDir;
use timber_command::profiles::store::layout::Layout;
use timber_command::profiles::target::adapter::{cloudflare_workers, Adapter};
use timber_command::profiles::target::{shipped, Reaching};
use timber_seams::{
    ChannelId, ChannelName, ComponentName, Digest, Given, Installation, InstallationName,
    RepositoryName, Running, Seam, SeamError, SeamResult, Source, Target, Verified,
};

use crate::handed;
use crate::nix_cache::publish_in;
use crate::scratch::{self, on_path, Repo};

/// The component the version is of, its archive, and the installation's
/// credential holding the token.
const COMPONENT: &str = "site";
const ARCHIVE: &str = "site.tar.gz";
const CREDENTIAL: &str = "CLOUDFLARE_SITES";
const TOKEN: &str = "cf-token-1a2b3c";

/// The stand-in wrangler. The world's folder, `at`, holds `worker.json`, or the
/// file of the name that the site's `wrangler.json` gives where it has one,
/// the Worker's versions and its deployments, the newest first, and no
/// file where there is no Worker; `asked`, each run's arguments; and
/// `domain-taken` and `behind`, where a test sets them: a deploy that
/// fails once the traffic moved, and one whose deployment Cloudflare does
/// not list yet. It answers in wrangler's own words and forms.
const WRANGLER: &str = r#"#!/usr/bin/env node
import { appendFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";

const args = process.argv.slice(2);
appendFileSync(`${at}/asked`, `${JSON.stringify(args)}\n`);
const fail = (words) => {
  console.error(words);
  process.exit(1);
};
if (process.env.CLOUDFLARE_API_TOKEN !== token) fail("Authentication error [code: 10000]");

const named = existsSync("wrangler.json") ? JSON.parse(readFileSync("wrangler.json", "utf8")).name : "worker";
const file = `${at}/${named}.json`;
const worker = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : undefined;
const option = (name) => args[args.indexOf(name) + 1];
const deployed = (to, version_id, message) => {
  const minute = String(to.deployments.length).padStart(2, "0");
  to.deployments.unshift({
    id: `deployment-${minute}`,
    created_on: `2026-12-22T21:${minute}:00.123456Z`,
    annotations: { "workers/message": message },
    versions: [{ version_id, percentage: 100 }],
  });
  writeFileSync(file, JSON.stringify(to));
};

const absent = "This Worker does not exist on your account. [code: 10007]";
const command = args.slice(0, 2).join(" ");
if (args[0] === "deploy") {
  if (!existsSync(`${option("--assets")}/index.html`)) fail("the assets hold no index.html");
  const to = worker ?? { versions: {}, deployments: [] };
  const id = `version-${Object.keys(to.versions).length + 1}`;
  if (existsSync(`${at}/behind`)) process.exit(0);
  to.versions[id] = {
    id,
    annotations: { "workers/tag": option("--tag"), "workers/message": option("--message") },
  };
  deployed(to, id, option("--message"));
  if (existsSync(`${at}/domain-taken`)) fail("The custom domain is already in use. [code: 100117]");
} else if (!worker) {
  fail(absent);
} else if (command === "deployments status") {
  console.log(JSON.stringify(worker.deployments[0], null, 2));
} else if (command === "versions view") {
  console.log(JSON.stringify(worker.versions[args[2]], null, 2));
} else if (command === "versions deploy") {
  const [id, percentage] = args[2].split("@");
  if (percentage !== "100%" || !worker.versions[id]) fail(`no version ${args[2]}`);
  deployed(worker, id, option("--message"));
} else {
  fail(`Unknown arguments: ${args.join(" ")}`);
}
"#;

/// A test's own world: a scratch repository holding the site at one
/// commit, and the stand-in's folder.
struct World {
    _dir: TempDir,
    at: PathBuf,
    checkout: Repo,
    revision: String,
    store: Layout,
    target: Adapter,
}

impl World {
    /// The site committed with its lockfile, nothing installed in it, and
    /// no Worker yet. The site's own `postinstall` leaves a line in
    /// `scripts`, so a test sees whether an install ran it.
    fn new() -> World {
        let dir = TempDir::new().expect("a temporary directory");
        let at = fs::canonicalize(dir.path()).unwrap();
        let checkout = Repo {
            path: at.join("checkout"),
        };
        fs::create_dir_all(&checkout.path).unwrap();
        checkout.git(&["init", "-q", "-b", scratch::MAIN]);
        checkout.write(".gitignore", "node_modules\n");
        checkout.write(
            "site/package.json",
            &json!({
                "name": "a-site",
                "private": true,
                "scripts": { "postinstall": format!("echo ran >> '{}/scripts'", at.display()) },
                "devDependencies": { "wrangler": "file:./wrangler" },
            })
            .to_string(),
        );
        checkout.write(
            "site/wrangler/package.json",
            &json!({
                "name": "wrangler",
                "version": "4.0.0",
                "type": "module",
                "bin": { "wrangler": "wrangler.js" },
            })
            .to_string(),
        );
        checkout.write(
            "site/wrangler/wrangler.js",
            &WRANGLER.replacen(
                "\n",
                &format!("\nconst at = {:?};\nconst token = {TOKEN:?};\n", at),
                1,
            ),
        );
        // Executable as committed, since bun makes a package's program so.
        fs::set_permissions(
            checkout.path.join("site/wrangler/wrangler.js"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        let locked = Command::new(on_path("bun"))
            .args(["install", "--lockfile-only", "--ignore-scripts"])
            .current_dir(checkout.path.join("site"))
            .output()
            .expect("bun starts");
        assert!(
            locked.status.success(),
            "{}",
            String::from_utf8_lossy(&locked.stderr)
        );
        let revision = checkout.commit("feat: a site");
        assert!(!checkout.path.join("site/node_modules").exists());

        let store = Layout::create(at.join("layout")).expect("a layout made");
        let definition = shipped()
            .unwrap()
            .into_iter()
            .find(|d| d.name == cloudflare_workers::NAME)
            .expect("timber ships cloudflare_workers");
        let target = Adapter::new(
            definition,
            &checkout.path,
            Ok(RepositoryName {
                owner: "acme".into(),
                name: "site".into(),
            }),
            Reaching {
                stores: Box::new(timber_fakes::OneStore(store.clone())),
                drive_store: Box::new(timber_fakes::FakeDriveStore::new()),
                store: Box::new(store.clone()),
            },
        )
        .shipped(cloudflare_workers::place, Some(cloudflare_workers::nothing));
        World {
            _dir: dir,
            at,
            checkout,
            revision,
            store,
            target,
        }
    }

    /// A version of the commit whose archive holds one page saying `page`.
    fn publish(&self, page: &str) -> Verified {
        let built = self.at.join("built");
        fs::create_dir_all(&built).unwrap();
        fs::write(built.join("index.html"), page).unwrap();
        let archive = self.at.join(ARCHIVE);
        let packed = Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(&built)
            .arg("index.html")
            .status()
            .expect("tar starts");
        assert!(packed.success());
        let bytes = fs::read(&archive).unwrap();
        publish_in(
            &self.store,
            COMPONENT,
            ARCHIVE,
            &archive,
            bytes,
            Some(&self.revision),
        )
    }

    fn live(&self) -> Installation {
        Installation {
            name: InstallationName::new("live"),
            channel: ChannelId::new(
                Some(ComponentName::new(COMPONENT)),
                ChannelName::new("beta"),
            ),
            waits: false,
            settings: json!({
                "folder": "site",
                "archive": ARCHIVE,
                "credentials": { "CLOUDFLARE_API_TOKEN": CREDENTIAL },
                // The shell's bun can be proto's, which finds its versions there.
                "pass_env": ["PROTO_HOME"],
            }),
        }
    }

    /// What the core hands each operation: the installation's credential.
    fn given(&self) -> Given {
        handed::given(CREDENTIAL, format!("{TOKEN}\n"))
    }

    fn apply(&self, version: &Verified) -> SeamResult<()> {
        self.target.apply(&self.live(), version, &self.given())
    }

    fn current(&self) -> SeamResult<Digest> {
        self.target.current(&self.live(), &self.given())
    }

    /// The Worker as the stand-in keeps it.
    fn worker(&self) -> Value {
        serde_json::from_slice(&fs::read(self.at.join("worker.json")).unwrap()).unwrap()
    }

    /// The Worker's latest deployment replaced by one of `annotations` and
    /// `versions`.
    fn latest(&self, annotations: Value, versions: Value) {
        let mut worker = self.worker();
        worker["deployments"][0]["annotations"] = annotations;
        worker["deployments"][0]["versions"] = versions;
        fs::write(self.at.join("worker.json"), worker.to_string()).unwrap();
    }

    /// The arguments of each run of the stand-in, in order.
    fn asked(&self) -> Vec<Vec<String>> {
        fs::read_to_string(self.at.join("asked"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}

/// The words of an unreadable answer from the adapter.
fn unread<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(
                u.source,
                Source::new(Seam::Target, cloudflare_workers::NAME),
                "{u:?}"
            );
            u.said.unwrap_or_default()
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: The cloudflare_workers adapter marks a deploy that finished

#[test]
fn a_finished_deploy_is_marked_and_read_back() {
    let world = World::new();
    let version = world.publish("one");
    world.apply(&version).unwrap();
    let index = version.index().to_string();
    let converged = format!("converged {index}");
    let asked = world.asked();
    assert_eq!(asked[0][0], "deploy");
    assert_eq!(
        asked[1..],
        [
            vec!["deployments", "status", "--json"],
            vec!["versions", "view", "version-1", "--json"],
            vec![
                "versions",
                "deploy",
                "version-1@100%",
                "--message",
                converged.as_str(),
                "--yes"
            ],
        ]
    );
    assert_eq!(
        world.target.report(&world.live(), &world.given()),
        Ok(Running {
            digest: version.index().clone(),
            converged_at: "2026-12-22T21:01:00.123456Z".into(),
            note: None,
        })
    );
    assert_eq!(
        world.asked()[4..],
        [vec!["deployments", "status", "--json"]],
        "the read asks once"
    );
}

#[test]
fn a_deploy_that_fails_after_the_traffic_moved_is_not_marked_and_is_deployed_again() {
    let world = World::new();
    let version = world.publish("one");
    fs::write(world.at.join("domain-taken"), "").unwrap();
    let said = unread(world.apply(&version));
    assert!(
        said.contains("The custom domain is already in use."),
        "{said}"
    );
    let said = unread(world.current());
    assert!(
        said.contains(&format!("message is \"{}\"", version.index())),
        "{said}"
    );

    fs::remove_file(world.at.join("domain-taken")).unwrap();
    world.apply(&version).unwrap();
    assert_eq!(world.current(), Ok(version.index().clone()));
}

#[test]
fn a_deploy_that_cloudflare_does_not_list_yet_marks_no_other_version() {
    let world = World::new();
    let first = world.publish("one");
    world.apply(&first).unwrap();
    fs::write(world.at.join("behind"), "").unwrap();
    let second = world.publish("two");
    let said = unread(world.apply(&second));
    // timber's one line on `pass_env` can follow the script's.
    assert_eq!(
        said.lines().next().unwrap_or_default(),
        format!(
            "cloudflare_workers: version version-1 takes the traffic after the deploy, and its \
             message is {}, not {}",
            first.index(),
            second.index()
        )
    );
    assert_eq!(world.current(), Ok(first.index().clone()));
}

// Requirement: The cloudflare_workers adapter builds nothing

/// The version's own settings count, and not those of the checkout, which a later
/// merge mended.
#[test]
fn a_version_whose_settings_build_is_refused_before_wrangler_is_run() {
    let mut world = World::new();
    let settings = |text: &str| {
        world.checkout.write("site/wrangler.jsonc", text);
        world.checkout.commit("feat: the Worker's settings")
    };
    let revision = settings("{ // ours\n \"build\": { \"command\": \"touch built\" }, }");
    settings("{}");
    world.revision = revision;
    let version = world.publish("one");
    let started = world
        .target
        .starts(&world.live(), &version, &world.given())
        .unwrap_err();
    let words = "site/wrangler.jsonc names build.command, and a deploy builds nothing";
    assert!(started.to_string().contains(words), "{started}");
    world.target.ended();
    let applied = world.apply(&version).unwrap_err();
    assert!(applied.to_string().contains(words), "{applied}");
    assert!(world.asked().is_empty(), "wrangler was run");
}

// Requirement: The cloudflare_workers adapter runs the wrangler of the lockfile alone

/// The host's `PATH` can hold another, which bun would run in its place.
#[test]
fn a_site_with_no_wrangler_in_its_packages_runs_no_other() {
    let mut world = World::new();
    let site = world.checkout.path.join("site");
    let another = json!({ "name": "another", "version": "1.0.0" }).to_string();
    world.checkout.write("site/another/package.json", &another);
    let dependencies = json!({ "another": "file:./another" });
    let list = json!({ "name": "a-site", "private": true, "dependencies": dependencies });
    world.checkout.write("site/package.json", &list.to_string());
    let ran = Command::new(on_path("bun"))
        .args(["install", "--lockfile-only", "--ignore-scripts"])
        .current_dir(&site)
        .status();
    assert!(ran.unwrap().success());
    world.revision = world.checkout.commit("feat: no wrangler");
    let said = unread(world.apply(&world.publish("one")));
    assert!(said.contains("run bun add --dev wrangler"), "{said}");
    assert!(world.asked().is_empty(), "wrangler was run");
}

// Requirement: The worktree of an apply stands outside the checkout

/// Wrangler takes a `wrangler.json` of any folder above before a `wrangler.toml`,
/// and a later merge put one at the root of the checkout.
#[test]
fn a_version_goes_out_by_its_own_settings_though_a_later_merge_put_others_at_the_root() {
    let mut world = World::new();
    world.checkout.write("wrangler.toml", "name = \"worker\"\n");
    world.revision = world.checkout.commit("feat: the Worker's settings");
    fs::remove_file(world.checkout.path.join("wrangler.toml")).unwrap();
    world
        .checkout
        .write("wrangler.json", "{ \"name\": \"worker\" }");
    world.checkout.commit("feat: the settings in another form");
    let version = world.publish("one");
    world.apply(&version).unwrap();
    assert_eq!(world.asked()[0][0], "deploy");
}

/// A package that the checkout has installed, and that the version's lockfile does
/// not name, is another commit's, or the person's own.
#[test]
fn a_program_finds_no_package_that_the_checkout_alone_has() {
    let mut world = World::new();
    world.checkout.write(
        "node_modules/helper/package.json",
        "{ \"name\": \"helper\" }",
    );
    world.checkout.write("node_modules/helper/index.js", "");
    let program = "site/wrangler/wrangler.js";
    let own = fs::read_to_string(world.checkout.path.join(program)).unwrap();
    let asks = own.replacen('\n', "\nimport \"helper\";\n", 1);
    world.checkout.write(program, &asks);
    world.revision = world
        .checkout
        .commit("feat: a program that asks for a package");
    let said = unread(world.apply(&world.publish("one")));
    assert!(said.contains("helper"), "{said}");
    assert!(world.asked().is_empty(), "the program ran");
}

// Requirement: An apply's reads are made at the version's revision

/// A later merge renames the Worker, and the Worker of the new name says that it
/// runs the version. The version's own Worker is the one asked, deployed and
/// reported, and the other stays as it is.
#[test]
fn a_worker_that_a_later_merge_renamed_is_asked_and_deployed_by_its_own_name() {
    let mut world = World::new();
    let name = |name: &str| {
        let config = json!({ "name": name }).to_string();
        world.checkout.write("site/wrangler.json", &config);
        world.checkout.commit(&format!("feat: the Worker {name}"))
    };
    let revision = name("shop");
    name("store");
    world.revision = revision;
    let version = world.publish("one");
    let converged = format!("converged {}", version.index());
    let other = json!({
        "versions": {},
        "deployments": [{
            "id": "deployment-00",
            "created_on": "2026-12-22T21:00:00.123456Z",
            "annotations": { "workers/message": converged },
            "versions": [{ "version_id": "version-1", "percentage": 100 }],
        }],
    })
    .to_string();
    fs::write(world.at.join("store.json"), &other).unwrap();

    let given = world.given();
    world
        .target
        .starts(&world.live(), &version, &given)
        .unwrap();
    let current = world.current();
    assert!(matches!(current, Err(SeamError::Absent(_))), "{current:?}");
    world.apply(&version).unwrap();
    let running = world.target.report(&world.live(), &given).unwrap();
    assert_eq!(&running.digest, version.index());
    world.target.ended();

    assert!(world.at.join("shop.json").exists());
    let left = fs::read_to_string(world.at.join("store.json")).unwrap();
    assert_eq!(left, other);
}

// Requirement: The cloudflare_workers adapter reads the mark of the latest deployment

#[test]
fn an_apply_and_a_read_install_from_the_lockfile_and_run_no_install_script() {
    let world = World::new();
    let version = world.publish("one");
    world.apply(&version).unwrap();
    assert!(
        !world.at.join("scripts").exists(),
        "the apply ran an install script"
    );
    let modules = world.checkout.path.join("site/node_modules");
    assert!(!modules.exists(), "the apply wrote in the checkout");
    world.target.ended();
    assert_eq!(world.current(), Ok(version.index().clone()));
    assert!(modules.exists(), "nothing was installed");
    assert!(
        !world.at.join("scripts").exists(),
        "the read ran an install script"
    );
    assert_eq!(
        world.checkout.git(&["status", "--porcelain"]),
        "",
        "the read changed the checkout"
    );
}

// Requirement: A definition's packages are installed from the program's lockfile

/// bun's own words of a lockfile that does not fit are those that timber
/// knows it by, and with no lockfile bun is not asked.
#[test]
fn a_site_whose_lockfile_does_not_fit_or_is_not_there_is_refused() {
    let mut world = World::new();
    let refused = |answer: SeamResult<()>| match answer {
        Err(SeamError::Refused(r)) => r.said.unwrap_or_default(),
        other => panic!("answered {other:?}, not refused"),
    };
    let list = world.checkout.path.join("site/package.json");
    let mut names: Value = serde_json::from_slice(&fs::read(&list).unwrap()).unwrap();
    names["dependencies"] = json!({ "another": "file:./wrangler" });
    fs::write(&list, names.to_string()).unwrap();
    world.revision = world.checkout.commit("feat: one more package");
    let said = refused(world.apply(&world.publish("one")));
    assert!(said.contains("does not fit"), "{said}");

    fs::remove_file(world.checkout.path.join("site/bun.lock")).unwrap();
    world.revision = world.checkout.commit("feat: no lockfile");
    let said = refused(world.apply(&world.publish("two")));
    assert!(said.contains("no bun.lock"), "{said}");
    assert!(world.asked().is_empty(), "wrangler was run");
}

// Requirement: The cloudflare_workers adapter never guesses what runs

#[test]
fn a_latest_deployment_that_is_no_mark_is_unread_saying_which() {
    let world = World::new();
    let version = world.publish("one");
    world.apply(&version).unwrap();
    let converged = json!({ "workers/message": format!("converged {}", version.index()) });
    let whole = json!([{ "version_id": "version-1", "percentage": 100 }]);
    let split = json!([
        { "version_id": "version-1", "percentage": 90 },
        { "version_id": "version-0", "percentage": 10 },
    ]);
    for (annotations, versions, says) in [
        (
            json!({ "workers/message": "a change by hand" }),
            &whole,
            "message is \"a change by hand\", not converged <index>",
        ),
        (
            json!({ "workers/message": "converged soon" }),
            &whole,
            "message is \"converged soon\", not converged <index>",
        ),
        (json!({}), &whole, "the latest deployment has no message"),
        (Value::Null, &whole, "the latest deployment has no message"),
        (
            converged.clone(),
            &split,
            "no one version takes all of the traffic of the latest deployment: version-1 at 90%, \
             version-0 at 10%",
        ),
    ] {
        world.latest(annotations, versions.clone());
        let said = unread(world.current());
        assert!(said.contains(says), "{said}");
        assert_eq!(
            unread(world.target.report(&world.live(), &world.given())),
            said
        );
    }
    world.latest(converged, whole);
    assert_eq!(world.current(), Ok(version.index().clone()));
}

#[test]
fn a_worker_that_does_not_exist_is_nothing_live_and_a_key_not_taken_is_unread() {
    let world = World::new();
    let current = world.current();
    assert!(matches!(current, Err(SeamError::Absent(_))), "{current:?}");
    let other = handed::given(CREDENTIAL, "another-token\n");
    let said = unread(world.target.current(&world.live(), &other));
    assert!(
        said.starts_with("Authentication error [code: 10000]"),
        "{said}"
    );
}
