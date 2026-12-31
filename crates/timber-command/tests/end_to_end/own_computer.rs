//! One computer end to end, with no forge: the built binary, bound by a
//! bindings file that names a host key, publishes a landed revision of a
//! scratch repository whose site moon builds, moves `beta` to the version by
//! `timber follow`, and applies `production`, which follows `beta`, through a
//! definition that puts the site's archive in a folder. The policy lists that
//! one key, `studio`, for provenance, promotion and reports, and names no
//! workflow; the repository's remote is a bare repository on a computer; and
//! no variable of a CI service is set
//! (a-channels-policy-says-which-executors-it-trusts,
//! a-policys-move-counts-only-for-a-version-that-landed-on-its-branch). Then
//! a second landing is published by `laptop`, a key that the policy does not
//! list: it moves nothing, and `production` stays at the first version. And
//! a landing whose checks ran on `studio`, whose run pushed to the layout on its
//! own disk, is published by `laptop`: refused naming its own layout where it has
//! one of its own, and offered with nothing built where it binds studio's. The
//! binary runs with its
//! home, its configuration and its state in the scratch directory. Needs
//! moon and ssh-keygen, so it is in the tools layer.

use crate::scratch;
use crate::signed_results::{archive, BUILD, CHECK, SYSTEM, WROTE};
use crate::starts;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::CommandFactory;
use scratch::recorder::{Ran, Recorder};
use scratch::{
    git_command, moon_workspace, policy_file, reached_by_ssh, ssh_keygen, Repo, Scratch, Task,
    POLICY_FILE,
};
use serde_json::{json, Value};
use timber_command::profiles::drive_store::drive::client::Client;
use timber_command::profiles::store::layout::Layout;
use timber_seams::{Digest, Held, Store as _};

/// The address of the repository: on a computer, and at no forge.
pub const ADDRESS: &str = "studio:sites/shop.git";

/// The computer that the policy lists by its host key.
pub const STUDIO: &str = "studio";

/// The repository's one component, which its policy does not name.
const COMPONENT: &str = "repository";

/// A computer whose key the policy does not list.
pub const LAPTOP: &str = "laptop";

/// The start of the name of each variable that a CI service, or a gate that
/// may be running this test, sets.
const JOBS: [&str; 6] = [
    "GITHUB_", "ACTIONS_", "RUNNER_", "SLUICE_", "MOON_", "TIMBER_",
];

/// The definition's apply: the version's site put in the folder that it is
/// handed, and the version's index and moment written beside it.
pub const DEPLOY: &str = "set -e\n\
                      mkdir -p \"$1\"\n\
                      cp \"$TIMBER_FILES\"/* \"$1\"\n\
                      printf '%s\\n%s\\n' \"$TIMBER_INDEX\" \"$TIMBER_AT\" > \"$1.state\"\n";

/// The definition's read: the index and the moment that the apply wrote, or
/// the words of a folder never written.
const READ: &str = "[ -f \"$1.state\" ] || { echo \"no site at $1\" >&2; exit 1; }\n\
                    { read -r index; read -r at; } < \"$1.state\"\n\
                    printf '{\"index\": \"%s\", \"at\": \"%s\"}\\n' \"$index\" \"$at\"\n";

/// An SSH key made by ssh-keygen at `path`; its public half as a policy
/// lists it.
fn keygen(path: &Path, comment: &str) -> String {
    let out = Command::new(ssh_keygen())
        .args(["-q", "-t", "ed25519", "-N", "", "-C", comment, "-f"])
        .arg(path)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let public = fs::read_to_string(path.with_extension("pub")).unwrap();
    public.trim().to_string()
}

/// The built binary to run in `checkout` with `args`, on the computer whose
/// home, configuration and state lie in `root`, with no variable of a CI
/// service.
pub fn command(root: &Path, checkout: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(crate::program::timber());
    for (name, _) in std::env::vars_os() {
        let text = name.to_string_lossy();
        if text == "CI" || JOBS.iter().any(|start| text.starts_with(start)) {
            command.env_remove(&name);
        }
    }
    // git as the scratch repositories are made: none of the host's
    // configuration, a fixed author.
    for (name, value) in git_command().get_envs() {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    command
        .args(args)
        .current_dir(checkout)
        .env("HOME", root.join("home"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_STATE_HOME", root.join("state"));
    command
}

/// What `command` exited with and the one JSON document that it printed.
pub fn answered(command: Command) -> (Option<i32>, Value) {
    let (code, json, _) = said(command);
    (code, json)
}

/// [`answered`], and what `command` said on standard error.
fn said(mut command: Command) -> (Option<i32>, Value, String) {
    let out = command.output().expect("the binary runs");
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    let json = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "{command:?} printed no JSON document ({e}): {}{said}",
            String::from_utf8_lossy(&out.stdout)
        )
    });
    (out.status.code(), json, said)
}

/// The computer and its scratch repository, landed on a plain branch.
pub struct Host {
    pub scratch: Scratch,
    pub folder: PathBuf,
}

impl Host {
    pub fn new() -> Host {
        let scratch = Scratch::new();
        let repo = &scratch.repo;
        // A bare repository on a computer, reached by SSH, and no forge.
        reached_by_ssh(&repo.path, &scratch.remote, ADDRESS, "studio");

        let studio = keygen(&scratch.path().join(STUDIO), "host@studio");
        keygen(&scratch.path().join(LAPTOP), "host@laptop");
        let folder = scratch.path().join("production");
        moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
        repo.write("deploy.sh", DEPLOY);
        repo.write("read.sh", READ);
        policy_file(
            repo,
            &[("site", "web:build")],
            &format!(
                "\n[projections]\nsite = \"file\"\n\n\
                 [signers.{STUDIO}]\nssh = \"{studio}\"\n\
                 kinds = [\"provenance\", \"promotion\", \"report\"]\n\n\
                 [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{STUDIO}\"] }}]\n\n\
                 [adapters.folder]\n\
                 apply = [[\"sh\", \"deploy.sh\", \"{{{{path}}}}\"]]\n\n\
                 [adapters.folder.settings]\npath = {{}}\n\n\
                 [adapters.folder.read]\nrun = [[\"sh\", \"read.sh\", \"{{{{path}}}}\"]]\n\
                 index = \"/index\"\nat = \"/at\"\n\n\
                 [installations.production]\nchannel = \"beta\"\n\n\
                 [installations.production.target.folder]\npath = \"{}\"\n",
                folder.display()
            ),
        );
        Host { scratch, folder }
    }

