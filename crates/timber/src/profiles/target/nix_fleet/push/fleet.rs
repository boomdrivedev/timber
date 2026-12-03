//! The push profile's commands against the fleet, Nix and the machine,
//! behind a trait of the profile's own, which is no seam: the target seam
//! stays the one interface (each-seam-is-reached-through-one-interface).
//! [`Clan`] runs `clan`, `nix` and `nix-store` from the host's `PATH`,
//! which on a deployer is the fleet's own shell, so each is the version
//! the fleet pins; what each prints on a failure is the answer, verbatim
//! (absent-refused-and-unreadable-are-three-answers). A test's scripted
//! fleet answers in their place.

use std::path::{Path, PathBuf};

use timber_seams::{SeamError, SeamResult, Source, Why};

use super::marker::{marked, MarkerPath, Read};
use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};
use crate::profiles::target::nix_closure::StorePath;

/// The configurations a fleet's flake names its machines' systems
/// under, in the order the toplevel is looked for in them.
pub(super) const CONFIGURATIONS: [&str; 2] = ["nixosConfigurations", "darwinConfigurations"];

/// What the push profile asks of the fleet.
pub(super) trait Fleet {
    /// The store path `machine`'s toplevel evaluates to in the flake at
    /// `flake`, under the first of [`CONFIGURATIONS`] naming it.
    fn eval_toplevel(&self, flake: &Path, machine: &str) -> SeamResult<String>;

    /// `root` realised in this host's Nix store from its substituters
    /// alone, building nothing; refused in Nix's words where it cannot be
    /// (a-reconciler-verifies-before-every-apply).
    fn realise(&self, root: &StorePath) -> SeamResult<()>;

    /// One `clan machines update` of `machine` from the flake at `flake`,
    /// with this host as the build host and host keys checked strictly.
    fn update(&self, flake: &Path, machine: &str) -> SeamResult<()>;

    /// What `machine` runs and its marker at `marker`, read in one run on
    /// it as the fleet at `flake` reaches it.
    fn read(&self, flake: &Path, machine: &str, marker: &MarkerPath) -> SeamResult<Read>;

    /// The marker at `marker` on `machine` written whole: `head`, the
    /// marker's JSON up to its time, and the machine's time.
    fn mark(&self, flake: &Path, machine: &str, marker: &MarkerPath, head: &str) -> SeamResult<()>;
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
    fn eval(&self, flake: &Path, attribute: &str, rest: &[&str]) -> SeamResult<Ran> {
        let installable = format!("{}#{attribute}", flake.display());
        let mut args = vec![
            "--extra-experimental-features",
            "nix-command flakes",
            "eval",
            installable.as_str(),
        ];
        args.extend(rest);
        self.nix.ran(None, &args, GIT_REPOSITORY_ENV, &[])
    }

    /// `clan ssh <machine>` running `script` with `sh -c` on the machine,
    /// with host keys checked strictly. clan's ssh answers no exit of the
    /// command it ran, so the run answers what it printed whatever it
    /// exits with, and the script's own end line says it finished.
    fn ssh(&self, flake: &Path, machine: &str, script: &str) -> SeamResult<Ran> {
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
        self.clan.ran(None, &args, GIT_REPOSITORY_ENV, &[])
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

impl Fleet for Clan {
    fn eval_toplevel(&self, flake: &Path, machine: &str) -> SeamResult<String> {
        let mut said = Vec::new();
        for configurations in CONFIGURATIONS {
            let ran = self.eval(
                flake,
                configurations,
                &["--json", "--apply", "builtins.attrNames"],
            )?;
            if ran.code != Some(0) {
                let words = String::from_utf8_lossy(&ran.stderr).trim().to_string();
                said.push(format!("{configurations}: {words}"));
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
            let ran = self.eval(flake, &attribute, &["--raw"])?;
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
        ))
    }

    /// `max-jobs 0` stops a build on this host alone. A host whose Nix
    /// configuration names `builders` builds there each path that no
    /// substituter holds, so the run names no builder either.
    fn realise(&self, root: &StorePath) -> SeamResult<()> {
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
        let ran = self.nix_store.ran(None, &args, GIT_REPOSITORY_ENV, &[])?;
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

    fn update(&self, flake: &Path, machine: &str) -> SeamResult<()> {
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
        self.clan
            .output(None, &args, GIT_REPOSITORY_ENV, &[], &[0])
            .map(drop)
    }

    fn read(&self, flake: &Path, machine: &str, marker: &MarkerPath) -> SeamResult<Read> {
        let ran = self.ssh(flake, machine, &marker.read_script())?;
        Read::parse(&ran.stdout).ok_or_else(|| {
            self.unfinished(
                format!("clan ssh {machine}: what it runs and the marker {marker}"),
                &ran,
            )
        })
    }

    fn mark(&self, flake: &Path, machine: &str, marker: &MarkerPath, head: &str) -> SeamResult<()> {
        let ran = self.ssh(flake, machine, &marker.mark_script(head))?;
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
    use timber_seams::{Seam, SeamError, Source};

    use super::{Clan, Fleet};
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::Ran;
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

    // Requirement: Apply realises the root from substituters alone

    #[test]
    fn a_realise_builds_nothing_on_the_builders_the_hosts_nix_names() {
        let nix_store = nix_store();
        let source = Source::new(Seam::Target, "clan");
        let clan = Clan::with_programs("clan", "nix", nix_store.program(), &source);
        let root = StorePath::unchecked("/nix/store/0000000000000000000000000000000a-root");
        match clan.realise(&root) {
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
