//! The clan push target, what a machine's shell and git make of the
//! profile's commands: the clan push target applied over stand-ins for
//! clan, nix and nix-store, scripts in the test's directory, whose `clan
//! ssh` runs the profile's mark and read scripts with this host's `sh`,
//! as the machine's shell runs them, with a state directory and a
//! `/run/current-system` of the test's own, and whose update switches
//! that link to the root; and the revision's worktree made by git in a
//! scratch checkout. The marker is written whole and read back by current
//! and report, through a worktree made once and reused; a marker the
//! machine cannot write is said, the switch made; a machine whose current
//! system cannot be read is unread in its shell's words. The scripts are
//! shell programs that only a shell proves, and the worktree is git's, so
//! its one test, which walks each of these, runs in the binary tier
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use timber_command::profiles::target::nix_closure;
use timber_command::profiles::target::nix_fleet::push::ClanPush;
use timber_fakes::FakeStore;
use timber_seams::{
    Artifact, ArtifactMeta, ChannelId, ChannelName, ComponentName, Ecosystem, EcosystemName, Given,
    IndexMeta, Installation, InstallationName, Manifest, RepositoryName, Revision, Running,
    SeamError, Store, Target, Verified, Version,
};

use crate::scratch::{self, Scratch};

/// The machine's component, its one output, a closure file, and the
/// machine.
const COMPONENT: &str = "swancloud-srv";
const MACHINE: &str = "srv";

/// The version applied, whose `'` the mark script quotes.
const VERSION: &str = "0.4.0-rc.1+it's";

/// The machine's closure root, under this host's store directory.
fn root() -> String {
    format!(
        "{}/0c7yzjm6jy3dxfyb8zd6x0fv1r6l1sbm-nixos-system-srv-25.05",
        nix_closure::store_dir()
    )
}

/// The repository the checkout is of, as the marker's path names it.
fn repository() -> RepositoryName {
    RepositoryName {
        owner: "afterthought".into(),
        name: "swancloud".into(),
    }
}

fn srv() -> Installation {
    Installation {
        name: InstallationName::new(MACHINE),
        channel: ChannelId::new(
            Some(ComponentName::new(COMPONENT)),
            ChannelName::new("stable"),
        ),
        waits: true,
        settings: json!({ "machine": MACHINE, "closure": COMPONENT }),
    }
}

/// `script` written executable at `path`.
fn program(path: &Path, script: &str) -> PathBuf {
    fs::write(path, script).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    path.to_path_buf()
}

/// A scratch checkout of a fleet, the machine played in the test's
/// directory, a store, and the target over them. The stand-in clan writes
/// the flake each update was handed to `updates`, and switches the link
/// `current` to the root; its ssh runs the script it is handed with `sh`,
/// `XDG_STATE_HOME` the directory `state` and `/run/current-system` the
/// link `current`. The stand-in nix answers the machine's name under
/// `nixosConfigurations` and its toplevel, the root; nix-store realises
/// every path.
struct Fleet {
    scratch: Scratch,
    machine: PathBuf,
    store: FakeStore,
    target: ClanPush,
}

impl Fleet {
    fn new() -> Fleet {
        let scratch = Scratch::new();
        let machine = scratch.path().join("machine");
        let bin = scratch.path().join("fleet-bin");
        fs::create_dir_all(&machine).unwrap();
        fs::create_dir_all(&bin).unwrap();
        let (at, root) = (machine.display(), root());
        let clan = program(
            &bin.join("clan"),
            &format!(
                "#!/bin/sh\n\
                 d='{at}'\n\
                 case \"$1 $2\" in\n\
                 'machines update')\n\
                   printf '%s\\n' \"$5\" >> \"$d/updates\"\n\
                   ln -sfn '{root}' \"$d/current\" ;;\n\
                 'ssh {MACHINE}')\n\
                   script=$(printf '%s\\n' \"${{10}}\" | sed \"s#/run/current-system#$d/current#g\")\n\
                   XDG_STATE_HOME=\"$d/state\" sh -c \"$script\" ;;\n\
                 *) echo \"the stand-in clan answers no $*\" >&2; exit 2 ;;\n\
                 esac\n"
            ),
        );
        let nix = program(
            &bin.join("nix"),
            &format!(
                "#!/bin/sh\n\
                 case \"$4\" in\n\
                 *'#nixosConfigurations') printf '[\"{MACHINE}\"]\\n' ;;\n\
                 *'#nixosConfigurations.{MACHINE}.config.system.build.toplevel.outPath') \
                   printf '%s' '{root}' ;;\n\
                 *) echo \"error: flake does not provide attribute '$4'\" >&2; exit 1 ;;\n\
                 esac\n"
            ),
        );
        let nix_store = program(&bin.join("nix-store"), "#!/bin/sh\nexit 0\n");
        let store = FakeStore::new();
        let target = ClanPush::with_programs(
            Box::new(timber_fakes::OneStore(store.clone())),
            &scratch.repo.path,
            Ok(repository()),
            clan,
            nix,
            nix_store,
        );
        Fleet {
            scratch,
            machine,
            store,
            target,
        }
    }