    /// The host's bindings file names `signer` and its key.
    pub fn signs_as(&self, signer: &str) {
        let file = self.scratch.path().join("config/timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let key = self.scratch.path().join(signer);
        let text = format!(
            "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
             [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
             [signing]\nsigner = \"{signer}\"\nkey = \"{}\"\n",
            key.display()
        );
        fs::write(file, text).unwrap();
    }

    /// Everything written committed with `message` and pushed: landed on the
    /// plain branch; the commit.
    pub fn land(&self, message: &str) -> String {
        let revision = self.scratch.repo.commit(message);
        self.scratch.repo.push();
        revision
    }

    /// The built binary run in the repository with `args` and `--json`, with
    /// no variable of a CI service: its exit and the one JSON document that
    /// it printed.
    pub fn timber(&self, args: &[&str]) -> (Option<i32>, Value) {
        let (code, json, _) = self.timber_said(args);
        (code, json)
    }

    /// [`Host::timber`], and what the binary said on standard error.
    fn timber_said(&self, args: &[&str]) -> (Option<i32>, Value, String) {
        let args = [args, &["--json"]].concat();
        said(command(
            &self.scratch.path(),
            &self.scratch.repo.path,
            &args,
        ))
    }

    /// This computer's store of the drive `local`, held until it is dropped.
    fn store(&self) -> Client {
        let state = self.scratch.path().join("state/timber");
        starts::store(&state, None, &self.scratch.repo.path)
    }

    /// The run that a killed timber left open, over: no other of the installation
    /// begins before.
    fn killed_run_is_over(&self, installation: &str) {
        starts::over(&self.store(), COMPONENT, installation);
    }

    /// How each run of `installation` ended, in the store's order.
    fn ends(&self, installation: &str) -> Vec<Value> {
        starts::ends(&self.store(), COMPONENT, installation)
    }

    /// The computer's own `host.toml`, whose drive `d1` keeps the scratch
    /// repository.
    fn keeps_the_repository_in_d1(&self) {
        let folder = self.scratch.path().join("config/flume");
        fs::create_dir_all(&folder).unwrap();
        let text = "format = \"weir-host-drives/1\"\n\n\
                    [[drives]]\nid = \"d1\"\nrepositories = [\"sites/shop\"]\n";
        fs::write(folder.join("host.toml"), text).unwrap();
    }

    /// Whether timber's state folder holds a store of `drive`.
    fn holds_a_store_of(&self, drive: &str) -> bool {
        let stores = self.scratch.path().join("state/timber/stores");
        stores.join(format!("timber_{drive}")).is_dir()
    }

    /// `landed` published: the version offered and its index.
    pub fn published(&self, landed: &str) -> (String, String) {
        let (code, json) = self.timber(&["publish", landed]);
        assert_eq!(code, Some(0), "{json}");
        let component = &json["value"]["components"][0];
        assert_eq!(component["value"]["published"], "version", "{json}");
        let text = |name: &str| component["value"][name].as_str().unwrap().to_string();
        (text("version"), text("index"))
    }

    /// The index that the folder's state names.
    pub fn runs(&self) -> String {
        let state = fs::read_to_string(self.folder.with_extension("state")).unwrap();
        state.lines().next().unwrap().to_string()
    }

    /// The policy has every bolt move a channel of its own, by the one pattern
    /// `alpha/*`, and `preview` follow it into a folder for each channel. It
    /// writes no bolt's channel.
    fn previews_every_bolt(&self) {
        let repo = &self.scratch.repo;
        let policy = fs::read_to_string(repo.path.join(POLICY_FILE)).unwrap();
        let previews = format!(
            "\n[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\nprereleases = true\n\n\
             [installations.preview]\nchannel = \"alpha/*\"\n\n\
             [installations.preview.target.folder]\npath = \"{}/{{{{channel}}}}\"\n",
            self.scratch.path().join("previews").display()
        );
        repo.write(POLICY_FILE, &(policy + &previews));
    }

    /// The definition runs at the version's revision alone, as timber's own do.
    pub fn deploys_at_the_revision(&self) {
        let repo = &self.scratch.repo;
        let policy = fs::read_to_string(repo.path.join(POLICY_FILE)).unwrap();
        let at_revision = policy.replace(
            "[adapters.folder]\n",
            "[adapters.folder]\nat_revision = true\n",
        );
        assert_ne!(at_revision, policy);
        repo.write(POLICY_FILE, &at_revision);
    }

    /// The worktrees that git lists of an apply's previews, by their folder. A
    /// build's own checkout, under `timber/builds`, stays for the next asking.
    fn previews_trees(&self) -> Vec<String> {
        let listed = self.scratch.repo.git(&["worktree", "list", "--porcelain"]);
        let trees = listed.lines().filter_map(|l| l.strip_prefix("worktree "));
        trees
            .filter(|at| at.contains("/timber/worktrees/"))
            .map(str::to_string)
            .collect()
    }

    /// The folder of each act in timber's state folder.
    fn acts(&self) -> Vec<PathBuf> {
        let of = |folder: PathBuf| {
            fs::read_dir(folder)
                .unwrap()
                .map(|each| each.unwrap().path())
        };
        let repositories = of(self.scratch.path().join("state/timber/worktrees"));
        let acts = repositories.flat_map(of);
        acts.filter(|act| {
            act.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("at-")
        })
        .collect()
    }

    /// A merge into `bolt` that changes the site, published and followed: the
    /// version, its index, and the answer of the follow.
    fn merged_into(&self, bolt: &str, message: &str) -> (String, String, Value) {
        let repo = &self.scratch.repo;
        if repo.git(&["branch", "--list", bolt]).is_empty() {
            repo.git(&["checkout", "-q", "-b", bolt, "main"]);
        } else {
            repo.git(&["checkout", "-q", bolt]);
        }
        repo.write("web/more.txt", message);
        let landed = repo.commit(message);
        repo.git(&["push", "-q", "origin", bolt]);
        let (code, json) = self.timber(&["publish", &landed, "--branch", bolt]);
        assert_eq!(code, Some(0), "{json}");
        let component = &json["value"]["components"][0]["value"];
        let text = |name: &str| component[name].as_str().unwrap().to_string();
        let (version, index) = (text("version"), text("index"));
        let (code, followed) = self.timber(&["follow", &version, "--branch", bolt]);
        assert_eq!(code, Some(0), "{followed}");
        repo.git(&["checkout", "-q", "main"]);
        (version, index, followed)
    }

    /// The index that the preview of `channel` runs, none where none is there.
    fn previewed(&self, channel: &str) -> Option<String> {
        let state = self
            .scratch
            .path()
            .join(format!("previews/{channel}.state"));
        let state = fs::read_to_string(state).ok()?;
        state.lines().next().map(str::to_string)
    }
}

// Requirement: A pattern makes a branch's own channel

/// `main`'s policy says once that every bolt gets a preview. No file names the
/// bolt's channel, and each merge into the bolt puts its preview out.
#[test]
fn a_bolts_preview_goes_out_by_the_pattern_that_mains_policy_writes_once() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    host.land("feat: the site");

    let mut before = None;
    for message in ["feat: of the bolt", "feat: more of the bolt"] {
        let (version, index, followed) = host.merged_into("bolt/x", message);
        assert!(version.contains("-bolt.x."), "{version}");
        let channels = followed["value"]["channels"].as_array().unwrap();
        assert_eq!(channels.len(), 1, "{followed}");
        assert_eq!(channels[0]["channel"]["name"], "alpha/x", "{followed}");
        assert_eq!(channels[0]["value"]["promoted"], "moved", "{followed}");

        let (code, json) = host.timber(&["apply", "preview", "--branch", "bolt/x"]);
        assert_eq!(code, Some(0), "{json}");
        assert_eq!(json["value"]["channel"], "alpha/x", "{json}");
        assert_eq!(json["value"]["version"], version.as_str(), "{json}");
        assert_eq!(host.previewed("alpha/x"), Some(index.clone()));
        assert_ne!(before.replace(index.clone()), Some(index));
    }
}

/// One apply of the installation by `main`'s policy puts out each open bolt's
/// version, each at an address of its own, and says so where there is none.
#[test]
fn an_apply_by_the_pattern_puts_out_each_open_bolt_and_none_is_no_success() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    host.land("feat: the site");
    let apply = || host.timber(&["apply", "preview"]);
    let none = |(code, json): (Option<i32>, Value)| {
        assert_eq!(code, Some(4), "{json}");
        assert_eq!(json["error"]["kind"], "absent", "{json}");
        assert!(json.to_string().contains("alpha/*"), "{json}");
    };
    none(apply());

