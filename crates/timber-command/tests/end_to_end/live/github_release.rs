//! The GitHub release target, its run against one repository: the
//! throwaway repository the host names in
//! `env.TIMBER_TOOLS_GITHUB_RELEASE` of its `devenv.local.nix`, as
//! `<owner>/<name>#<token file>`, where `<owner>/<name>` is a repository
//! on github.com no one uses, and `<token file>` a file holding only a
//! token that may write its contents and its deployments, which a person makes. The `gh` is
//! the one the tree pins, `TIMBER_TOOLS_GH_CLI`, never the `gh` on a
//! person's path: the target is the adapter over timber's own
//! `github_release` definition with each run's program that `gh`, read
//! as a host's definition is read, in the clone
//! (timbers-binary-tests-key-each-program-by-its-store-path).
//!
//! Each test clones the repository into its own directory with the host's
//! own git credential, and publishes five versions, A to E, of one
//! component from five commits on a branch of the run's own, through the
//! core over the fakes' build and the file projection: each with its notes
//! and the outputs `timber-proof-a.txt` and `timber-proof-b.txt`, the `-b`
//! of C, D and E of other bytes. Each publish pushes its tag to the
//! repository.
//!
//! The first test runs the target group over the profile; then A, B and A
//! again are applied, each release's text, assets, digests and draft
//! state, the release GitHub marks latest, current and report checked
//! after each, and the second apply of A uploading nothing. A draft of
//! C's tag is made with `gh`, as an apply that stopped after its draft
//! leaves it, and C applied: C's tag has one release, published, latest,
//! holding both assets.
//!
//! Each release checked, of either test, holds each output's checksum file
//! too, `<output>.sha256`, by the digest of its line: the output's SHA-256,
//! two spaces, its name and a newline. It holds `timber-proof.json` too, with
//! the bytes of the version's proof, whose moves are stand-ins that nobody
//! signed. After the last apply of A, which uploads nothing, A is handed one
//! more move, as after a way back that no apply followed, and that file alone
//! is written again.
//!
//! The second applies D, E and D again through an installation whose
//! table sets `draft = true`, as a GitHub Action's release is held. After
//! each, the release is still a draft, `v0` names the applied version's
//! commit, current answers its index, and report its index and its
//! release's `updated_at`. A person's publish of A, not marked latest, is
//! made with `gh`, and A applied through the same table: A stays
//! published with that person's text and no file but the proof, and `v0`
//! names its commit. No draft apply marks a release
//! latest, so the first test's checks of it hold beside the second.
//!
//! The third tells GitHub of three deploys through the maker of tellings
//! that `timber apply` is bound to: A's deployment is active once it
//! succeeded and inactive once B's did, and C's, which failed, leaves B's
//! active.
//!
//! Every release, deployment, tag and branch a run made is removed at its end, and
//! `v0` where an apply of the run set it, at one of the run's commits,
//! through `gh` itself, whatever the run answered.
//!
//! Its token is a file a person makes, so it runs by hand under
//! `check-github-release` and in no gate task
//! (no-gate-check-needs-a-persons-sign-in), and it refuses to run, naming
//! the setting, on a host that names no repository, rather than pass
//! without running.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output as Ran, Stdio};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use tempfile::TempDir;
use timber_command::profiles::projection::file::FileProjection;
use timber_command::profiles::store::recorded::Recorded;
use timber_command::profiles::target::adapter::{self, definition, Adapter};
use timber_command::profiles::target::file_artifact::{self, Words};
use timber_command::profiles::target::{github_release, Reaching};
use timber_command::profiles::tools::{self, Bound, Tellers};
use timber_conformance::seams::target::{self, TargetRig};
use timber_conformance::Rig;
use timber_core::{publish, Ask, History, Published};
use timber_fakes::{form, FakeStore, Fakes};
use timber_seams::{
    canonical, version_name, Branch, BuildId, ChannelId, ChannelName, ComponentName, Deploy,
    DeployState, Digest, Ecosystem, EcosystemName, Envelope, Failure, Given, Held, Installation,
    InstallationAddress, InstallationId, InstallationName, IntegrationName, Manifest, Name,
    Outcome, OutputName, OutputSetting, Projection, Put, Report, RepositoryName, Revision, Seam,
    SeamResult, SignerId, Source, Store, Target, TargetProfile, ToolTold, Tools, Verified, Version,
};

use crate::handed::{given, given_from};

/// The setting a host names its throwaway repository by.
const SETTING: &str = "TIMBER_TOOLS_GITHUB_RELEASE";

/// The setting naming the `gh` the tree pins.
const CLI: &str = "TIMBER_TOOLS_GH_CLI";

/// The component the versions are of, and its two outputs.
const COMPONENT: &str = "timber-proof";
const OUTPUT_A: &str = "timber-proof-a.txt";
const OUTPUT_B: &str = "timber-proof-b.txt";

/// The credential's name, as the installations' tables give it.
const CREDENTIAL: &str = "TIMBER_PROOF";

/// A credential GitHub refuses, which the unreadable installation names,
/// and its value.
const REFUSED: &str = "TIMBER_PROOF_REFUSED";
const REFUSED_TOKEN: &str = "timber-proof-is-no-token";

/// The identity the publishes sign as.
const HOST: &str = "host";

/// The major version tag a draft table's apply sets, each version being
/// 0.x.
const MAJOR: &str = "v0";

/// The repository the host names, and the token's file; a panic naming
/// the setting where it names none.
struct Setting {
    repository: RepositoryName,
    token: PathBuf,
}

