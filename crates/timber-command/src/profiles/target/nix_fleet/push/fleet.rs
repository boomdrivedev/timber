//! The push profile's commands against the fleet, Nix and the machine,
//! behind a trait of the profile's own, which is no seam: the target seam
//! stays the one interface (each-seam-is-reached-through-one-interface).
//! [`Clan`] runs `clan`, `nix` and `nix-store` from the host's `PATH`,
//! which on a deployer is the fleet's own shell, so each is the version
//! the fleet pins; what each prints on a failure is the answer, verbatim
//! (absent-refused-and-unreadable-are-three-answers). Each run sees, of the
//! host's variables, the few that every program of an adapter sees and those
//! that the installation names in `pass_env`, those of [`NEEDED`] among them
//! ([`passed`](crate::profiles::target::adapter::held_back::passed)). A test's
//! scripted fleet answers in their place.

use std::path::{Path, PathBuf};

use timber_seams::{Ended, SeamError, SeamResult, Source, Why};

use super::marker::{marked, MarkerPath, Read};
use crate::profiles::run::{Ran, Tool};
use crate::profiles::target::nix_closure::StorePath;

/// The configurations a fleet's flake names its machines' systems
/// under, in the order the toplevel is looked for in them.
pub(super) const CONFIGURATIONS: [&str; 2] = ["nixosConfigurations", "darwinConfigurations"];

/// The host's variables that clan, the Nix and the SSH that it starts, and the
/// programs that open its secrets read.
pub(super) const NEEDED: [&str; 52] = [
    // The person's agent and what ssh and git ask by.
    "SSH_AUTH_SOCK",
    "SSH_ASKPASS",
    "SSH_ASKPASS_REQUIRE",
    "GIT_SSH",
    "GIT_SSH_COMMAND",
    "GIT_CONFIG_GLOBAL",
    // Nix's own settings, and where it keeps its files.
    "NIX_CONFIG",
    "NIX_USER_CONF_FILES",
    "NIX_CONF_DIR",
    "NIX_PATH",
    "NIX_REMOTE",
    "NIX_SSHOPTS",
    "NIX_STORE_DIR",
    "NIX_STATE_DIR",
    "NIX_CACHE_HOME",
    // The person, their terminal and their folders.
    "USER",
    "LOGNAME",
    "TERM",
    "NO_COLOR",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "XDG_CONFIG_HOME",
    "XDG_CONFIG_DIRS",
    "XDG_CACHE_HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "XDG_RUNTIME_DIR",
    // What opens clan's secrets: sops, age, gpg, pass and passage.
    "SOPS_AGE_KEY",
    "SOPS_AGE_KEY_FILE",
    "SOPS_AGE_KEY_CMD",
    "SOPS_AGE_SSH_PRIVATE_KEY_FILE",
    "SOPS_AGE_RECIPIENTS",
    "SOPS_PGP_FP",
    "SOPS_GPG_EXEC",
    "SOPS_NIX_SECRET",
    "AGE_KEY",
    "AGE_KEYFILE",
    "GNUPGHOME",
    "GPG_TTY",
    "PASSWORD_STORE_DIR",
    "PASSAGE_DIR",
    "PASSAGE_IDENTITIES_FILE",
    // clan's own settings.
    "CLAN_DIR",
    "CLAN_CORE_PATH",
    "CLAN_AGE_STORE_DIR",
    "CLAN_LOAD_AGE_PLUGINS",
    "CLAN_NO_COMMIT",
    "CLAN_NO_SELECT_DISK_CACHE",
    "CLAN_CACHE_MAX_AGE_DAYS",
    "CLAN_PROVIDED_PACKAGES",
    "NIXOS_NO_CHECK",
    "PRJ_ROOT",
];

/// What the push profile asks of the fleet, each run seeing the host's
/// variables that `named` names beside the few that every program sees: those of
/// the installation's `pass_env` that the version may see.
pub(super) trait Fleet {
    /// The store path `machine`'s toplevel evaluates to in the flake at
    /// `flake`, under the first of [`CONFIGURATIONS`] naming it.
    fn eval_toplevel(&self, flake: &Path, machine: &str, named: &[&str]) -> SeamResult<String>;