    let (_, x, _) = host.merged_into("bolt/x", "feat: of x");
    let (_, y, _) = host.merged_into("bolt/y", "feat: of y");
    let (code, json) = apply();
    assert_eq!(code, Some(0), "{json}");
    let applied: Vec<&str> = json["value"]["channels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|each| each["channel"].as_str().unwrap())
        .collect();
    assert_eq!(applied, ["alpha/x", "alpha/y"], "{json}");
    assert_eq!(host.previewed("alpha/x"), Some(x));
    assert_eq!(host.previewed("alpha/y"), Some(y));
    assert!(!host.folder.exists(), "production was put out");

    // A bolt whose branch is deleted has no preview to put out. The other's
    // runs already, and its own report stands beside the newer one of the first.
    let reported = json["value"]["channels"][0]["value"]["report"].clone();
    let repo = &host.scratch.repo;
    repo.git(&["push", "-q", "origin", "--delete", "bolt/y"]);
    let (code, json) = apply();
    assert_eq!(code, Some(0), "{json}");
    let left = json["value"]["channels"].as_array().unwrap();
    assert_eq!(left.len(), 1, "{json}");
    assert_eq!(left[0]["channel"], "alpha/x", "{json}");
    assert_eq!(left[0]["value"]["applied"], false, "{json}");
    assert_eq!(left[0]["value"]["report"], reported, "{json}");
    repo.git(&["push", "-q", "origin", "--delete", "bolt/x"]);
    none(apply());
}

/// The adapter runs in a checkout at the version's revision alone, as timber's
/// own do, and one apply is of three bolts: each version goes out by its own
/// files, the bolt whose deploy fails stops no other, and the person's checkout
/// stays as it is, a file they are writing included.
#[test]
fn each_bolt_goes_out_from_its_own_revision_and_one_that_fails_stops_no_other() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    let repo = &host.scratch.repo;
    host.deploys_at_the_revision();
    host.land("feat: the site");

    let (_, x, _) = host.merged_into("bolt/x", "feat: of x");
    repo.git(&["checkout", "-q", "-b", "bolt/fails", "main"]);
    repo.write(
        "deploy.sh",
        "echo the deploy of this bolt fails >&2\nexit 1\n",
    );
    repo.commit("feat: a deploy that fails");
    repo.git(&["checkout", "-q", "main"]);
    host.merged_into("bolt/fails", "feat: of the one that fails");
    let (_, y, _) = host.merged_into("bolt/y", "feat: of y");

    let writing = "exit 7\n";
    repo.write("deploy.sh", writing);
    let before = repo.git(&["rev-parse", "HEAD"]);
    let (code, json) = host.timber(&["apply", "preview"]);
    assert_ne!(code, Some(0), "{json}");
    let answered = json["value"]["channels"].as_array().unwrap();
    assert_eq!(answered.len(), 3, "{json}");
    for each in answered {
        if each["channel"] == "alpha/fails" {
            assert!(each.to_string().contains("this bolt fails"), "{json}");
            assert_eq!(each["error"]["kind"], "unreadable", "{json}");
        } else {
            assert_eq!(each["value"]["applied"], true, "{json}");
        }
    }
    assert_eq!(host.previewed("alpha/x"), Some(x));
    assert_eq!(host.previewed("alpha/y"), Some(y));
    assert_eq!(host.previewed("alpha/fails"), None);
    // Each has a start and a run of its own, and the store holds how each ended.
    let ends = host.ends("preview");
    assert_eq!(ends.len(), 3, "{ends:?}");
    for (each, end) in answered.iter().zip(&ends) {
        assert_eq!(each["start"], end["start"], "{json}");
        assert_eq!(each["run"], end["run"], "{json}");
        let fails = each["channel"] == "alpha/fails";
        let how = if fails { "unreadable" } else { "converged" };
        assert_eq!(end["answer"]["type"], how, "{end}");
        assert!(!end.to_string().contains("this bolt fails"), "{end}");
    }

    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
    let left = fs::read_to_string(repo.path.join("deploy.sh")).unwrap();
    assert_eq!(left, writing);
    assert_eq!(host.previews_trees(), [""; 0]);
}

