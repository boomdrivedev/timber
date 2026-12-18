//! timber's own `nix_cache` adapter, a definition timber ships, read by
//! the one reader as a host's or a repository's is, and bound on every
//! host by its name: the version's list of store paths pushed to a Nix
//! binary cache, an attic cache, `<server>:<cache>`, or a Cachix cache by
//! its name. Its apply is one run of `sh -c <script>` in the checkout at
//! the version's revision, its settings and the version's folder of
//! files its arguments, never its text: the script checks the settings
//! and the list, reads the machine's system from Nix, makes every package
//! of `<build>.<system>` with one `nix build` of the checkout's flake,
//! refuses before any push where the paths made are not the list, and
//! pushes the list's paths with `attic push` or `cachix push`. It names
//! no read, since a cache keeps no marker of what it applied.
//!
//! No run reads the host's own Cachix settings, nor a git variable that
//! points at another repository: `drop` removes every `CACHIX_*` and each
//! of the git repository's variables. Cachix's token is handed by value
//! in `CACHIX_AUTH_TOKEN`, read from the file the host's credentials name;
//! the script takes it into a variable of its own, unsets it before any
//! run of Nix, and hands it back to `cachix`'s one command alone, whose
//! `--config` names a file absent from the operation's own folder. attic
//! reads its token from its own configuration on the host, and a token
//! beside `attic` is refused (timber-meets-each-system-through-an-adapter,
//! timber-keeps-no-credential).

/// The adapter's name.
pub const NAME: &str = "nix_cache";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("nix_cache.toml");

#[cfg(test)]
mod tests {
    use super::super::definition::Handed;
    use super::*;
    use crate::profiles::target::shipped;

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
        for optional in ["attic", "cachix"] {
            assert_eq!(nix_cache.settings[optional].default.as_deref(), Some(""));
        }
        for required in ["build", "list"] {
            assert_eq!(nix_cache.settings[required].default, None);
        }
        assert_eq!(nix_cache.credentials, Some(Handed::Value));
        assert!(nix_cache.at_revision);
        assert_eq!(
            nix_cache.drop,
            [
                "CACHIX_*",
                "GIT_DIR",
                "GIT_WORK_TREE",
                "GIT_INDEX_FILE",
                "GIT_COMMON_DIR",
                "GIT_OBJECT_DIRECTORY",
                "GIT_ALTERNATE_OBJECT_DIRECTORIES",
                "GIT_PREFIX",
            ]
        );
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
}