    /// `root` realised in this host's Nix store from its substituters
    /// alone, building nothing; refused in Nix's words where it cannot be
    /// (a-reconciler-verifies-before-every-apply).
    fn realise(&self, root: &StorePath, named: &[&str]) -> SeamResult<()>;

    /// One `clan machines update` of `machine` from the flake at `flake`,
    /// with this host as the build host and host keys checked strictly.
    fn update(&self, flake: &Path, machine: &str, named: &[&str]) -> SeamResult<()>;

    /// What `machine` runs and its marker at `marker`, read in one run on
    /// it as the fleet at `flake` reaches it.
    fn read(
        &self,
        flake: &Path,
        machine: &str,
        marker: &MarkerPath,
        named: &[&str],
    ) -> SeamResult<Read>;

    /// The marker at `marker` on `machine` written whole: `head`, the
    /// marker's JSON up to its time, and the machine's time.
    fn mark(
        &self,
        flake: &Path,
        machine: &str,
        marker: &MarkerPath,
        head: &str,
        named: &[&str],
    ) -> SeamResult<()>;
}

/// The fleet's own tools, as the target names them.
pub(super) struct Clan {
    clan: Tool,
    nix: Tool,
    nix_store: Tool,
    source: Source,
}

impl Clan {
    /// clan as `clan`, nix as `nix` and nix-store as `nix_store`, each a
    /// path or a name found on `PATH`, answering as `source`.
    pub fn with_programs(
        clan: impl Into<PathBuf>,
        nix: impl Into<PathBuf>,
        nix_store: impl Into<PathBuf>,
        source: &Source,
    ) -> Clan {
        Clan {
            clan: Tool::new(clan, source.clone()),
            nix: Tool::new(nix, source.clone()),
            nix_store: Tool::new(nix_store, source.clone()),
            source: source.clone(),
        }
    }

    /// `nix eval` of `attribute` in the flake at `flake`, with `rest`.
    fn eval(
        &self,
        flake: &Path,
        attribute: &str,
        rest: &[&str],
        named: &[&str],
    ) -> SeamResult<Ran> {
        let installable = format!("{}#{attribute}", flake.display());
        let mut args = vec![
            "--extra-experimental-features",
            "nix-command flakes",
            "eval",
            installable.as_str(),
        ];
        args.extend(rest);
        seeing(&self.nix, named).ran(None, &args, &[], &[])
    }

    /// `clan ssh <machine>` running `script` with `sh -c` on the machine,
    /// with host keys checked strictly. clan's ssh answers no exit of the
    /// command it ran, so the run answers what it printed whatever it
    /// exits with, and the script's own end line says it finished.
    fn ssh(&self, flake: &Path, machine: &str, script: &str, named: &[&str]) -> SeamResult<Ran> {
        let args = [
            "ssh",
            machine,
            "--flake",
            &flake.display().to_string(),
            "--host-key-check",
            "strict",
            "-c",
            "sh",
            "-c",
            script,
        ];
        seeing(&self.clan, named).ran(None, &args, &[], &[])
    }

    /// Unreadable naming `what` on `machine`, carrying what `ran` printed
    /// on its stderr, trimmed, or its exit where it printed nothing.
    fn unfinished(&self, what: String, ran: &Ran) -> SeamError {
        let words = String::from_utf8_lossy(&ran.stderr).trim().to_string();
        SeamError::unreadable(
            &self.source,
            what,
            Some(if words.is_empty() {
                format!("clan ssh printed no answer, and {}", ran.status)
            } else {
                words
            }),
        )
    }
}

/// `tool`, seeing the few and what `named` names.
fn seeing(tool: &Tool, named: &[&str]) -> Tool {
    tool.clone().seeing(named)
}