/// The repository's hooks are the person's: one can hand the tree that git just
/// wrote to a program of that tree. So git runs none where timber has it write a
/// bolt's tree, neither one in the folder of the hooks nor one that git's
/// configuration names, as git runs from 2.54.
#[test]
fn a_bolts_tree_is_written_with_no_hook_of_the_repository() {
    use std::os::unix::fs::PermissionsExt as _;

    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    let repo = &host.scratch.repo;
    host.deploys_at_the_revision();
    host.land("feat: the site");
    let (_, x, _) = host.merged_into("bolt/x", "feat: of x");

    let ran = host.scratch.path().join("hooks-ran");
    let writes = |hook: &str| format!("echo {hook} >> '{}'", ran.display());
    let hooks = repo.path.join(".git/hooks");
    fs::create_dir_all(&hooks).unwrap();
    for event in [
        "post-checkout",
        "post-index-change",
        "reference-transaction",
    ] {
        let file = hooks.join(event);
        fs::write(&file, format!("#!/bin/sh\n{}\n", writes(event))).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        // A name can hold what ends one in git's own arguments.
        let key = |of: &str| format!("hook.the={event}.{of}");
        repo.git(&["config", &key("event"), event]);
        repo.git(&[
            "config",
            &key("command"),
            &format!("{}; :", writes(&format!("named {event}"))),
        ]);
    }
    let _ = fs::remove_file(&ran);

    let (code, json) = host.timber(&["apply", "preview"]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(host.previewed("alpha/x"), Some(x));
    // Each act of git that only moves a ref, as a fetch does, is no tree's.
    let ran = fs::read_to_string(&ran).unwrap_or_default();
    for of_a_tree in ["post-checkout", "post-index-change"] {
        assert!(!ran.contains(of_a_tree), "{of_a_tree} ran: {ran}");
    }
}

/// timber is killed while a bolt's deploy runs, so nothing of it removes the
/// bolt's tree. The next apply does, and git lists no tree of a preview.
#[test]
fn a_tree_that_a_killed_apply_left_is_removed_by_the_next() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    let repo = &host.scratch.repo;
    let once = host.scratch.path().join("killed");
    let once = once.display();
    let kills = format!("[ -e '{once}' ] || {{ : > '{once}'; kill -9 $PPID; exit 1; }}\n{DEPLOY}");
    repo.write("deploy.sh", &kills);
    host.land("feat: the site");
    host.merged_into("bolt/x", "feat: of x");

    let args = ["apply", "preview", "--json"];
    let killed = command(&host.scratch.path(), &repo.path, &args).output();
    assert_eq!(killed.unwrap().status.code(), None, "timber was not killed");
    assert_eq!(host.previews_trees().len(), 1);

    host.killed_run_is_over("preview");
    let (_, x, _) = host.merged_into("bolt/x", "feat: more of x");
    let (code, json) = host.timber(&["apply", "preview"]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(host.previewed("alpha/x"), Some(x));
    assert_eq!(host.previews_trees(), [""; 0]);
    assert_eq!(host.acts(), [""; 0].map(PathBuf::from));
}

/// timber is killed, which ends its deploy, and a program that the deploy put in a
/// group of its own goes on in the bolt's tree. The next apply leaves that tree as
/// long as the program runs.
#[test]
fn a_tree_in_which_a_killed_applys_deploy_still_runs_stays_until_it_ends() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    let repo = &host.scratch.repo;
    let (pid, ends) = (
        host.scratch.path().join("goes-on"),
        host.scratch.path().join("ends"),
    );
    let goes_on = format!(
        "[ -e '{pid}' ] || {{ set -m\n\
         ( n=0; while [ ! -e '{ends}' ] && [ $n -lt 600 ]; do sleep 0.1; n=$((n + 1)); done ) &\n\
         echo $! > '{pid}'; kill -9 $PPID; exit 1; }}\n{DEPLOY}",
        pid = pid.display(),
        ends = ends.display()
    );
    repo.write("deploy.sh", &goes_on);
    host.land("feat: the site");
    host.merged_into("bolt/x", "feat: of x");
    let trees = || host.acts().len();

    let args = ["apply", "preview", "--json"];
    let killed = command(&host.scratch.path(), &repo.path, &args).output();
    assert_eq!(killed.unwrap().status.code(), None, "timber was not killed");
    host.killed_run_is_over("preview");
    let (_, x, _) = host.merged_into("bolt/x", "feat: more of x");
    let (code, json) = host.timber(&["apply", "preview"]);
    let left = trees();
    fs::write(&ends, "").unwrap();
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(host.previewed("alpha/x"), Some(x));
    assert_eq!(left, 1, "the tree went away under its deploy");

    let deploy = fs::read_to_string(&pid).unwrap();
    let runs = || {
        let asked = Command::new("kill").args(["-0", deploy.trim()]).output();
        asked.unwrap().status.success()
    };
    while runs() {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let (code, json) = host.timber(&["apply", "preview"]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(trees(), 0);
}

// Requirement: An apply at the version's revision makes a worktree there

/// A version waits, `main` lands another deploy and another place for the
/// installation, and the person is writing in their checkout. The version goes out
/// by the program of its own commit, to the place that `main`'s newest policy
/// names, and the checkout stays as it is.
#[test]
fn a_version_goes_live_by_its_own_commit_once_main_moved_on() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.deploys_at_the_revision();
    let repo = &host.scratch.repo;
    repo.write("deploy.sh", &format!("{DEPLOY}echo first > \"$1.by\"\n"));
    let (version, index) = host.published(&host.land("feat: the site"));
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");

    let policy = fs::read_to_string(repo.path.join(POLICY_FILE)).unwrap();
    let moved = host.folder.with_file_name("moved");
    let before = host.folder.display().to_string();
    assert!(policy.contains(&before), "{policy}");
    repo.write(
        POLICY_FILE,
        &policy.replace(&before, &moved.display().to_string()),
    );
    repo.write("deploy.sh", &format!("{DEPLOY}echo second > \"$1.by\"\n"));
    let head = host.land("feat: another deploy");
    let writing = "exit 7\n";
    repo.write("deploy.sh", writing);

    let (code, json) = host.timber(&["apply", "production"]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["value"]["applied"], true, "{json}");
    let state = fs::read_to_string(moved.with_extension("state")).unwrap();
    assert_eq!(state.lines().next(), Some(index.as_str()));
    let by = fs::read_to_string(moved.with_extension("by")).unwrap();
    assert_eq!(by, "first\n");
    assert!(!host.folder.exists(), "it went to the older place");

    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    let left = fs::read_to_string(repo.path.join("deploy.sh")).unwrap();
    assert_eq!(left, writing);
    assert_eq!(host.previews_trees(), [""; 0]);
}

/// A later merge names another Worker in the repository's own file, and that one
/// says that it runs the version. The version's own Worker is asked and deployed,
/// so the other's answer passes no deploy over, and asked again by the next apply.
#[test]
fn a_worker_renamed_by_a_later_merge_passes_no_deploy_over() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.deploys_at_the_revision();
    let repo = &host.scratch.repo;
    let asked = host.scratch.path().join("asked");
    let named = "set -- \"$1-$(cat worker)\"\n";
    repo.write("deploy.sh", &format!("{named}{DEPLOY}"));
    repo.write(
        "read.sh",
        &format!("cat worker >> '{}'\n{named}{READ}", asked.display()),
    );
    repo.write("worker", "shop\n");
    let (version, index) = host.published(&host.land("feat: the site"));
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");
    repo.write("worker", "store\n");
    host.land("feat: another name");
    let state = |worker: &str| {
        let folder = host.folder.display();
        PathBuf::from(format!("{folder}-{worker}.state"))
    };
    let other = format!("{index}\n2026-12-22T21:00:00Z\n");
    fs::write(state("store"), &other).unwrap();

    for applied in [true, false] {
        let (code, json) = host.timber(&["apply", "production"]);
        assert_eq!(code, Some(0), "{json}");
        assert_eq!(json["value"]["applied"], applied, "{json}");
        assert_eq!(host.previews_trees(), [""; 0]);
    }
    let shop = fs::read_to_string(state("shop")).unwrap();
    assert_eq!(shop.lines().next(), Some(index.as_str()));
    assert_eq!(fs::read_to_string(state("store")).unwrap(), other);
    // Before and after each of the two.
    assert_eq!(fs::read_to_string(asked).unwrap(), "shop\n".repeat(4));
}

// Requirement: The worktree of an apply holds every file of the version

/// The person's checkout holds a part of the tree alone, by either way that git
/// has, and the deploy has the whole of its version. The checkout stays sparse.
#[test]
fn a_deploy_out_of_a_sparse_checkout_has_every_file_of_its_version() {
    let by_command: &[&[&str]] = &[&["sparse-checkout", "set", ".config"]];
    let by_setting: &[&[&str]] = &[
        &["config", "core.sparseCheckout", "true"],
        &["read-tree", "-mu", "HEAD"],
    ];
    for sparse in [by_command, by_setting] {
        let host = Host::new();
        host.signs_as(STUDIO);
        host.deploys_at_the_revision();
        let repo = &host.scratch.repo;
        repo.write("pages/one.txt", "a page");
        let deploy = format!("{DEPLOY}cat pages/one.txt > \"$1.page\"\n");
        repo.write("deploy.sh", &deploy);
        let (version, index) = host.published(&host.land("feat: the site"));
        let (code, json) = host.timber(&["follow", &version]);
        assert_eq!(code, Some(0), "{json}");
        fs::create_dir_all(repo.path.join(".git/info")).unwrap();
        fs::write(
            repo.path.join(".git/info/sparse-checkout"),
            "/*\n!/pages/\n",
        )
        .unwrap();
        for args in sparse {
            repo.git(args);
        }
        assert!(!repo.path.join("pages").exists(), "the checkout is whole");

        let (code, json) = host.timber(&["apply", "production"]);
        assert_eq!(code, Some(0), "{json}");
        assert_eq!(host.runs(), index);
        let page = fs::read_to_string(host.folder.with_extension("page")).unwrap();
        assert_eq!(page, "a page");
        assert!(!repo.path.join("pages").exists(), "the checkout changed");
        assert_eq!(host.previews_trees(), [""; 0]);
    }
}

/// git makes a submodule's folder empty in a worktree, so a version that holds one
/// is refused by name, and nothing of it goes out.
#[test]
fn a_version_that_holds_a_submodule_is_refused_naming_it() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.deploys_at_the_revision();
    let repo = &host.scratch.repo;
    let library = Repo {
        path: repo.path.join("libraries/shared"),
    };
    library.write("lib.txt", "a library");
    library.git(&["init", "-q"]);
    library.commit("feat: a library");
    let (version, _) = host.published(&host.land("feat: the site"));
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");

    let (code, json) = host.timber(&["apply", "production"]);
    assert_ne!(code, Some(0), "{json}");
    assert_eq!(json["error"]["kind"], "refused", "{json}");
    let said = json["error"]["said"].as_str().unwrap();
    assert!(said.contains("the submodule libraries/shared"), "{said}");
    assert!(!host.folder.exists(), "it went out");
    let ends = host.ends("production");
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert_eq!(ends[0]["start"], json["start"], "{json}");
    assert_eq!(ends[0]["answer"]["type"], "refused", "{ends:?}");
    assert!(ends[0]
        .to_string()
        .contains("the submodule libraries/shared"));
    assert_eq!(host.previews_trees(), [""; 0]);
}