    /// The root's closure file published as version [`VERSION`] from the
    /// checkout's commit, and the version verified, as the core makes it.
    fn version(&self) -> Verified {
        let version = Version::new(VERSION);
        let layer = self
            .store
            .put_bytes(format!("{}\n", root()).as_bytes())
            .unwrap()
            .digest;
        let meta = ArtifactMeta::new(
            Ecosystem::new("file"),
            EcosystemName::new(COMPONENT),
            version.clone(),
        )
        .unwrap();
        let manifest = Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        };
        let digest = self.store.put_artifact(&manifest).unwrap().digest;
        let index = IndexMeta::new(
            ComponentName::new(COMPONENT),
            version.clone(),
            vec![Artifact { digest, meta }],
        )
        .unwrap()
        .with(
            Some(Revision::new(self.scratch.repo.head())),
            Some(repository()),
        );
        let index = self
            .store
            .put_artifact(&Manifest::Index(index))
            .unwrap()
            .digest;
        Verified::new(
            index,
            version,
            format!("{COMPONENT}-v{VERSION}"),
            timber_seams::Source::new(timber_seams::Seam::Store, "fake"),
        )
    }

    /// The directory the machine keeps the marker of `srv` in.
    fn markers(&self) -> PathBuf {
        self.machine
            .join("state/timber/markers/afterthought/swancloud")
            .join(COMPONENT)
    }

    /// The flake each update was handed, in order.
    fn updates(&self) -> Vec<PathBuf> {
        fs::read_to_string(self.machine.join("updates"))
            .unwrap_or_default()
            .lines()
            .map(PathBuf::from)
            .collect()
    }
}

/// What an unreadable answer names, and its words.
fn unreadable<T: std::fmt::Debug>(answer: Result<T, SeamError>) -> (String, String) {
    match answer {
        Err(SeamError::Unreadable(u)) => (u.what, u.said.expect("the words")),
        other => panic!("answered {other:?}, not unreadable"),
    }
}

#[test]
fn the_machine_switched_from_the_revisions_worktree_holds_its_marker_whole_and_current_reads_it() {
    let fleet = Fleet::new();
    let version = fleet.version();
    assert_eq!(fleet.target.apply(&srv(), &version, &Given::none()), Ok(()));

    // The marker is written whole, with the machine's time, and no
    // temporary file is left beside it.
    let names: Vec<String> = fs::read_dir(fleet.markers())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["srv.json"], "a temporary file was left");
    let marker: Value =
        serde_json::from_slice(&fs::read(fleet.markers().join("srv.json")).unwrap()).unwrap();
    assert_eq!(marker["index"], json!(version.index().as_str()));
    assert_eq!(marker["version"], json!(VERSION));
    assert_eq!(marker["closure"], json!(root()));
    let at = marker["at"].as_str().unwrap().to_string();
    assert_eq!(at.len(), "2026-11-06T10:00:00Z".len(), "{at}");
    assert!(at.ends_with('Z'), "{at}");

    // The update ran from the revision's worktree, a checkout of its
    // commit under the common git directory.
    let repo = &fleet.scratch.repo;
    let common = repo.git(&["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    let worktree = Path::new(&common).join("timber/fleet").join(repo.head());
    assert_eq!(fleet.updates(), std::slice::from_ref(&worktree));
    assert_eq!(scratch::git(&worktree, &["rev-parse", "HEAD"]), repo.head());

    // current and report read back what the mark wrote.
    assert_eq!(
        fleet.target.current(&srv(), &Given::none()),
        Ok(version.index().clone())
    );
    assert_eq!(
        fleet.target.report(&srv(), &Given::none()),
        Ok(Running {
            digest: version.index().clone(),
            converged_at: at,
            note: None,
        })
    );

    // A second apply reuses the worktree.
    assert_eq!(fleet.target.apply(&srv(), &version, &Given::none()), Ok(()));
    assert_eq!(fleet.updates(), [worktree.clone(), worktree.clone()]);
    let worktrees = repo.git(&["worktree", "list", "--porcelain"]);
    assert_eq!(worktrees.matches("worktree ").count(), 2, "{worktrees}");

    // A machine whose current system cannot be read answers in its
    // shell's words.
    fs::remove_file(fleet.machine.join("current")).unwrap();
    let (_, said) = unreadable(fleet.target.current(&srv(), &Given::none()));
    assert!(said.contains("current"), "{said}");

    // A marker the machine cannot write is said, with the switch made.
    let state = fleet.machine.join("state");
    fs::remove_dir_all(state.join("timber")).unwrap();
    fs::write(state.join("timber"), "a file, not a directory").unwrap();
    let (what, said) = unreadable(fleet.target.apply(&srv(), &version, &Given::none()));
    assert_eq!(
        what,
        "the marker ${XDG_STATE_HOME:-$HOME/.local/state}/timber/markers/afterthought/swancloud/\
         swancloud-srv/srv.json on srv"
    );
    let written = format!(
        "the switch to {} was made, and the marker could not be written: ",
        root()
    );
    let words = said
        .strip_prefix(&written)
        .unwrap_or_else(|| panic!("{said}"));
    assert!(!words.is_empty(), "the machine said nothing");
    assert_eq!(
        fleet.updates(),
        [worktree.clone(), worktree.clone(), worktree]
    );
}