impl Fleet for Clan {
    fn eval_toplevel(&self, flake: &Path, machine: &str, named: &[&str]) -> SeamResult<String> {
        let (mut said, mut ended) = (Vec::new(), None);
        for configurations in CONFIGURATIONS {
            let ran = self.eval(
                flake,
                configurations,
                &["--json", "--apply", "builtins.attrNames"],
                named,
            )?;
            if ran.code != Some(0) {
                let words = String::from_utf8_lossy(&ran.stderr).trim().to_string();
                said.push(format!("{configurations}: {words}"));
                ended = ran.code.map(Ended::Code);
                continue;
            }
            let names: Vec<String> = serde_json::from_slice(&ran.stdout).map_err(|e| {
                SeamError::unreadable(
                    &self.source,
                    format!(
                        "the names of {configurations} in the flake at {}",
                        flake.display()
                    ),
                    Some(format!("nix eval printed no list of names: {e}")),
                )
            })?;
            if !names.iter().any(|name| name == machine) {
                said.push(format!("{configurations} names no {machine}"));
                continue;
            }
            let attribute =
                format!("{configurations}.{machine}.config.system.build.toplevel.outPath");
            let ran = self.eval(flake, &attribute, &["--raw"], named)?;
            if ran.code != Some(0) {
                return Err(self.nix.failed(&["eval", attribute.as_str()], &ran));
            }
            return Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string());
        }
        Err(SeamError::unreadable(
            &self.source,
            format!(
                "the toplevel of {machine} in the flake at {}",
                flake.display()
            ),
            Some(said.join("; ")),
        )
        .ended(ended))
    }

    /// `max-jobs 0` stops a build on this host alone. A host whose Nix
    /// configuration names `builders` builds there each path that no
    /// substituter holds, so the run names no builder either.
    fn realise(&self, root: &StorePath, named: &[&str]) -> SeamResult<()> {
        let args = [
            "--realise",
            root.as_str(),
            "--option",
            "max-jobs",
            "0",
            "--option",
            "builders",
            "",
        ];
        let ran = seeing(&self.nix_store, named).ran(None, &args, &[], &[])?;
        if ran.code == Some(0) {
            return Ok(());
        }
        let words = String::from_utf8_lossy(&ran.stderr).trim().to_string();
        Err(SeamError::refused(
            &self.source,
            Why::Said,
            Some(if words.is_empty() {
                format!("nix-store --realise {root} with no build, {}", ran.status)
            } else {
                words
            }),
        ))
    }

    fn update(&self, flake: &Path, machine: &str, named: &[&str]) -> SeamResult<()> {
        let flake = flake.display().to_string();
        let args = [
            "machines",
            "update",
            machine,
            "--flake",
            &flake,
            "--build-host",
            "localhost",
            "--host-key-check",
            "strict",
        ];
        seeing(&self.clan, named)
            .output(None, &args, &[], &[], &[0])
            .map(drop)
    }

    fn read(
        &self,
        flake: &Path,
        machine: &str,
        marker: &MarkerPath,
        named: &[&str],
    ) -> SeamResult<Read> {
        let ran = self.ssh(flake, machine, &marker.read_script(), named)?;
        Read::parse(&ran.stdout).ok_or_else(|| {
            self.unfinished(
                format!("clan ssh {machine}: what it runs and the marker {marker}"),
                &ran,
            )
        })
    }

    fn mark(
        &self,
        flake: &Path,
        machine: &str,
        marker: &MarkerPath,
        head: &str,
        named: &[&str],
    ) -> SeamResult<()> {
        let ran = self.ssh(flake, machine, &marker.mark_script(head), named)?;
        if marked(&ran.stdout) {
            return Ok(());
        }
        Err(self.unfinished(
            format!("clan ssh {machine}: the write of the marker {marker}"),
            &ran,
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use timber_seams::{CredentialName, Given, Seam, SeamError, Source};

    use super::{Clan, Fleet, NEEDED};
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Ran};
    use crate::profiles::target::adapter::held_back::passed;
    use crate::profiles::target::nix_closure::StorePath;

    /// A stand-in for `nix-store` on a host whose Nix configuration names
    /// a remote builder: it builds there each path that no substituter
    /// holds, as Nix does, unless the run sets `builders` to nothing,
    /// where it refuses in Nix's words
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    fn nix_store() -> StandIn {
        StandIn::new("nix-store", |call| {
            let args = call.args_text();
            let builders = args
                .windows(2)
                .rev()
                .find(|pair| pair[0] == "builders")
                .map_or("ssh://builder x86_64-linux", |pair| pair[1].as_str());
            if builders.is_empty() {
                let words = "error: unable to start any build; either increase '--max-jobs' or \
                             enable remote builds.\n";
                return Ok(Ran::exited(1, "", words));
            }
            Ok(Ran::exited(0, "", format!("building on '{builders}'\n")))
        })
    }

    // Requirement: No run of the fleet sees a variable that nobody named

    #[test]
    fn a_run_sees_what_the_installation_names_and_none_of_what_clan_needs_beside_it() {
        let clan = StandIn::quiet("clan");
        let source = Source::new(Seam::Target, "clan");
        let fleet = Clan::with_programs(clan.program(), "nix", "nix-store", &source);
        let host = [
            ("SSH_AUTH_SOCK", "/run/agent"),
            ("SOPS_AGE_KEY_FILE", "/home/a/key"),
            ("FLEET_REGION", "west"),
            ("FLEET_OTHER", "theirs"),
            ("GIT_DIR", "/elsewhere/.git"),
            ("TIMBER_HOME", "/home/a"),
        ];
        assert!(NEEDED.contains(&"SOPS_AGE_KEY_FILE"));
        let table = ["SSH_AUTH_SOCK", "FLEET_REGION"].map(String::from);
        let given = Given::none();
        let named = passed(&table, &given);
        under_env(&host, || {
            let update = fleet.update(std::path::Path::new("/flake"), "srv", &named);
            update.unwrap();
        });
        let [call] = clan.calls().try_into().unwrap();
        assert!(call.var("PATH").is_some());
        for seen in ["SSH_AUTH_SOCK", "FLEET_REGION"] {
            assert!(call.var(seen).is_some(), "{seen}");
        }
        for not in ["SOPS_AGE_KEY_FILE", "FLEET_OTHER", "GIT_DIR", "TIMBER_HOME"] {
            assert_eq!(call.var(not), None, "{not}");
        }
    }

    // Requirement: A version sees what the installation names alone

    #[test]
    fn a_version_sees_of_what_clan_needs_what_the_installation_names() {
        let of_another = CredentialName::of("FLAKE_RELEASES").unwrap();
        let bolts = Given::none().for_a_bolts_version(BTreeSet::from([of_another]));
        let table = ["SSH_AUTH_SOCK", "FLAKE_RELEASES"].map(String::from);
        for given in [&Given::none(), &bolts] {
            assert!(passed(&[], given).is_empty());
        }
        assert_eq!(
            passed(&table, &Given::none()),
            ["SSH_AUTH_SOCK", "FLAKE_RELEASES"]
        );
        assert_eq!(passed(&table, &bolts), ["SSH_AUTH_SOCK"]);
    }

    // Requirement: Apply realises the root from substituters alone

    #[test]
    fn a_realise_builds_nothing_on_the_builders_the_hosts_nix_names() {
        let nix_store = nix_store();
        let source = Source::new(Seam::Target, "clan");
        let clan = Clan::with_programs("clan", "nix", nix_store.program(), &source);
        let root = StorePath::unchecked("/nix/store/0000000000000000000000000000000a-root");
        match clan.realise(&root, &[]) {
            Err(SeamError::Refused(refusal)) => assert_eq!(
                refusal.said.as_deref(),
                Some(
                    "error: unable to start any build; either increase '--max-jobs' or \
                     enable remote builds."
                )
            ),
            other => panic!("the realise built on the host's builders: {other:?}"),
        }
        let [call] = nix_store.calls().try_into().unwrap();
        assert_eq!(
            call.args_text(),
            [
                "--realise",
                root.as_str(),
                "--option",
                "max-jobs",
                "0",
                "--option",
                "builders",
                ""
            ]
        );
    }
}