// Requirement: A worktree in which a deploy left state is never removed

/// timber is killed while a deploy that wrote its state in a folder goes on. No
/// later apply takes that worktree away, and each is refused naming the state in
/// it, until the state is moved.
#[test]
fn a_killed_deploys_state_is_never_removed_and_stops_the_next_deploy() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.deploys_at_the_revision();
    let repo = &host.scratch.repo;
    let policy = fs::read_to_string(repo.path.join(POLICY_FILE)).unwrap();
    let line = "at_revision = true\n";
    let state = format!("{line}state = \"state/{{{{installation}}}}\"\n");
    repo.write(POLICY_FILE, &policy.replace(line, &state));
    let wrote = host.scratch.path().join("wrote");
    let wrote = wrote.display();
    let deploy = format!(
        "[ ! -f '{wrote}' ] || {{ {DEPLOY}exit 0; }}\n\
         mkdir -p state/production\necho one > state/production/one\n\
         pwd > '{wrote}'\nkill -9 $PPID\n"
    );
    repo.write("deploy.sh", &deploy);
    let (version, index) = host.published(&host.land("feat: the site"));
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");

    let args = ["apply", "production"];
    let args_json = [&args[..], &["--json"]].concat();
    let killed = command(&host.scratch.path(), &repo.path, &args_json).output();
    assert_eq!(killed.unwrap().status.code(), None, "timber was not killed");
    let tree = fs::read_to_string(host.scratch.path().join("wrote")).unwrap();
    let left = Path::new(tree.trim()).join("state/production");
    host.killed_run_is_over("production");
    let args = ["apply", "production", "--again"];
    for _ in 0..2 {
        let (code, json) = host.timber(&args);
        assert_ne!(code, Some(0), "{json}");
        assert_eq!(json["error"]["kind"], "refused", "{json}");
        let said = json["error"]["said"].as_str().unwrap();
        assert!(said.contains(&left.display().to_string()), "{said}");
        assert!(left.join("one").is_file(), "the state is gone");
        assert_eq!(host.previews_trees().len(), 1);
    }

    fs::remove_file(left.join("one")).unwrap();
    let (code, json) = host.timber(&args);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(host.runs(), index);
    assert_eq!(host.previews_trees(), [""; 0]);
}

/// A deploy that fails leaves no worktree. One in which timber is killed leaves its
/// own, and the next apply removes it.
#[test]
fn the_worktree_of_a_deploy_that_failed_or_was_killed_goes_away() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.deploys_at_the_revision();
    let repo = &host.scratch.repo;
    let tries = host.scratch.path().join("tries");
    let tries = tries.display();
    let deploy = format!(
        "echo one >> '{tries}'\n\
         case $(($(wc -l < '{tries}'))) in\n\
         1) exit 1 ;;\n2) kill -9 $PPID; exit 1 ;;\nesac\n{DEPLOY}"
    );
    repo.write("deploy.sh", &deploy);
    let (version, index) = host.published(&host.land("feat: the site"));
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");
    repo.write("more.txt", "of a later merge");
    host.land("docs: more");

    let args = ["apply", "production"];
    let (code, json) = host.timber(&args);
    assert_eq!(code, Some(3), "{json}");
    assert_eq!(host.previews_trees(), [""; 0]);

    let args = ["apply", "production", "--again"];
    let args_json = [&args[..], &["--json"]].concat();
    let killed = command(&host.scratch.path(), &repo.path, &args_json).output();
    assert_eq!(killed.unwrap().status.code(), None, "timber was not killed");
    assert_eq!(host.previews_trees().len(), 1);

    host.killed_run_is_over("production");
    let (code, json) = host.timber(&args);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(host.runs(), index);
    assert_eq!(host.previews_trees(), [""; 0]);
}

// Requirement: A CI job puts out no bolt's preview

/// A job holds what proves that it is `main`'s, and each program in it can reach
/// that, so no bolt's program is started there: neither by the bolt's branch nor
/// by `main`. `main`'s own installation goes on, and the preview goes out from a
/// computer.
#[test]
fn a_ci_job_puts_out_no_bolts_preview_and_a_computer_does() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    let (version, index) = host.published(&host.land("feat: the site"));
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");
    let (_, x, _) = host.merged_into("bolt/x", "feat: of x");
    let in_a_job = |args: &[&str], (name, value): (&str, &str)| {
        // The start that the cloud's dispatch names.
        let on = (args[1] == "preview").then_some("alpha/x");
        let start = starts::started_on(&host.store(), COMPONENT, args[1], on);
        let args = [args, &["--start", &start, "--json"]].concat();
        let mut command = command(&host.scratch.path(), &host.scratch.repo.path, &args);
        command.env(name, value);
        answered(command)
    };

    let marks = [
        ("CI", "true"),
        ("CODEBUILD_BUILD_ID", "site:1"),
        ("ACTIONS_ID_TOKEN_REQUEST_URL", "https://run.example.com"),
    ];
    for mark in marks {
        for args in [
            &["apply", "preview"][..],
            &["apply", "preview", "--branch", "bolt/x"],
        ] {
            let (code, json) = in_a_job(args, mark);
            assert_eq!(code, Some(1), "{json}");
            assert_eq!(json["error"]["kind"], "refused", "{json}");
            for named in [
                "preview",
                mark.0,
                "--branch bolt/x --again` from a computer",
            ] {
                assert!(json.to_string().contains(named), "{named}: {json}");
            }
            assert_eq!(host.previewed("alpha/x"), None, "a deploy ran");
        }
    }

    let (code, json) = in_a_job(&["apply", "production"], marks[0]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(host.runs(), index);
    // The job's start ended refused, so the person asks once more.
    let (code, json) = host.timber(&["apply", "preview", "--branch", "bolt/x", "--again"]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(host.previewed("alpha/x"), Some(x));
}

// Requirement: A start of one preview puts out that one

/// A kind's launch hands on a start and names no branch: the bolt whose channel the
/// start names goes out, from its own revision, and no other.
#[test]
fn a_launch_under_a_start_of_one_bolts_channel_puts_out_that_bolt_alone() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    host.deploys_at_the_revision();
    host.land("feat: the site");
    let (_, x, _) = host.merged_into("bolt/x", "feat: of x");
    host.merged_into("bolt/y", "feat: of y");

    let start = starts::started_on(&host.store(), COMPONENT, "preview", Some("alpha/x"));
    let file = host.scratch.path().join("launch.json");
    let params = json!({
        "drive": "local",
        "component": COMPONENT,
        "installation": "preview",
        "start": start,
    });
    fs::write(&file, params.to_string()).unwrap();
    let args = ["apply", "--yes", "--params", file.to_str().unwrap()];
    let (code, json) = host.timber(&args);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["start"], start.as_str(), "{json}");
    assert_eq!(json["value"]["channel"], "alpha/x", "{json}");
    assert_eq!(host.previewed("alpha/x"), Some(x));
    assert_eq!(host.previewed("alpha/y"), None);
    assert_eq!(host.previews_trees(), [""; 0]);
}