fn setting() -> Setting {
    let named = std::env::var(SETTING).unwrap_or_default();
    let read = named
        .trim()
        .split_once('#')
        .and_then(|(repository, token)| {
            let (owner, name) = repository.split_once('/')?;
            let named = !owner.is_empty() && !name.is_empty() && !name.contains('/');
            (named && !token.is_empty()).then(|| Setting {
                repository: RepositoryName {
                    owner: owner.into(),
                    name: name.into(),
                },
                token: PathBuf::from(token),
            })
        });
    read.unwrap_or_else(|| {
        panic!(
            "the GitHub release run names no repository: set env.{SETTING} in devenv.local.nix \
             to `<owner>/<name>#<token file>`, a throwaway repository on github.com no one uses, \
             and a file holding only a token that may write its contents and its deployments"
        )
    })
}

/// The `gh` the tree pins; a panic naming its setting where the shell
/// names none.
fn cli() -> PathBuf {
    match std::env::var_os(CLI) {
        Some(cli) if !cli.is_empty() => PathBuf::from(cli),
        _ => panic!("{CLI} names no gh: run the proof in the repository's devenv shell"),
    }
}

/// git run in `dir` with the host's own credential and no prompt,
/// answering what it printed; a panic with its words where it fails.
fn git(dir: &Path, args: &[&str]) -> String {
    let ran = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", "timber's proof")
        .env("GIT_AUTHOR_EMAIL", "proof@timber.invalid")
        .env("GIT_COMMITTER_NAME", "timber's proof")
        .env("GIT_COMMITTER_EMAIL", "proof@timber.invalid")
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("git could not be started: {e}"));
    assert!(
        ran.status.success(),
        "git {}: {}",
        args.join(" "),
        String::from_utf8_lossy(&ran.stderr)
    );
    String::from_utf8_lossy(&ran.stdout).trim().to_string()
}

/// A store that answers a read of a digest it was told stands for
/// another with what that other holds, so the suite can hand the target
/// a version at a digest of its own choosing.
#[derive(Clone)]
struct Aliased {
    store: FakeStore,
    aliases: Rc<RefCell<BTreeMap<Digest, Digest>>>,
}

impl Store for Aliased {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.store.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.store.put_artifact(manifest)
    }
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        self.store.put_copy(manifest, digest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.store.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.store.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.store.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.store.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        let to = self.aliases.borrow().get(digest).cloned();
        self.store.read(to.as_ref().unwrap_or(digest))
    }
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        let to = self.aliases.borrow().get(digest).cloned();
        self.store.bytes_of(to.as_ref().unwrap_or(digest))
    }
    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>> {
        self.store.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.store.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        listed: &timber_seams::Pushed,
    ) -> SeamResult<()> {
        self.store.remove_cache_entry(build, listed)
    }
}

