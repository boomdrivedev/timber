//! timber's own `nix_cache` adapter, a definition timber ships, read by
//! the one reader as a host's or a repository's is, and bound on every
//! host by its name: the version's list of store paths pushed to a Nix
//! binary cache, an attic cache, `<server>:<cache>`, or a Cachix cache by
//! its name. Its apply is one run of `sh -c <script>` in a worktree at
//! the version's revision, its settings and the version's folder of
//! files its arguments, never its text: the script checks the settings
//! and the list, reads the machine's system from Nix, makes every package
//! of `<build>.<system>` with one `nix build` of the flake there,
//! refuses before any push where the paths made are not the list, and
//! pushes the list's paths with `attic push` or `cachix push`. It names
//! no read, since a cache keeps no marker of what it applied.
//!
//! No run reads the host's own Cachix settings, nor a git variable that
//! points at another repository, since `pass_env` names none of them. What it
//! names is Nix's own, the SSH agent and the folders of settings, by which Nix
//! fetches a private input and attic finds its token; each reaches a bolt's version
//! only where the installation names it. Cachix's token is handed by value
//! in `CACHIX_AUTH_TOKEN`, the installation's credential;
//! the script takes it into a variable of its own, unsets it before any
//! run of Nix, and hands it back to `cachix`'s one command alone, whose
//! `--config` names a file absent from the operation's own folder. attic
//! reads its token from its own configuration on the host, and a token
//! beside `attic` is refused (timber-meets-each-system-through-an-adapter,
//! timber-keeps-no-credential).

use timber_seams::{Installation, TargetPlace};

use super::table::Table;

/// The adapter's name.
pub const NAME: &str = "nix_cache";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("nix_cache.toml");