// Requirement: A version's folder is made after the begin

/// A bolt's version that holds a submodule has no folder to go out from, and one
/// whose adapter's program is missing has nothing that puts it there. Each run began,
/// so the store holds its end, with why.
#[test]
fn a_deploy_with_no_folder_or_no_program_ends_its_start_with_why() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    let repo = &host.scratch.repo;
    let policy = fs::read_to_string(repo.path.join(POLICY_FILE)).unwrap();
    let missing = policy.replace("apply = [[\"sh\", ", "apply = [[\"no-such-deploy\", ");
    assert_ne!(missing, policy);
    repo.write(POLICY_FILE, &missing);
    let (version, _) = host.published(&host.land("feat: the site"));
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");

    repo.git(&["checkout", "-q", "-b", "bolt/x", "main"]);
    let library = Repo {
        path: repo.path.join("libraries/shared"),
    };
    library.write("lib.txt", "a library");
    library.git(&["init", "-q"]);
    library.commit("feat: a library");
    host.merged_into("bolt/x", "feat: of x");

    for (installation, how, why) in [
        ("preview", "refused", "the submodule libraries/shared"),
        ("production", "unreadable", "No such file or directory"),
    ] {
        let (code, json) = host.timber(&["apply", installation]);
        assert_ne!(code, Some(0), "{json}");
        let ends = host.ends(installation);
        assert_eq!(ends.len(), 1, "{ends:?}");
        assert!(json
            .to_string()
            .contains(ends[0]["start"].as_str().unwrap()));
        assert_eq!(ends[0]["answer"]["type"], how, "{ends:?}");
        assert!(ends[0].to_string().contains(why), "{ends:?}");
        assert_eq!(host.previews_trees(), [""; 0]);
    }
}

// Requirement: A bolt's program sees what its installation names alone

/// A bolt's program sees no key of another installation, by the name that the
/// policy gives it, and no variable that the definition names: timber says on
/// standard error which it held back. The default branch's own version, through the
/// same adapter, sees the one that its installation's table names, and no other
/// that the definition does.
#[test]
fn a_program_sees_what_is_named_for_it_and_a_bolts_no_key_of_another_installation() {
    const KEPT: [&str; 5] = [
        "FLAKE_RELEASES",
        "GITHUB_TOKEN",
        "AWS_PROFILE",
        "AWS_ROLE_ARN",
        "MARK_OF_NONE",
    ];
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    let repo = &host.scratch.repo;
    let policy = fs::read_to_string(repo.path.join(POLICY_FILE)).unwrap();
    let flake = "\n[adapters.releases]\napply = [[\"true\"]]\ncredentials = \"value\"\n\n\
                 [installations.flake]\nchannel = \"beta\"\n\
                 target.releases = { credentials = { TOKEN = \"FLAKE_RELEASES\" } }\n";
    let named = "[adapters.folder]\n\
                 pass_env = [\"FLAKE_RELEASES\", \"AWS_ROLE_ARN\", \"MARK_OF_NONE\"]\n";
    let policy = policy.replace("[adapters.folder]\n", named).replace(
        "[installations.production.target.folder]\n",
        "[installations.production.target.folder]\npass_env = [\"MARK_OF_NONE\"]\n",
    );
    repo.write(POLICY_FILE, &(policy + flake));
    let names = "env | sed 's/=.*//' > \"$1.env\"\n";
    repo.write("deploy.sh", &format!("{DEPLOY}{names}"));
    let (version, _) = host.published(&host.land("feat: the site"));
    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");
    host.merged_into("bolt/x", "feat: of x");

    let seen = |installation: &str, wrote: PathBuf| -> (Vec<&'static str>, String) {
        let args = ["apply", installation, "--json"];
        let mut command = command(&host.scratch.path(), &repo.path, &args);
        command.envs(KEPT.map(|name| (name, "the computer's")));
        let (code, json, told) = said(command);
        assert_eq!(code, Some(0), "{json}");
        let names = fs::read_to_string(wrote).unwrap();
        let is_seen = |kept: &&str| names.lines().any(|name| name == *kept);
        (KEPT.into_iter().filter(is_seen).collect(), told)
    };
    let preview = host.scratch.path().join("previews/alpha/x.env");
    const HELD: &str = "held back AWS_ROLE_ARN, MARK_OF_NONE from";
    let (sees, told) = seen("preview", preview);
    assert!(sees.is_empty(), "{sees:?}");
    assert_eq!(told.matches(HELD).count(), 1, "{told}");
    let (sees, told) = seen("production", host.folder.with_extension("env"));
    assert_eq!(sees, ["MARK_OF_NONE"]);
    const REST: &str = "held back FLAKE_RELEASES, AWS_ROLE_ARN from the version on";
    assert_eq!(told.matches(REST).count(), 1, "{told}");
}

/// `bolt/fix#12` gives no channel, since a shell could read its name. The apply
/// says so beside the good bolt's answer, puts that one out, and is no success.
#[test]
fn a_bolt_whose_name_gives_no_channel_is_told_beside_one_that_goes_out() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    let repo = &host.scratch.repo;
    host.land("feat: the site");
    let (_, x, _) = host.merged_into("bolt/x", "feat: of x");
    repo.git(&["push", "-q", "origin", "main:refs/heads/bolt/fix#12"]);

    let (code, json) = host.timber(&["apply", "preview"]);
    assert_ne!(code, Some(0), "{json}");
    let answered = json["value"]["channels"].as_array().unwrap();
    assert_eq!(answered.len(), 2, "{json}");
    assert_eq!(answered[0]["value"]["applied"], true, "{json}");
    assert_eq!(host.previewed("alpha/x"), Some(x));
    assert_eq!(answered[1]["branch"], "bolt/fix#12", "{json}");
    assert_eq!(answered[1]["error"]["kind"], "refused", "{json}");
}

/// A bolt is deleted and another made under its name. The channel still holds the
/// first one's version, which is none of the second's, so there is nothing to put
/// out for it until it publishes, and that is no failure of the other bolt's.
#[test]
fn a_bolt_made_anew_under_an_old_name_has_no_version_until_it_publishes() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.previews_every_bolt();
    host.land("feat: the site");
    host.merged_into("bolt/x", "feat: of the first x");
    host.merged_into("bolt/y", "feat: of y");
    let repo = &host.scratch.repo;
    repo.git(&["push", "-q", "origin", "--delete", "bolt/x"]);
    repo.git(&["branch", "-q", "-D", "bolt/x"]);
    repo.git(&["checkout", "-q", "-b", "bolt/x", "main"]);
    repo.write("web/anew.txt", "of the second x");
    repo.commit("feat: of the second x");
    repo.git(&["push", "-q", "origin", "bolt/x"]);
    repo.git(&["checkout", "-q", "main"]);

    let (code, json) = host.timber(&["apply", "preview"]);
    assert_eq!(code, Some(0), "{json}");
    let applied = json["value"]["channels"].as_array().unwrap();
    assert_eq!(applied.len(), 1, "{json}");
    assert_eq!(applied[0]["channel"], "alpha/y", "{json}");
}

// Requirement: Apply sends no preview to a place that every channel shares