/// One version published: as the core verified it, the commit it was
/// published from, its notes, and each output's bytes.
struct Made {
    verified: Verified,
    revision: Revision,
    notes: String,
    outputs: Vec<(&'static str, Vec<u8>)>,
}

impl Made {
    /// `release` holds each output uploaded under its name with its bytes'
    /// digest, and its `<output>.sha256` with the digest of its line, as
    /// `shasum -a 256` prints it.
    fn attached(&self, release: &Value, after: &str) {
        self.proven(release, after);
        let assets = release["assets"].as_array().unwrap();
        for (output, bytes) in &self.outputs {
            let digest = Digest::of(bytes);
            let line = format!("{}  {output}\n", digest.hex());
            for (name, digest) in [
                (output.to_string(), digest),
                (format!("{output}.sha256"), Digest::of(line.as_bytes())),
            ] {
                let asset = assets
                    .iter()
                    .find(|a| a["name"] == name)
                    .unwrap_or_else(|| panic!("{after}: the release holds no {name}: {release}"));
                assert_eq!(asset["state"], "uploaded", "{after}: {asset}");
                assert_eq!(asset["digest"], digest.as_str(), "{after}: {asset}");
            }
        }
    }
}

impl Made {
    /// `release` holds the version's proof, by the digest of its bytes.
    fn proven(&self, release: &Value, after: &str) {
        let digest = Digest::of(&proof_of(&self.verified));
        let assets = release["assets"].as_array().unwrap();
        let asset = assets
            .iter()
            .find(|asset| asset["name"] == github_release::PROOF)
            .unwrap_or_else(|| panic!("{after}: the release holds no proof: {release}"));
        assert_eq!(asset["state"], "uploaded", "{after}: {asset}");
        assert_eq!(asset["digest"], digest.as_str(), "{after}: {asset}");
    }
}

/// The bytes of the proof that a release of `version` holds, which read as a
/// proof with every move that the version was handed over with.
fn proof_of(version: &Verified) -> Vec<u8> {
    let nothing = (Default::default(), Default::default());
    let moves = version.moves().to_vec();
    let bytes = canonical(&timber_seams::Proof::new(
        nothing.0,
        nothing.1,
        vec![],
        moves,
    ));
    let read: timber_seams::Proof = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(read.moves, version.moves());
    bytes
}

/// The first `n` moves of the run's channel, stand-ins that name no version.
fn moves(n: usize) -> Vec<Envelope> {
    (0..n)
        .map(|n| form::signed_by(HOST, format!("{{\"move\":{n}}}").into_bytes()))
        .collect()
}

/// The repository the run stands on: the setting and its token, the
/// clone, the five versions published, the target, and the branch and
/// tags the run made, removed with their releases when it is dropped.
struct Proof {
    _dir: TempDir,
    setting: Setting,
    token: String,
    branch: String,
    versions: [Made; 5],
    store: Aliased,
    target: Adapter,
    /// The versions the group's rig hands out in turn, A first.
    handed: Cell<usize>,
}

impl Proof {
    fn new() -> Proof {
        let setting = setting();
        let gh = cli();
        let token = fs::read_to_string(&setting.token)
            .unwrap_or_else(|e| panic!("{SETTING} names {}: {e}", setting.token.display()))
            .trim_end()
            .to_string();
        let dir = TempDir::new().unwrap();
        let run = format!(
            "{:x}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let branch = format!("timber-proof/{run}");
        let prefix = format!("timber-proof-{run}-v");
        let clone = dir.path().join("clone");
        let address = format!("https://github.com/{}.git", setting.repository);
        git(
            dir.path(),
            &["clone", "-q", &address, clone.to_str().unwrap()],
        );
        git(&clone, &["checkout", "-q", "-b", &branch]);

        let fakes = Fakes::new();
        fakes.signer.hold(&SignerId::new(HOST));
        let store = Aliased {
            store: fakes.store.clone(),
            aliases: Rc::default(),
        };
        let mut published = Vec::new();
        for (n, b) in ["one", "one", "two", "three", "four"]
            .into_iter()
            .enumerate()
        {
            published.push(Proof::publish(
                &fakes,
                &clone,
                &branch,
                &prefix,
                n,
                b,
                dir.path(),
            ));
        }
        let versions: [Made; 5] = published.try_into().ok().unwrap();

        let target = Adapter::new(
            hosts_definition(&gh, &dir.path().join("config.toml")),
            &clone,
            Ok(setting.repository.clone()),
            Reaching {
                stores: Box::new(timber_fakes::OneStore(store.clone())),
                drive_store: Box::new(timber_fakes::FakeDriveStore::new()),
                store: Box::new(store.clone()),
            },
        );
        Proof {
            _dir: dir,
            setting,
            token,
            branch,
            versions,
            store,
            target,
            handed: Cell::new(0),
        }
    }

    /// The `n`-th version published through the core from a commit of its
    /// own on `branch`, its `-b` output holding `b`: the policy file
    /// declares the component on the first, each commit is a feature of
    /// the component pushed to the repository, and the publish pushes the
    /// version's tag there
    /// (the-version-is-derived-and-claimed-before-anything-is-packed).
    fn publish(
        fakes: &Fakes,
        clone: &Path,
        branch: &str,
        prefix: &str,
        n: usize,
        b: &str,
        dir: &Path,
    ) -> Made {
        if n == 0 {
            let policy = format!(
                "[[component]]\nname = \"{COMPONENT}\"\n\
                 outputs = [\"{OUTPUT_A}\", \"{OUTPUT_B}\"]\n\
                 paths = [\"timber-proof/**\"]\nprefix = \"{prefix}\"\n\
                 projections = {{ \"{OUTPUT_A}\" = \"file\", \"{OUTPUT_B}\" = \"file\" }}\n"
            );
            fs::create_dir_all(clone.join(".config")).unwrap();
            fs::write(clone.join(".config/timber.toml"), policy).unwrap();
        }
        fs::create_dir_all(clone.join("timber-proof")).unwrap();
        fs::write(
            clone.join(format!("timber-proof/{n}.txt")),
            format!("commit {n}\n"),
        )
        .unwrap();
        git(clone, &["add", "-A"]);
        git(
            clone,
            &[
                "commit",
                "-q",
                "-m",
                &format!("feat: timber's proof grows {n}"),
            ],
        );
        git(clone, &["push", "-q", "-u", "origin", branch]);
        let revision = Revision::new(git(clone, &["rev-parse", "HEAD"]));

        let outputs = vec![
            (OUTPUT_A, b"a, made by timber's proof\n".to_vec()),
            (
                OUTPUT_B,
                format!("b {b}, made by timber's proof\n").into_bytes(),
            ),
        ];
        let built = dir.join(format!("built-{n}"));
        fs::create_dir_all(&built).unwrap();
        for (output, bytes) in &outputs {
            let file = built.join(output);
            fs::write(&file, bytes).unwrap();
            fakes.build.made(
                &revision,
                &OutputName::new(*output),
                Report {
                    build: BuildId::new(format!("{output}@{}", &revision.as_str()[..12])),
                    outcome: Outcome::Pass,
                    files: vec![file.display().to_string()],
                },
            );
        }
        // The fake policy declares what the committed policy file does.
        let component = ComponentName::new(COMPONENT);
        let outputs_named: Vec<OutputName> = [OUTPUT_A, OUTPUT_B]
            .iter()
            .map(|o| OutputName::new(*o))
            .collect();
        fakes.policy.declares_at_revision(
            &revision,
            timber_seams::Declarations {
                components: vec![timber_seams::Component {
                    name: component.clone(),
                    outputs: outputs_named.clone(),
                    paths: vec!["timber-proof/**".into()],
                    prefix: prefix.into(),
                }],
                projections: BTreeMap::from([(
                    component,
                    outputs_named
                        .into_iter()
                        .map(|o| (o, Ecosystem::new("file")))
                        .collect(),
                )]),
                ..timber_seams::Declarations::one_component()
            },
        );
        let branch = Branch::new(branch);
        fakes.landing.land(&branch, &revision);
        let mut seams = fakes.seams();
        seams.projections = BTreeMap::from([(
            Ecosystem::new("file"),
            Box::new(FileProjection::new()) as Box<dyn Projection>,
        )]);
        let history = History::open(clone).expect("the clone opens");
        let ask = Ask {
            branch,
            revision: revision.clone(),
            component: Some(ComponentName::new(COMPONENT)),
            signer: SignerId::new(HOST),
            store: Source::new(Seam::Store, timber_fakes::PROFILE),
            tree: clone.display().to_string(),
            at: timber_fakes::NOW,
            drive: None,
            fresh_mark: timber_seams::Mark::of([7; 16]),
            visibility: Ok(timber_core::Visibility::Public),
        };
        let mut answered = publish(&seams, &history, &ask)
            .expect("the publish answered")
            .components;
        assert_eq!(answered.len(), 1, "{answered:?}");
        let Ok(Published::Version {
            version,
            tag,
            index,
            ..
        }) = answered.remove(0).1
        else {
            panic!("version {n} was not published")
        };
        assert!(tag.starts_with(prefix), "{tag}");
        let verified = Verified::new(
            index,
            version,
            tag,
            Source::new(Seam::Store, timber_fakes::PROFILE),
        )
        .with_proof(Ok(timber_seams::Proof::new(
            Default::default(),
            Default::default(),
            vec![],
            vec![],
        )))
        .with_moves(moves(n + 1));
        let notes = notes(&fakes.store, &verified);
        Made {
            verified,
            revision,
            notes,
            outputs,
        }
    }

    fn repo(&self) -> String {
        format!("github.com/{}", self.setting.repository)
    }

    /// The `gh` the tree pins run with `args` as the profile runs it: an
    /// empty configuration folder of its own, no `GH_*` or `GITHUB_*`
    /// variable of the host's, and the token in `GH_TOKEN`.
    fn gh(&self, args: &[&str]) -> Ran {
        self.try_gh(&self.token, args)
            .unwrap_or_else(|e| panic!("{} could not be started: {e}", cli().display()))
    }

    /// [`Proof::gh`] with `token`, answering why where `gh` could not be
    /// started.
    fn try_gh(&self, token: &str, args: &[&str]) -> std::io::Result<Ran> {
        let config = tempfile::TempDir::new()?;
        let mut command = Command::new(cli());
        for (name, _) in std::env::vars_os() {
            let text = name.to_string_lossy();
            if text.starts_with("GH_") || text.starts_with("GITHUB_") {
                command.env_remove(&name);
            }
        }
        command
            .args(args)
            .env("GH_CONFIG_DIR", config.path())
            .env("GH_TOKEN", token)
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1")
            .stdin(Stdio::null())
            .output()
    }

    /// What `gh` printed, as JSON, where it exits 0; a panic with its
    /// words otherwise.
    fn gh_json(&self, args: &[&str]) -> Value {
        let ran = self.gh(args);
        assert!(
            ran.status.success(),
            "gh {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&ran.stderr)
        );
        serde_json::from_slice(&ran.stdout).unwrap()
    }

    /// The release of `tag` as GitHub holds it.
    fn release(&self, tag: &str) -> Value {
        self.gh_json(&[
            "release",
            "view",
            tag,
            "--repo",
            &self.repo(),
            "--json",
            "tagName,name,body,isDraft,isPrerelease,assets",
        ])
    }

    /// The tag of the release GitHub marks latest, where it marks one.
    fn latest(&self) -> Option<String> {
        let path = format!("repos/{}/releases/latest", self.setting.repository);
        let ran = self.gh(&["api", "--hostname", "github.com", &path]);
        if !ran.status.success() {
            let words = String::from_utf8_lossy(&ran.stderr);
            assert!(words.contains("Not Found (HTTP 404)"), "{words}");
            return None;
        }
        let latest: Value = serde_json::from_slice(&ran.stdout).unwrap();
        latest["tag_name"].as_str().map(str::to_string)
    }

    /// How many releases, drafts among them, the repository holds of
    /// `tag`, or `gh`'s words where it cannot say.
    fn releases_of(&self, tag: &str) -> Result<usize, String> {
        let path = format!("repos/{}/releases?per_page=100", self.setting.repository);
        let filter = format!(".[] | select(.tag_name == \"{tag}\") | .id");
        let args = [
            "api",
            "--hostname",
            "github.com",
            "--paginate",
            &path,
            "--jq",
            &filter,
        ];
        let ran = self.try_gh(&self.token, &args).map_err(|e| e.to_string())?;
        if !ran.status.success() {
            return Err(String::from_utf8_lossy(&ran.stderr).into_owned());
        }
        Ok(String::from_utf8_lossy(&ran.stdout).lines().count())
    }

    /// The ids of the assets of `tag`'s release, by name.
    fn asset_ids(&self, tag: &str) -> BTreeMap<String, Value> {
        let release = self.release(tag);
        release["assets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| (a["name"].as_str().unwrap().to_string(), a["id"].clone()))
            .collect()
    }

    /// The credential each of the run's own installations names, as an
    /// apply hands it: the operator's token.
    fn given(&self) -> Given {
        given_from(CREDENTIAL, &self.setting.token)
    }

    /// The installation `name`, following the component's channel, its
    /// release carrying both outputs and the version's proof, with the token
    /// `credential` names.
    fn installation(&self, name: &str, credential: &str) -> Installation {
        Installation {
            name: InstallationName::new(name),
            channel: ChannelId::new(
                Some(ComponentName::new(COMPONENT)),
                ChannelName::new("stable"),
            ),
            waits: false,
            settings: json!({
                "credential": credential,
                "files": [OUTPUT_A, OUTPUT_B],
                "proof": true,
            }),
        }
    }

    /// The installation `name`, following the component's channel, a
    /// GitHub Action's release carrying both outputs: its table sets
    /// `draft = true`.
    fn draft_installation(&self, name: &str) -> Installation {
        let mut installation = self.installation(name, CREDENTIAL);
        installation.settings["draft"] = json!(true);
        installation
    }

    /// The commit [`MAJOR`] names in the repository, none where GitHub
    /// holds no such tag, or `gh`'s words where it cannot say.
    fn major_commit(&self) -> Result<Option<String>, String> {
        let path = format!("repos/{}/git/ref/tags/{MAJOR}", self.setting.repository);
        let ran = self
            .try_gh(&self.token, &["api", "--hostname", "github.com", &path])
            .map_err(|e| e.to_string())?;
        if !ran.status.success() {
            let words = String::from_utf8_lossy(&ran.stderr).into_owned();
            return match words.contains("Not Found (HTTP 404)") {
                true => Ok(None),
                false => Err(words),
            };
        }
        let referred: Value = serde_json::from_slice(&ran.stdout).map_err(|e| e.to_string())?;
        Ok(referred["object"]["sha"].as_str().map(str::to_string))
    }

    /// When GitHub says `tag`'s release, a draft or published, was last
    /// updated, from the list of the repository's releases.
    fn updated_at(&self, tag: &str) -> String {
        let path = format!("repos/{}/releases?per_page=100", self.setting.repository);
        let filter = format!(".[] | select(.tag_name == \"{tag}\") | .updated_at");
        let args = [
            "api",
            "--hostname",
            "github.com",
            "--paginate",
            &path,
            "--jq",
            &filter,
        ];
        let ran = self.gh(&args);
        assert!(
            ran.status.success(),
            "the releases of {tag}: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
        String::from_utf8_lossy(&ran.stdout).trim().to_string()
    }

    /// Version `n`'s release, applied through a draft table, is a draft titled by
    /// its tag, its text the version's notes, holding each output and its
    /// checksum file; [`MAJOR`] names the version's commit; current answers its
    /// index, and report its index and its release's `updated_at`.
    fn kept(&self, installation: &Installation, n: usize, after: &str) {
        let version = &self.versions[n];
        let tag = version.verified.tag();
        let release = self.release(tag);
        assert_eq!(release["isDraft"], true, "{after}: {release}");
        assert_eq!(release["isPrerelease"], false, "{after}: {release}");
        assert_eq!(release["name"], tag, "{after}: {release}");
        let body = release["body"].as_str().unwrap().replace("\r\n", "\n");
        assert_eq!(body.trim_end(), version.notes.trim_end(), "{after}");
        version.attached(&release, after);
        assert_eq!(
            self.major_commit(),
            Ok(Some(version.revision.to_string())),
            "{after}: {MAJOR}"
        );
        let index = version.verified.index();
        assert_eq!(
            self.target.current(installation, &self.given()),
            Ok(index.clone()),
            "{after}"
        );
        let running = self
            .target
            .report(installation, &self.given())
            .unwrap_or_else(|not| panic!("report after {after}: {not:?}"));
        assert_eq!(&running.digest, index, "{after}");
        assert_eq!(running.converged_at, self.updated_at(tag), "{after}");
    }

    /// The store names version `n` at `digest`, as the suite hands it.
    fn named_at(&self, n: usize, digest: &Digest) {
        let verified = &self.versions[n].verified;
        let name = version_name(&ComponentName::new(COMPONENT), verified.tag());
        let at = self.store.resolve(&name).unwrap();
        self.store.name(&name, digest, Some(&at)).unwrap();
    }

    /// Version `n`'s release is published, not a prerelease, titled by
    /// its tag, its text the version's notes, holding each output and its
    /// checksum file, and GitHub marks it latest;
    /// current and report answer its index.
    fn released(&self, installation: &Installation, n: usize, after: &str) {
        let version = &self.versions[n];
        let tag = version.verified.tag();
        let release = self.release(tag);
        assert_eq!(release["isDraft"], false, "{after}: {release}");
        assert_eq!(release["isPrerelease"], false, "{after}: {release}");
        assert_eq!(release["name"], tag, "{after}: {release}");
        let body = release["body"].as_str().unwrap().replace("\r\n", "\n");
        assert_eq!(body.trim_end(), version.notes.trim_end(), "{after}");
        version.attached(&release, after);
        assert_eq!(self.latest().as_deref(), Some(tag), "{after}");
        let index = version.verified.index();
        assert_eq!(
            self.target.current(installation, &self.given()),
            Ok(index.clone()),
            "{after}"
        );
        let running = self
            .target
            .report(installation, &self.given())
            .unwrap_or_else(|not| panic!("report after {after}: {not:?}"));
        assert_eq!(&running.digest, index, "{after}");
        assert!(!running.converged_at.is_empty(), "{after}");
    }
}

/// timber's own `github_release` definition with each run's program
/// `gh`, read through the one reader as the host's bindings file `file`
/// writes it.
fn hosts_definition(gh: &Path, file: &Path) -> definition::Definition {
    let mut written: toml::Table = toml::from_str(adapter::github_release::DEFINITION).unwrap();
    let own = written
        .get_mut("adapters")
        .and_then(|adapters| adapters.get_mut(adapter::github_release::NAME))
        .and_then(toml::Value::as_table_mut)
        .expect("timber's own definition holds [adapters.github_release]");
    let runs = own
        .get_mut("runs")
        .and_then(toml::Value::as_table_mut)
        .expect("timber's own definition names its runs");
    for (_, run) in runs.iter_mut() {
        let run = run.as_array_mut().expect("a run is a list");
        run[0] = toml::Value::String(gh.display().to_string());
    }
    definition::read(
        own,
        adapter::github_release::NAME,
        &file.display().to_string(),
    )
    .unwrap()
}

/// The notes `verified`'s index names, as the store holds them.
fn notes(store: &FakeStore, verified: &Verified) -> String {
    let source = github_release::source();
    let words = Words {
        file: "notes",
        carries: "notes",
    };
    let index = file_artifact::index(store, verified, &source).unwrap();
    let artifact = file_artifact::notes_of(&index, words, &source).unwrap();
    String::from_utf8(file_artifact::bytes(store, artifact, words, &source).unwrap()).unwrap()
}

impl Drop for Proof {
    /// Every release, tag and branch the run made removed, and [`MAJOR`]
    /// where an apply of the run set it, at one of the run's commits,
    /// through `gh` itself, whatever the run answered.
    fn drop(&mut self) {
        let repo = self.repo();
        let repository = self.setting.repository.to_string();
        for version in &self.versions {
            let tag = version.verified.tag();
            let releases = self.releases_of(tag).unwrap_or_else(|words| {
                eprintln!("the releases of {tag} were not read: {words}");
                0
            });
            for _ in 0..releases {
                self.removed(
                    &format!("the release of {tag}"),
                    &["release", "delete", tag, "--repo", &repo, "--yes"],
                );
            }
            let path = format!("repos/{repository}/git/refs/tags/{tag}");
            self.removed(
                &path,
                &["api", "--hostname", "github.com", "-X", "DELETE", &path],
            );
        }
        let ours: Vec<String> = self
            .versions
            .iter()
            .map(|m| m.revision.to_string())
            .collect();
        match self.major_commit() {
            Ok(Some(commit)) if ours.contains(&commit) => {
                let path = format!("repos/{repository}/git/refs/tags/{MAJOR}");
                self.removed(
                    &path,
                    &["api", "--hostname", "github.com", "-X", "DELETE", &path],
                );
            }
            Ok(_) => {}
            Err(words) => eprintln!("{MAJOR} was not read: {words}"),
        }
        let path = format!("repos/{repository}/git/refs/heads/{}", self.branch);
        self.removed(
            &path,
            &["api", "--hostname", "github.com", "-X", "DELETE", &path],
        );
    }
}

impl Proof {
    /// `what` removed with `gh` run with `args`, saying so where it was
    /// not, and never panicking, since a drop runs while a failed run
    /// unwinds.
    fn removed(&self, what: &str, args: &[&str]) {
        match self.try_gh(&self.token, args) {
            Ok(ran) if ran.status.success() => {}
            Ok(ran) => eprintln!(
                "{what} was not removed: {}",
                String::from_utf8_lossy(&ran.stderr)
            ),
            Err(e) => eprintln!("{what} was not removed: gh could not be started: {e}"),
        }
    }
}

/// The target group's rig over the profile and the repository: each
/// installation is one of its own, the unreadable one names a credential
/// GitHub refuses, and the foreign settings add a `token`; each
/// version handed is the next of A and B, so no scenario reads another's
/// release as its own.
struct GithubRig {
    proof: Rc<Proof>,
    installations: Cell<u32>,
}

impl GithubRig {
    fn next(&self, credential: &str) -> Installation {
        self.installations.set(self.installations.get() + 1);
        self.proof
            .installation(&format!("group-{}", self.installations.get()), credential)
    }
}

impl Rig for GithubRig {
    fn profile(&self) -> String {
        github_release::PROFILE.into()
    }
}

impl TargetRig for GithubRig {
    fn target(&self) -> &dyn Target {
        &self.proof.target
    }

    /// The next of A and B, read at `digest`, the store naming its version
    /// at `digest` as it names a version at its index.
    fn verified(&self, digest: &Digest) -> Verified {
        let n = self.proof.handed.get();
        assert!(n < 2, "the group asked for a third version");
        self.proof.handed.set(n + 1);
        let version = &self.proof.versions[n].verified;
        self.proof
            .store
            .aliases
            .borrow_mut()
            .insert(digest.clone(), version.index().clone());
        self.proof.named_at(n, digest);
        Verified::new(
            digest.clone(),
            version.version().clone(),
            version.tag(),
            Source::new(Seam::Store, timber_fakes::PROFILE),
        )
        .with_proof(Ok(timber_seams::Proof::new(
            Default::default(),
            Default::default(),
            vec![],
            vec![],
        )))
        .with_moves(version.moves().to_vec())
    }

    fn installation(&self, _head: Option<&Digest>) -> Installation {
        self.next(CREDENTIAL)
    }

    fn unreadable_installation(&self) -> (Installation, String) {
        let path = format!("repos/{}/releases", self.proof.setting.repository);
        let ran = self
            .proof
            .try_gh(REFUSED_TOKEN, &["api", "--hostname", "github.com", &path])
            .unwrap();
        assert!(!ran.status.success(), "GitHub took {REFUSED_TOKEN}");
        let words = String::from_utf8_lossy(&ran.stderr).trim().to_string();
        (self.next(REFUSED), words)
    }

    fn given(&self, installation: &Installation) -> Given {
        match installation.settings["credential"] == REFUSED {
            true => given(REFUSED, REFUSED_TOKEN),
            false => self.proof.given(),
        }
    }

    fn foreign_settings(&self) -> (Installation, String) {
        let mut installation = self.next(CREDENTIAL);
        installation.settings["token"] = json!("ghp_not_a_token");
        (installation, "token".into())
    }

    /// The files to attach, which a table may leave out.
    fn output_settings(&self) -> (Installation, Vec<OutputSetting>) {
        let mut installation = self.next(CREDENTIAL);
        installation.settings["files"] = json!(["app-arm64.tar.gz", "app-x64.tar.gz"]);
        let setting = OutputSetting {
            key: "files".into(),
            required: false,
            names: vec![
                OutputName::new("app-arm64.tar.gz"),
                OutputName::new("app-x64.tar.gz"),
            ],
        };
        (installation, vec![setting])
    }

    /// GitHub Actions, whose job's own token is the credential.
    fn credentials_given_by(&self) -> Option<String> {
        Some("github-actions".into())
    }
}

#[test]
fn the_target_group_passes_and_a_repository_releases_a_b_a_and_finishes_cs_draft() {
    let proof = Rc::new(Proof::new());

    let report = timber_conformance::run(target::GROUP, &target::scenarios(), &|| {
        Box::new(GithubRig {
            proof: Rc::clone(&proof),
            installations: Cell::new(0),
        }) as Box<dyn TargetRig>
    });
    report.assert();
    let inapplicable: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
    assert_eq!(
        inapplicable,
        [
            "applied where no marker is held",
            "handed the credentials it answered"
        ],
        "{report}"
    );
    // The store names each version at its own index again.
    for n in 0..2 {
        proof.named_at(n, &proof.versions[n].verified.index().clone());
    }

    let installation = proof.installation("proof", CREDENTIAL);
    let mut held = BTreeMap::new();
    for (step, n) in [0, 1, 0].into_iter().enumerate() {
        let version = &proof.versions[n].verified;
        let named = format!("apply {} of {}", step + 1, version.version());
        proof
            .target
            .apply(&installation, version, &proof.given())
            .unwrap_or_else(|not| panic!("{named}: {not:?}"));
        proof.released(&installation, n, &named);
        if step == 0 {
            held = proof.asset_ids(version.tag());
        }
    }
    assert_eq!(
        proof.asset_ids(proof.versions[0].verified.tag()),
        held,
        "the second apply of A uploaded its assets again"
    );

    // A runs, and its channel moved away and back since.
    let a = &proof.versions[0];
    let again = a.verified.clone().with_moves(moves(3));
    proof
        .target
        .keep_moves(&installation, &again, &proof.given())
        .unwrap_or_else(|not| panic!("the moves of A kept: {not:?}"));
    let mut after = proof.asset_ids(again.tag());
    let written = after.remove(github_release::PROOF);
    assert_ne!(written, held.remove(github_release::PROOF));
    assert_eq!(after, held, "another asset of A was uploaded again");
    let kept = Digest::of(&proof_of(&again));
    let release = proof.release(again.tag());
    let assets = release["assets"].as_array().unwrap();
    assert!(
        assets.iter().any(|asset| asset["digest"] == kept.as_str()),
        "{release}"
    );

    // A draft of C's tag, as an apply that stopped after making it leaves
    // it, finished by C's apply.
    let c = &proof.versions[2].verified;
    let made = proof.gh(&[
        "release",
        "create",
        c.tag(),
        "--repo",
        &proof.repo(),
        "--verify-tag",
        "--draft",
        "--title",
        c.tag(),
        "--notes",
        "a draft an apply left",
    ]);
    assert!(
        made.status.success(),
        "the draft of {}: {}",
        c.tag(),
        String::from_utf8_lossy(&made.stderr)
    );
    proof
        .target
        .apply(&installation, c, &proof.given())
        .unwrap_or_else(|not| panic!("the apply of C: {not:?}"));
    proof.released(&installation, 2, "the apply of C over its draft");
    assert_eq!(
        proof.releases_of(c.tag()),
        Ok(1),
        "C's tag has another release"
    );
}

#[test]
fn a_draft_table_keeps_d_and_e_drafts_moves_v0_with_each_and_leaves_a_published() {
    let proof = Proof::new();
    for made in &proof.versions {
        let version = made.verified.version();
        let major = semver::Version::parse(version.as_str())
            .unwrap_or_else(|e| panic!("version {version}: {e}"))
            .major;
        assert_eq!(format!("v{major}"), MAJOR, "version {version}");
    }

    let installation = proof.draft_installation("action");
    for (step, n) in [3, 4, 3].into_iter().enumerate() {
        let version = &proof.versions[n].verified;
        let named = format!("draft apply {} of {}", step + 1, version.version());
        proof
            .target
            .apply(&installation, version, &proof.given())
            .unwrap_or_else(|not| panic!("{named}: {not:?}"));
        proof.kept(&installation, n, &named);
    }

    // A, which a person published and did not mark latest, applied through
    // the draft table, stays published.
    let a = &proof.versions[0].verified;
    let made = proof.gh(&[
        "release",
        "create",
        a.tag(),
        "--repo",
        &proof.repo(),
        "--verify-tag",
        "--title",
        a.tag(),
        "--notes",
        "published by a person",
        "--latest=false",
    ]);
    assert!(
        made.status.success(),
        "the release of {}: {}",
        a.tag(),
        String::from_utf8_lossy(&made.stderr)
    );
    proof
        .target
        .apply(&installation, a, &proof.given())
        .unwrap_or_else(|not| panic!("the draft apply of A: {not:?}"));
    let release = proof.release(a.tag());
    assert_eq!(release["isDraft"], false, "{release}");
    assert_eq!(release["body"], "published by a person", "{release}");
    assert_eq!(release["assets"].as_array().unwrap().len(), 1, "{release}");
    proof.versions[0].proven(&release, "the draft apply of A, published");
    let commit = proof.versions[0].revision.to_string();
    assert_eq!(proof.major_commit(), Ok(Some(commit)), "{MAJOR}");
}

/// The deployments that a run makes on GitHub, of an installation of the
/// run's own, removed when it is dropped.
struct Shown<'a> {
    proof: &'a Proof,
    installation: String,
}

impl Shown<'_> {
    /// Version `n` told to GitHub as deployed, `ended` at its end.
    fn deployed(&self, tellers: &Tellers, n: usize, ended: DeployState) {
        let github = ToolTold {
            integration: IntegrationName::new("github"),
            adapter: TargetProfile::new("github"),
            credential: None,
            definition: None,
            settings: Default::default(),
            pass_env: Vec::new(),
            installations: vec![],
        };
        let deploy = Deploy {
            installation: InstallationId {
                component: Some(ComponentName::new(COMPONENT)),
                name: InstallationName::new(&self.installation),
            },
            channel: ChannelName::new("stable"),
            number: 1,
            address: Some(InstallationAddress::new("https://timber.dev")),
            version: self.proof.versions[n].verified.clone(),
        };
        let mut telling = tellers
            .open(&github, &deploy, &|| Ok(self.proof.given()))
            .unwrap();
        for state in [DeployState::Started, ended] {
            assert_eq!(telling.tell(&state), Ok(()), "{n} {state:?}");
        }
    }

    /// Where the deployments are, newest first.
    fn path(&self) -> String {
        format!(
            "repos/{}/deployments?per_page=100&environment={COMPONENT}-{}", // boom: allow environment
            self.proof.setting.repository, self.installation
        )
    }

    /// Each deployment's tag and its newest status, newest first.
    fn states(&self) -> Vec<(String, String)> {
        let api = |path: &str| {
            self.proof
                .gh_json(&["api", "--hostname", "github.com", path])
        };
        let listed = api(&self.path());
        let of = |deployment: &Value| {
            let statuses = api(&format!(
                "repos/{}/deployments/{}/statuses",
                self.proof.setting.repository, deployment["id"]
            ));
            let text = |value: &Value| value.as_str().unwrap().to_string();
            (text(&deployment["ref"]), text(&statuses[0]["state"]))
        };
        listed.as_array().unwrap().iter().map(of).collect()
    }
}

impl Drop for Shown<'_> {
    /// Each deployment made inactive, since GitHub removes no active one,
    /// and removed, and then the name that GitHub grouped them under.
    fn drop(&mut self) {
        let api = ["api", "--hostname", "github.com"];
        let repository = self.proof.setting.repository.to_string();
        let listed = self
            .proof
            .try_gh(&self.proof.token, &[&api[..], &[&self.path()]].concat())
            .ok()
            .and_then(|ran| serde_json::from_slice::<Value>(&ran.stdout).ok());
        let Some(Value::Array(listed)) = listed else {
            eprintln!("the deployments of {} were not read", self.installation);
            return;
        };
        for deployment in listed {
            let path = format!("repos/{repository}/deployments/{}", deployment["id"]);
            let statuses = format!("{path}/statuses");
            let inactive = [&api[..], &["-X", "POST", &statuses, "-f", "state=inactive"]].concat();
            self.proof.removed(&statuses, &inactive);
            let delete = [&api[..], &["-X", "DELETE", &path]].concat();
            self.proof.removed(&path, &delete);
        }
        let path = format!(
            "repos/{repository}/environments/{COMPONENT}-{}", // boom: allow environment
            self.installation
        );
        let delete = [&api[..], &["-X", "DELETE", &path]].concat();
        self.proof.removed(&path, &delete);
    }
}

#[test]
fn deployment_of_a_is_inactive_once_bs_succeeded_and_a_failed_c_leaves_b_active() {
    let proof = Proof::new();
    let shown = Shown {
        proof: &proof,
        installation: proof.branch.replace('/', "-"),
    };
    let gh = cli();
    let clone = proof._dir.path().join("clone");
    // GitHub is told with no file of the version, so no store is opened.
    let stores = Recorded::new(Ok(proof.setting.repository.clone()));
    let bound = Bound {
        github: tools::GITHUB.replace("\"gh\"", &format!("{:?}", gh.display().to_string())),
        ..Bound::here(
            "drv_proof".into(),
            &clone,
            Ok(proof.setting.repository.clone()),
            stores,
        )
    };
    let tellers = Tellers::new(bound);
    let tag = |n: usize| proof.versions[n].verified.tag().to_string();

    shown.deployed(&tellers, 0, DeployState::Succeeded);
    assert_eq!(shown.states(), [(tag(0), "success".into())]);

    shown.deployed(&tellers, 1, DeployState::Succeeded);
    let after_b = [
        (tag(1), "success".to_string()),
        (tag(0), "inactive".to_string()),
    ];
    assert_eq!(shown.states(), after_b);

    let why = Failure::unreported(&InstallationId {
        component: Some(ComponentName::new(COMPONENT)),
        name: InstallationName::new(&shown.installation),
    });
    shown.deployed(&tellers, 2, DeployState::Failed { why });
    let after_c = [vec![(tag(2), "failure".to_string())], after_b.to_vec()].concat();
    assert_eq!(shown.states(), after_c);
}