/// None: a cache holds each path by its hash, so no version overwrites
/// another's.
pub fn place(_: &Installation, _: &Table) -> Option<TargetPlace> {
    None
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::ffi::OsStr;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    use serde_json::{json, Value};
    use timber_fakes::FakeStore;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, CredentialName, Given, Installation,
        InstallationName, OutputName, OutputSetting, RepositoryName, SeamError, SeamResult, Target,
    };

    use super::super::definition::{Handed, Kind, Typed};
    use super::super::tests::{git_at, in_a_tree_of_its_own, publish, refused};
    use super::super::Adapter;
    use super::*;
    use crate::credentials::file::stand_in::given as handing;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call, Ran};
    use crate::profiles::target::shipped;

    const CHECKOUT: &str = "/work/flake";
    const TOKEN: &str = "cachix-token-5e6f7a";
    const CREDENTIAL: &str = "CACHIX_BOOMDRIVE";

    /// What the core hands each operation: `CACHIX_BOOMDRIVE`, the token
    /// and a newline.
    fn given() -> Given {
        handing(&[(CREDENTIAL, &format!("{TOKEN}\n"))])
    }

    /// The installation `cache-darwin` of `flake`, its table `table`.
    fn cache(table: Value) -> Installation {
        Installation {
            name: InstallationName::new("cache-darwin"),
            channel: ChannelId::new(Some(ComponentName::new("flake")), ChannelName::new("beta")),
            waits: false,
            settings: table,
        }
    }

    /// boomdrive's Cachix cache for `aarch64-darwin`.
    fn on_cachix() -> Installation {
        cache(json!({
            "cachix": "boomdrive",
            "build": "packages",
            "list": "set-aarch64-darwin",
            "credentials": { "CACHIX_AUTH_TOKEN": CREDENTIAL },
        }))
    }

    /// The fleet's attic cache of `swancloud`.
    fn on_attic() -> Installation {
        cache(json!({
            "attic": "fleet:swancloud",
            "build": "packages",
            "list": "swancloud-srv",
        }))
    }

    /// The target over timber's own definition, through `store`.
    fn target(store: &FakeStore) -> Adapter {
        let definition = shipped()
            .unwrap()
            .into_iter()
            .find(|d| d.name == NAME)
            .unwrap();
        Adapter::new(
            definition,
            Path::new(CHECKOUT),
            Ok(RepositoryName {
                owner: "acme".into(),
                name: "flake".into(),
            }),
            crate::profiles::target::one_store(store.clone()),
        )
    }

    /// What an unreadable answer names, and its words.
    fn unread<T: std::fmt::Debug>(answer: SeamResult<T>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    /// The script timber's own definition runs, as `sh -c` is handed it.
    fn script() -> String {
        let definition = shipped()
            .unwrap()
            .into_iter()
            .find(|d| d.name == NAME)
            .unwrap();
        definition.apply[0][2].clone()
    }

    /// The arguments the script is handed after its text, in order.
    const ARGUMENTS: [&str; 9] = [
        "nix_cache",
        "{{component}}",
        "{{installation}}",
        "{{attic}}",
        "{{cachix}}",
        "{{build}}",
        "{{list}}",
        "{{files}}",
        "{{scratch}}",
    ];

    // Requirement: The Nix cache target is a definition timber ships

    #[test]
    fn the_shipped_definition_reads() {
        let shipped = shipped().unwrap();
        let nix_cache = shipped
            .iter()
            .find(|d| d.name == NAME)
            .expect("timber ships nix_cache");
        assert_eq!(nix_cache.origin, "timber's own nix_cache");
        let settings: Vec<&str> = nix_cache.settings.keys().map(String::as_str).collect();
        assert_eq!(settings, ["attic", "build", "cachix", "list"]);
        let kinds: Vec<Kind> = nix_cache.settings.values().map(|s| s.kind).collect();
        assert_eq!(
            kinds,
            [Kind::String, Kind::String, Kind::String, Kind::Output]
        );
        for optional in ["attic", "cachix"] {
            assert_eq!(
                nix_cache.settings[optional].default,
                Some(Typed::String(String::new()))
            );
        }
        for required in ["build", "list"] {
            assert_eq!(nix_cache.settings[required].default, None);
        }
        assert_eq!(nix_cache.credentials, Some(Handed::Value));
        assert!(nix_cache.at_revision);
        for needed in ["NIX_CONFIG", "SSH_AUTH_SOCK", "XDG_CONFIG_HOME"] {
            assert!(nix_cache.pass_env.contains(&needed.to_string()), "{needed}");
        }
        assert!(nix_cache.env.is_empty());
        assert_eq!(nix_cache.folder, None);
        assert_eq!(nix_cache.read, None);
        let [run] = nix_cache.apply.as_slice() else {
            panic!("nix_cache's apply is {} runs", nix_cache.apply.len())
        };
        let [program, dash_c, script, arguments @ ..] = run.as_slice() else {
            panic!("nix_cache's apply runs {run:?}")
        };
        assert_eq!((program.as_str(), dash_c.as_str()), ("sh", "-c"));
        assert_eq!(arguments, ARGUMENTS);
        assert!(!script.contains("{{"), "the script holds a placeholder");
    }

    // Requirement: Apply is one run of a script that takes its settings as arguments

    /// An apply runs `sh` once, in a worktree at the version's
    /// revision, handed the script, `nix_cache` as its `$0`, and the
    /// component, the installation, each setting, the version's folder of
    /// files and the operation's own empty folder, each one argument; an
    /// attic cache bound by the same name is handed its own.
    #[test]
    fn an_apply_runs_sh_once_in_its_worktree_with_the_settings_as_its_arguments() {
        let store = FakeStore::new();
        let scratch: Rc<RefCell<Vec<(PathBuf, bool)>>> = Rc::default();
        let kept = scratch.clone();
        let sh = StandIn::new("sh", move |call: &Call| {
            let folder = PathBuf::from(&call.args[10]);
            let empty = fs::read_dir(&folder).is_ok_and(|mut d| d.next().is_none());
            kept.borrow_mut().push((folder, empty));
            Ok(Ran::exited(0, "", ""))
        });
        let _git = git_at("r2", "");
        let target = target(&store);
        let lists = [("set-aarch64-darwin", ""), ("swancloud-srv", "")];
        let version = publish(&store, Some("r2"), &lists, &[]);
        target.apply(&on_cachix(), &version, &given()).unwrap();
        target.apply(&on_attic(), &version, &given()).unwrap();

        let calls = sh.calls();
        let [cachix, attic] = calls.as_slice() else {
            panic!("sh ran {} times for two applies", calls.len())
        };
        let scratch = scratch.borrow();
        for ((call, settings), (folder, empty)) in [
            (cachix, ["", "boomdrive", "packages", "set-aarch64-darwin"]),
            (attic, ["fleet:swancloud", "", "packages", "swancloud-srv"]),
        ]
        .into_iter()
        .zip(scratch.iter())
        {
            in_a_tree_of_its_own(call.dir.as_deref(), ".");
            let files = call.var("TIMBER_FILES").unwrap().to_string_lossy();
            let mut expected = vec!["-c".to_string(), script(), "nix_cache".into()];
            expected.extend(["flake", "cache-darwin"].map(String::from));
            expected.extend(settings.map(String::from));
            expected.push(files.into_owned());
            expected.push(folder.to_string_lossy().into_owned());
            assert_eq!(call.args_text(), expected);
            assert!(*empty, "the operation's folder was not empty at the run");
            assert!(
                !folder.exists(),
                "the operation's folder outlived the apply"
            );
        }
        assert_ne!(scratch[0].0, scratch[1].0);
    }

    // Requirement: The token reaches cachix alone

    /// The run sees the token the installation's credential holds
    /// in `CACHIX_AUTH_TOKEN`, over the host's own, and none of the host's
    /// other `CACHIX_*` nor of its git variables; no argument holds it.
    #[test]
    fn the_run_sees_the_token_and_none_of_the_hosts_cachix_or_git_variables() {
        let store = FakeStore::new();
        let sh = StandIn::quiet("sh");
        let _git = git_at("r2", "");
        let target = target(&store);
        let version = publish(&store, Some("r2"), &[("set-aarch64-darwin", "")], &[]);
        let hosts = [
            ("CACHIX_AUTH_TOKEN", "the host's token"),
            ("CACHIX_SIGNING_KEY", "the host's signing key"),
            ("GIT_DIR", "/elsewhere/.git"),
            ("NIX_CONFIG", "access-tokens = github.com=a"),
        ];
        under_env(&hosts, || target.apply(&on_cachix(), &version, &given())).unwrap();
        let call = sh.calls().remove(0);
        assert_eq!(call.var("CACHIX_AUTH_TOKEN"), Some(OsStr::new(TOKEN)));
        assert_eq!(call.var("CACHIX_SIGNING_KEY"), None);
        assert_eq!(call.var("GIT_DIR"), None);
        assert!(call.var("NIX_CONFIG").is_some());
        assert!(
            !call.args_text().iter().any(|a| a.contains(TOKEN)),
            "an argument holds the token"
        );
    }

    // Requirement: The target's table names the cache, the build and the list, and nothing else

    /// A key the definition does not read, a token, closures or the
    /// profile in code's credential, is unreadable naming the
    /// installation and the key, and no program is run.
    #[test]
    fn a_key_the_definition_does_not_read_runs_nothing() {
        let store = FakeStore::new();
        let sh = StandIn::quiet("sh");
        let git = git_at("r2", "");
        let target = target(&store);
        let version = publish(&store, Some("r2"), &[("swancloud-srv", "")], &[]);
        for (key, value) in [
            ("token", json!("a token")),
            ("closures", json!(["swancloud-srv"])),
            ("credential", json!(CREDENTIAL)),
        ] {
            let mut installation = on_attic();
            installation.settings[key] = value;
            let (what, said) = unread(target.apply(&installation, &version, &given()));
            assert_eq!(
                what,
                format!("setting {key} of installation cache-darwin of flake")
            );
            assert!(
                said.starts_with(&format!(
                    "the table names {key}, which the nix_cache adapter does not read"
                )),
                "{said}"
            );
        }
        assert!(sh.calls().is_empty() && git.calls().is_empty());
    }

    // Requirement: Apply reads the version's list from its files

    #[test]
    fn a_list_that_is_a_path_runs_nothing() {
        let store = FakeStore::new();
        let sh = StandIn::quiet("sh");
        let git = git_at("r2", "");
        let target = target(&store);
        let version = publish(&store, Some("r2"), &[("swancloud-srv", "")], &[]);
        let mut installation = on_attic();
        installation.settings["list"] = json!("../swancloud-srv");
        let (what, said) = unread(target.apply(&installation, &version, &given()));
        assert_eq!(what, "setting list of installation cache-darwin of flake");
        assert!(said.contains("\"../swancloud-srv\""), "{said}");
        assert!(sh.calls().is_empty() && git.calls().is_empty());
    }

    #[test]
    fn a_version_without_the_list_runs_nothing() {
        let store = FakeStore::new();
        let sh = StandIn::quiet("sh");
        let _git = git_at("r2", "");
        let target = target(&store);
        let version = publish(&store, Some("r2"), &[("set-aarch64-darwin", "")], &[]);
        let said = refused(target.apply(&on_attic(), &version, &given()));
        assert!(
            said.contains("version 1.2.0") && said.contains("swancloud-srv"),
            "{said}"
        );
        assert!(sh.calls().is_empty(), "sh was run");
        assert_eq!(
            target.outputs(&on_attic()),
            Ok(vec![OutputSetting {
                key: "list".into(),
                required: true,
                names: vec![OutputName::new("swancloud-srv")],
            }])
        );
    }

    // Requirement: Apply makes the flake in a worktree at the version's revision

    #[test]
    fn a_checkout_given_at_another_commit_runs_nothing() {
        let store = FakeStore::new();
        let sh = StandIn::quiet("sh");
        let _git = git_at("r3", "");
        let target = target(&store);
        target.run_in(Some(Path::new(CHECKOUT)));
        let version = publish(&store, Some("r2"), &[("swancloud-srv", "")], &[]);
        let said = refused(target.apply(&on_attic(), &version, &given()));
        assert!(
            said.starts_with("the checkout /work/flake is at r3, and version 1.2.0 is of r2"),
            "{said}"
        );
        assert!(sh.calls().is_empty(), "sh was run");
    }

    #[test]
    fn an_index_naming_no_revision_runs_nothing() {
        let store = FakeStore::new();
        let sh = StandIn::quiet("sh");
        let git = git_at("r2", "");
        let target = target(&store);
        let version = publish(&store, None, &[("swancloud-srv", "")], &[]);
        let said = refused(target.apply(&on_attic(), &version, &given()));
        assert_eq!(
            said,
            format!(
                "the index {} of version 1.2.0 names no revision, and the nix_cache adapter \
                 applies a version only in a checkout at its revision",
                version.index()
            )
        );
        assert!(sh.calls().is_empty() && git.calls().is_empty());
    }

    // Requirement: current and report are unread, since a cache keeps no marker

    /// current and report answer unread, saying the adapter reads
    /// nothing of what runs, and hand the token to no program, since none
    /// is run.
    #[test]
    fn current_and_report_are_unread_and_read_no_credential() {
        let store = FakeStore::new();
        let sh = StandIn::quiet("sh");
        let git = git_at("r2", "");
        let target = target(&store);
        let words = "the nix_cache adapter reads nothing of what runs, so it holds no marker of \
                     what it applied";
        for installation in [on_cachix(), on_attic()] {
            let what = "what installation cache-darwin of flake runs";
            assert_eq!(
                unread(target.current(&installation, &given())),
                (what.to_string(), words.to_string())
            );
            assert_eq!(
                unread(target.report(&installation, &given())),
                (what.to_string(), words.to_string())
            );
        }
        assert!(sh.calls().is_empty() && git.calls().is_empty());
    }

    // Requirement: A target answers the credentials its installation names

    /// An attic cache names no credential, and a Cachix cache the one its
    /// `credentials` maps `CACHIX_AUTH_TOKEN` to, read from the table
    /// alone.
    #[test]
    fn the_credentials_asked_are_the_tables() {
        let store = FakeStore::new();
        let target = target(&store);
        assert_eq!(target.credentials(&on_attic()), Ok(vec![]));
        assert_eq!(
            target.credentials(&on_cachix()),
            Ok(vec![CredentialName::of(CREDENTIAL).unwrap()])
        );
    }
}