/// `preview` follows `alpha/*` through `cloudflare_workers`, whose Worker the
/// site's Wrangler configuration names: every bolt's version would go over the
/// live site, so nothing is run. The same deploy with the channel in the
/// Worker's name goes out.
#[test]
fn a_bolts_preview_never_goes_out_over_a_worker_of_one_name() {
    let host = Host::new();
    host.signs_as(STUDIO);
    let repo = &host.scratch.repo;
    let policy = fs::read_to_string(repo.path.join(POLICY_FILE)).unwrap();
    let previews = |target: &str| {
        let text = format!(
            "{policy}\n[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\nprereleases = true\n\n\
             [installations.preview]\nchannel = \"alpha/*\"\n{target}\n"
        );
        repo.write(POLICY_FILE, &text);
    };
    previews("target.cloudflare_workers = { archive = \"site\" }");
    host.land("feat: the site");
    host.merged_into("bolt/x", "feat: of the bolt");

    // Every deploy is a run of `bun`, which writes down what it is given, and
    // refuses a Worker's name that Wrangler refuses.
    let (programs, ran) = (
        host.scratch.path().join("bin"),
        host.scratch.path().join("ran"),
    );
    fs::create_dir_all(&programs).unwrap();
    let bun = programs.join("bun");
    fs::write(
        &bun,
        format!(
            "#!/bin/sh\necho \"$@\" >> '{}'\nwhile [ $# -gt 0 ]; do\n\
             if [ \"$1\" = --name ]; then case $2 in\n\
             '' | -* | *[!a-z0-9_-]*) echo \"no Worker's name: $2\" >&2; exit 1 ;;\n\
             esac; fi\nshift\ndone\n",
            ran.display()
        ),
    )
    .unwrap();
    let marked = Command::new("chmod").arg("+x").arg(&bun).status().unwrap();
    assert!(marked.success());
    let path = std::env::var("PATH").unwrap();
    let apply = |args: &[&str]| {
        let args = [&["apply", "preview", "--json"], args].concat();
        let mut command = command(&host.scratch.path(), &repo.path, &args);
        command.env("PATH", format!("{}:{path}", programs.display()));
        answered(command)
    };

    for args in [&["--branch", "bolt/x"][..], &[]] {
        let (code, json) = apply(args);
        assert_eq!(code, Some(1), "{json}");
        for named in ["/preview follows alpha/*", "Worker", "{{channel_slug}}"] {
            assert!(json.to_string().contains(named), "{named} is not in {json}");
        }
        assert!(!ran.exists(), "a deploy ran");
    }

    previews(&format!(
        "target.workers = {{ name = \"site-{{{{channel_slug}}}}\", path = \"{}/{{{{channel}}}}\" }}\n\n\
         [adapters.workers]\n\
         apply = [[\"bun\", \"x\", \"wrangler\", \"deploy\", \"--name\", \"{{{{name}}}}\"], \
         [\"sh\", \"deploy.sh\", \"{{{{path}}}}\"]]\n\n\
         [adapters.workers.settings]\nname = {{}}\npath = {{}}\n\n\
         [adapters.workers.read]\nrun = [[\"sh\", \"read.sh\", \"{{{{path}}}}\"]]\n\
         index = \"/index\"\nat = \"/at\"",
        host.scratch.path().join("previews").display()
    ));
    host.land("fix: a Worker for each bolt");
    let (code, json) = apply(&["--branch", "bolt/x"]);
    assert_eq!(code, Some(0), "{json}");
    let ran = fs::read_to_string(&ran).unwrap();
    assert_eq!(ran, "x wrangler deploy --name site-alpha-x\n");
}

/// The one channel's answer of `timber follow`, which must be `beta`'s.
fn beta_of(json: &Value) -> &Value {
    let channels = json["value"]["channels"].as_array().unwrap();
    assert_eq!(channels.len(), 1, "{json}");
    &channels[0]
}

#[test]
fn one_computer_releases_a_site_with_no_forge_and_a_key_not_listed_moves_nothing() {
    let host = Host::new();
    host.signs_as(STUDIO);
    let (version, index) = host.published(&host.land("feat: the site"));
    assert_eq!(version, "0.1.0");

    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(beta_of(&json)["value"]["promoted"], "moved", "{json}");

    let (code, json) = host.timber(&["apply", "production"]);
    assert_eq!(code, Some(0), "{json}");
    let applied = &json["value"];
    assert_eq!(applied["version"], version.as_str(), "{json}");
    assert_eq!(applied["applied"], true, "{json}");
    assert_eq!(applied["asker"], "ci", "{json}");
    assert_eq!(applied["signer"], STUDIO, "{json}");
    assert!(applied["member"].is_null(), "{json}");
    assert_eq!(host.runs(), index);
    let deployed: Vec<PathBuf> = fs::read_dir(&host.folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    let [site] = deployed.as_slice() else {
        panic!("the folder holds other than the site: {deployed:?}")
    };
    assert_eq!(fs::read_to_string(site).unwrap(), "web:build");

    // A second landing, by a key that the policy does not list: any host may
    // offer, and its move counts for nothing.
    host.signs_as(LAPTOP);
    host.scratch.repo.write("web/more.txt", "more");
    let (second, _) = host.published(&host.land("feat: the site grows"));
    assert_eq!(second, "0.2.0");
    let (code, json) = host.timber(&["follow", &second]);
    assert_eq!(code, Some(1), "{json}");
    let refused = beta_of(&json);
    assert_eq!(refused["error"]["kind"], "refused", "{json}");
    let words = refused.to_string();
    assert!(words.contains(LAPTOP) && words.contains(STUDIO), "{words}");

    host.signs_as(STUDIO);
    let (code, json) = host.timber(&["apply", "production"]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["value"]["version"], version.as_str(), "{json}");
    assert_eq!(json["value"]["applied"], false, "{json}");
    assert_eq!(host.runs(), index);
}

#[test]
fn a_repository_that_a_drive_keeps_is_published_there_and_not_in_local() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.keeps_the_repository_in_d1();
    let landed = host.land("feat: the site");
    let (code, json) = host.timber(&["publish", &landed]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["drive"], "d1", "{json}");
    assert!(host.holds_a_store_of("d1"));
    assert!(!host.holds_a_store_of("local"));
}

/// The file of a launch stands in the place of `--drive`, so its drive wins
/// over the one that keeps the repository, and the answer names it.
#[test]
fn a_launchs_file_names_its_drive_over_the_one_that_keeps_the_repository() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.keeps_the_repository_in_d1();
    host.land("feat: the site");
    let file = host.scratch.path().join("release.json");
    fs::write(&file, r#"{"drive": "d2", "branch": "main"}"#).unwrap();
    let (code, json) = host.timber(&["publish", "--params", file.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["drive"], "d2", "{json}");
    assert!(host.holds_a_store_of("d2"));
    assert!(!host.holds_a_store_of("d1"));
}

#[test]
fn a_history_in_local_is_not_begun_again_in_the_drive_that_keeps_the_repository() {
    let host = Host::new();
    host.signs_as(STUDIO);
    let (version, _) = host.published(&host.land("feat: the site"));
    assert_eq!(version, "0.1.0");
    assert!(host.holds_a_store_of("local"));

    host.keeps_the_repository_in_d1();
    host.scratch.repo.write("web/more.txt", "more");
    let second = host.land("feat: the site grows");
    let (code, json) = host.timber(&["publish", &second]);
    assert_eq!(code, Some(1), "{json}");
    let words = json.to_string();
    assert!(words.contains("--drive local"), "{words}");
    assert!(words.contains("timber rebuild --drive d1"), "{words}");
    assert!(!host.holds_a_store_of("d1"), "the refusal made a store");

    let (code, json) = host.timber(&["rebuild", "--drive", "d1"]);
    assert_eq!(code, Some(0), "{json}");
    let (code, json) = host.timber(&["publish", &second]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["drive"], "d1", "{json}");
    assert_eq!(
        json["value"]["components"][0]["value"]["version"], "0.2.0",
        "{json}"
    );
}

// Requirement: A publish refused for what its store lacks names the store

/// The folder of the layout on the disk of the computer at `root`.
fn layout_of(root: &Path) -> PathBuf {
    root.join("home/.local/share/timber/layout")
}

/// `text` as the bindings file of the computer at `root`, `layout` its store.
fn bind(root: &Path, layout: &Path, text: &str) {
    let file = root.join("config/timber/config.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let store = format!("[store]\nlayout = {:?}\n", layout.display().to_string());
    fs::write(file, store + text).unwrap();
}

/// A landing whose one check ran on `studio`, and a clone of it on `laptop`.
struct TwoComputers {
    scratch: Scratch,
    studio: PathBuf,
    laptop: PathBuf,
    clone: Repo,
    landed: String,
}

impl TwoComputers {
    /// The run's file and its signed result pushed to the layout on studio's
    /// own disk, and a landing that names the result.
    fn new() -> TwoComputers {
        let scratch = Scratch::new();
        let repo = &scratch.repo;
        reached_by_ssh(&repo.path, &scratch.remote, ADDRESS, "studio");
        let recorder = Recorder::new(repo, true, &scratch.path().join("keys"));
        let extra = format!(
            "\n[projections]\nsite = \"file\"\n\n\
             [signers.{STUDIO}]\nssh = \"{}\"\nkinds = [\"verdict\"]\nchecks = [\"{CHECK}\"]\n",
            recorder.public_key(STUDIO)
        );
        policy_file(repo, &[("site", CHECK)], &extra);
        repo.commit("feat: the site");
        repo.push();

        let made = archive();
        let ran = Ran::made(CHECK, BUILD, &Digest::of(&made));
        let run = recorder.sign(STUDIO, "c0ffee", SYSTEM, &[ran]);
        let folder = scratch.path().join("run");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("{BUILD}.tar.gz")), &made).unwrap();
        fs::write(folder.join("signed-result.json"), &run).unwrap();
        let studio = scratch.path().join("computers/studio");
        bind(&studio, &layout_of(&studio), "");
        let args = ["push", folder.to_str().unwrap(), "--json"];
        let (code, pushed) = answered(command(&studio, &repo.path, &args));
        assert_eq!(code, Some(0), "{pushed}");
        let landed = recorder.land_with(&[&format!("{CHECK}@{SYSTEM} {}", Digest::of(&run))]);

        let clone = scratch.clone_as("laptops-clone");
        reached_by_ssh(&clone.path, &scratch.remote, ADDRESS, "studio");
        TwoComputers {
            studio,
            laptop: scratch.path().join("computers/laptop"),
            clone,
            landed,
            scratch,
        }
    }

    /// The landing published by laptop, bound to the store `layout`, with no
    /// moon to build with: its exit, and the answer of the one component.
    fn published_by_laptop(&self, layout: &Path) -> (Option<i32>, Value) {
        let key = self.scratch.path().join(LAPTOP);
        keygen(&key, "host@laptop");
        let text = format!(
            "\n[landing]\nsluice = {{ remote = \"origin\" }}\n\n\
             [signing]\nsigner = \"{LAPTOP}\"\nkey = {:?}\n",
            key.display().to_string()
        );
        bind(&self.laptop, layout, &text);
        let args = ["publish", &self.landed, "--json"];
        let mut command = command(&self.laptop, &self.clone.path, &args);
        command.env("PATH", self.scratch.path_of("git-and-sh", &["git", "sh"]));
        let (code, json) = answered(command);
        (code, json["value"]["components"][0].clone())
    }
}

/// The names of what `dir` holds.
fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap();
    entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn another_computer_with_a_layout_of_its_own_is_refused_naming_it_and_offers_nothing() {
    let computers = TwoComputers::new();
    let own = layout_of(&computers.laptop);
    let (code, component) = computers.published_by_laptop(&own);
    assert_eq!(code, Some(1), "{component}");
    assert_eq!(component["error"]["kind"], "refused", "{component}");
    let words = component["error"].to_string();
    let asked = format!("timber asked the store layout {}", own.display());
    for named in [asked.as_str(), "pushed to another store", CHECK] {
        assert!(words.contains(named), "no {named} in {words}");
    }
    let index = fs::read(own.join("index.json")).unwrap();
    let index: Value = serde_json::from_slice(&index).unwrap();
    assert_eq!(index["manifests"], json!([]), "something was offered");
}

#[test]
fn another_computer_of_the_same_store_offers_the_version_and_builds_nothing() {
    let computers = TwoComputers::new();
    let shared = layout_of(&computers.studio);
    let (code, component) = computers.published_by_laptop(&shared);
    assert_eq!(code, Some(0), "{component}");
    assert_eq!(component["value"]["published"], "version", "{component}");
    let artifact = &component["value"]["artifacts"][0];
    assert_eq!(artifact["output"], "site", "{component}");
    let bytes = Digest::parse(artifact["bytes"].as_str().unwrap()).unwrap();
    let held = Layout::open(&shared).unwrap().read(&bytes);
    assert_eq!(held, Ok(Held::Bytes(WROTE.to_vec())));

    // moon's cache holds the archive that studio pushed, rendered for the
    // restore, and nothing of a run of moon, here and in the checkout.
    let clone = &computers.clone.path;
    let builds = clone.join(".git/timber/builds").join(&computers.landed);
    for at in [clone, &builds] {
        let cache = at.join(".moon/cache");
        assert_eq!(names(&cache), ["outputs"], "{}", cache.display());
    }
    let outputs = clone.join(".moon/cache/outputs");
    let pushed = format!("{BUILD}.tar.gz");
    assert_eq!(names(&outputs), [pushed.as_str()]);
    assert_eq!(fs::read(outputs.join(pushed)).unwrap(), archive());
}

/// Each command that takes both `--drive` and `--json`, as the command line
/// declares them.
fn takes_a_drive_and_json() -> Vec<String> {
    let line = timber_command::Cli::command();
    let mut names: Vec<String> = line
        .get_subcommands()
        .filter(|command| {
            ["drive", "json"]
                .iter()
                .all(|flag| command.get_arguments().any(|a| a.get_long() == Some(flag)))
        })
        .map(|command| command.get_name().to_string())
        .collect();
    names.sort();
    names
}

/// Whatever a command answers, its standard output is one JSON text, and the
/// line that says which drive it takes is on standard error.
#[test]
fn each_command_with_a_drive_prints_one_json_text_and_says_its_drive_on_standard_error() {
    let host = Host::new();
    host.signs_as(STUDIO);
    let landed = host.land("feat: the site");
    let table: [&[&str]; 9] = [
        &["publish", &landed],
        &["follow", "0.1.0"],
        &["promote", "0.1.0", "--to", "beta"],
        &["apply", "production"],
        &["rebuild"],
        &["status"],
        &["qualify", "0.1.0", "--for", "beta"],
        &["policy"],
        &["init"],
    ];
    let mut named: Vec<&str> = table.iter().map(|args| args[0]).collect();
    named.sort_unstable();
    assert_eq!(named, takes_a_drive_and_json(), "the table's commands");

    for args in table {
        // `timber_said` reads the whole of standard output as one JSON text.
        let (_, json, said) = host.timber_said(&[args, &["--drive", "d1"]].concat());
        assert!(
            json.get("answer").is_some() != json.get("error").is_some(),
            "{args:?}: {json}"
        );
        assert!(
            said.lines()
                .any(|line| line == "drive d1, which --drive names"),
            "{args:?} said on standard error: {said}"
        );
    }
}
