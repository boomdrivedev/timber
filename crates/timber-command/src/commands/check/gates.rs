//! `.config/sluice.toml` as `timber check` reads it: by sluice's own
//! reader, taken whole at one revision of sluice, so timber keeps no
//! reading of that file (a-rule-two-tools-apply-has-one-owner). This is
//! the one file of timber that names sluice's crates, and it turns the
//! policy into the few parts the rules of a release rest on: main's gate,
//! each bolt's, the workflow each pool signs as, and the repository's one
//! command.

use std::path::Path;

use sluice_core::policy::{Policy, Pool, Rules};
use sluice_seams::Setting;
use timber_seams::{Seam, SeamError, SeamResult, Source};

use crate::profiles::policy::file::in_working_tree;
use timber_verify::written::key;

/// Where sluice's policy lies in a repository.
pub const SLUICE_FILE: &str = sluice_core::policy::POLICY_PATH;

/// The revision of sluice whose reader this is, as Cargo.lock names it. A
/// refusal names it, since a newer sluice may know a key that this one
/// refuses.
pub const SLUICE_REVISION: &str = "a2963842066b943185b9f2c4e37ddee5969156a8";

/// The branch whose gate each output's task stands in.
const MAIN: &str = "main";

/// What the pattern of a bolt's `[branches]` table begins with.
const BOLT: &str = "bolt/";

/// The kind of signer that is a workflow of the repository.
const GITHUB: &str = "github";

/// The runner of `[tests]` whose one check is the command that the table's
/// key of the same name gives.
const COMMAND: &str = "command";

/// The ref a pool's workflow runs at where its signer names none, as
/// sluice reads it.
const MAIN_REF: &str = "refs/heads/main";

/// What the rules of a release read of sluice's policy: the gate sluice
/// gives main, none where no table gives it one, each table whose pattern
/// begins `bolt/`, in the file's order, each pool that signs as a
/// workflow, the runner whose tasks its checks are, none where the file names
/// none, and the command that is the repository's one check, none where its
/// runner is another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gates {
    pub main: Option<Gate>,
    pub bolts: Vec<Gate>,
    pub pools: Vec<PoolWorkflow>,
    pub runner: Option<String>,
    pub command: Option<String>,
}

/// What a merge into one branch asks of sluice's policy ([`of_branch`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfBranch {
    pub gate: Option<Gate>,
    pub runner: Option<String>,
    pub command: Option<String>,
}

/// The gate of one `[branches]` table: its pattern, and the checks it
/// requires as written, a task by its name or a `#tag`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    pub pattern: String,
    pub require: Vec<String>,
}

impl Gate {
    fn of(pattern: &str, rules: &Rules) -> Gate {
        Gate {
            pattern: pattern.to_string(),
            require: rules.require.clone(),
        }
    }

    /// The table's header, as the file writes it.
    pub fn table(&self) -> String {
        format!("[branches.{}]", key(&self.pattern))
    }
}

/// The workflow a pool's jobs sign as: its path in the repository and the
/// ref it runs at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoolWorkflow {
    pub pool: String,
    pub workflow: String,
    pub at: String,
}

/// sluice's policy in the working tree whose root is `checkout`; none
/// where it holds no `.config/sluice.toml`, a repository with no merge
/// queue.
pub fn read_in(checkout: &Path) -> SeamResult<Option<Gates>> {
    let Some(bytes) = in_working_tree(&source(), checkout, SLUICE_FILE)? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes).map_err(|e| unreadable(&e.to_string()))?;
    read(&text).map(Some)
}

/// `text`, sluice's policy, read by sluice's reader; unreadable naming the
/// file in sluice's words, with the revision of sluice, where it refuses
/// the file.
pub fn read(text: &str) -> SeamResult<Gates> {
    let policy = parsed(text)?;
    let main = gate_of(&policy, MAIN)?;
    let bolts = policy
        .branches
        .iter()
        .filter(|(pattern, _)| pattern.starts_with(BOLT))
        .map(|(pattern, rules)| Gate::of(pattern, rules))
        .collect();
    let pools = policy
        .pools
        .iter()
        .filter_map(|pool| workflow_of(&policy, pool))
        .collect();
    Ok(Gates {
        main,
        bolts,
        pools,
        runner: text_of(&policy, "runner").cloned(),
        command: command_of(&policy),
    })
}

fn parsed(text: &str) -> SeamResult<Policy> {
    Policy::parse(text).map_err(|e| unreadable(&format!("{e:#}")))
}

/// The gate that `policy` gives `branch`: sluice's choice of the table first,
/// which refuses a tie, and then the pattern of the table it chose.
fn gate_of(policy: &Policy, branch: &str) -> SeamResult<Option<Gate>> {
    let said = |e: anyhow::Error| unreadable(&format!("{e:#}"));
    let Some(rules) = policy.rules_for(branch).map_err(said)? else {
        return Ok(None);
    };
    let at = policy.table_for(branch).map_err(said)?;
    Ok(at.map(|at| Gate::of(&policy.branches[at].0, rules)))
}

/// The gate that `text`, sluice's policy, gives `branch`, as sluice chooses its
/// table, none where it gives it none, with the runner whose tasks its checks
/// are and the command that is the repository's one check; unreadable as
/// [`read`] answers it.
pub fn of_branch(text: &str, branch: &str) -> SeamResult<OfBranch> {
    let policy = parsed(text)?;
    Ok(OfBranch {
        gate: gate_of(&policy, branch)?,
        runner: text_of(&policy, "runner").cloned(),
        command: command_of(&policy),
    })
}

/// The command that is the repository's one check, where its runner is
/// [`COMMAND`].
fn command_of(policy: &Policy) -> Option<String> {
    text_of(policy, "runner").filter(|runner| *runner == COMMAND)?;
    text_of(policy, COMMAND).cloned()
}

/// The text that `[tests]` gives `key`.
fn text_of<'a>(policy: &'a Policy, key: &str) -> Option<&'a String> {
    match policy.tests.get(key) {
        Some(Setting::Text(text)) => Some(text),
        _ => None,
    }
}

/// The workflow `pool`'s jobs sign as, where its signer is one.
fn workflow_of(policy: &Policy, pool: &Pool) -> Option<PoolWorkflow> {
    let (kind, Setting::Tables(tables)) = &policy.signers.get(&pool.signer)?.identity else {
        return None;
    };
    let table = tables.first().filter(|_| kind == GITHUB)?;
    let text = |key: &str| match table.get(key) {
        Some(Setting::Text(text)) => Some(text.clone()),
        _ => None,
    };
    Some(PoolWorkflow {
        pool: pool.name.clone(),
        workflow: text("workflow")?,
        at: text("ref").unwrap_or_else(|| MAIN_REF.to_string()),
    })
}

pub(crate) fn source() -> Source {
    Source::new(Seam::Host, "checkout")
}

fn unreadable(said: &str) -> SeamError {
    SeamError::unreadable(
        &source(),
        SLUICE_FILE,
        Some(format!(
            "{}\nread as sluice reads it at {SLUICE_REVISION}, the revision this timber holds",
            said.trim_end()
        )),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const POOLED: &str = r##"
[tests]
runner = "moon"

[systems]
linux-x64 = { os = "linux", arch = "x86_64" }

[signers.forge]
github = { workflow = ".github/workflows/sluice.yml", ref = "refs/heads/main" }

[pools.forge]
github = { workflow = ".github/workflows/sluice.yml" }
signer = "forge"
runners = { linux-x64 = "ubuntu-24.04" }

[branches."bolt/*"]
require = ["#check-static"]

[branches."teamless/example"]
require = ["#check-static"]

[branches.main]
require = ["#check-static", "web:dist"]
"##;

    fn gate(pattern: &str, require: &[&str]) -> Gate {
        Gate {
            pattern: pattern.into(),
            require: require.iter().map(|r| r.to_string()).collect(),
        }
    }

    // Requirement: timber check reads sluice's policy as sluice reads it

    #[test]
    fn the_gates_of_main_and_of_the_bolts_and_the_pools_workflow_are_read() {
        let gates = read(POOLED).unwrap();
        assert_eq!(
            gates,
            Gates {
                main: Some(gate("main", &["#check-static", "web:dist"])),
                bolts: vec![gate("bolt/*", &["#check-static"])],
                pools: vec![PoolWorkflow {
                    pool: "forge".into(),
                    workflow: ".github/workflows/sluice.yml".into(),
                    at: "refs/heads/main".into(),
                }],
                runner: Some("moon".into()),
                command: None,
            }
        );
        assert_eq!(gates.main.unwrap().table(), "[branches.main]");
        assert_eq!(gates.bolts[0].table(), "[branches.\"bolt/*\"]");
    }

    #[test]
    fn a_pool_whose_signer_names_no_ref_signs_at_main() {
        let gates = read(&POOLED.replace(", ref = \"refs/heads/main\"", "")).unwrap();
        assert_eq!(gates.pools[0].at, "refs/heads/main");
    }

    #[test]
    fn the_gate_of_main_is_the_one_sluice_gives_it() {
        let gates = read("[branches.\"*\"]\nrequire = [\"web:dist\"]\n").unwrap();
        assert_eq!(gates.main, Some(gate("*", &["web:dist"])));
        assert_eq!(gates.bolts, []);
    }

    #[test]
    fn a_policy_with_no_table_for_main_gives_main_no_gate() {
        let gates = read("[branches.\"bolt/*\"]\nrequire = [\"web:dist\"]\n").unwrap();
        assert_eq!(gates.main, None);
        assert_eq!(gates.bolts, [gate("bolt/*", &["web:dist"])]);
        assert_eq!(gates.pools, []);
    }

    #[test]
    fn the_one_command_is_read_where_the_runner_is_command() {
        let one = "command = \"sh run-tests.sh\"\n";
        for (tests, command) in [
            (
                format!("[tests]\nrunner = \"command\"\n{one}"),
                Some("sh run-tests.sh"),
            ),
            (format!("[tests]\nrunner = \"moon\"\n{one}"), None),
            ("[tests]\nrunner = \"moon\"\n".into(), None),
            ("[tests]\nrunner = \"command\"\n".into(), None),
            (String::new(), None),
        ] {
            assert_eq!(read(&tests).unwrap().command.as_deref(), command, "{tests}");
        }
    }

    #[test]
    fn a_key_the_reader_does_not_know_is_unreadable_in_sluices_words() {
        let Err(SeamError::Unreadable(u)) = read(&format!("{POOLED}\n[mystery]\nkey = 1\n")) else {
            panic!("a table sluice does not know is not unreadable")
        };
        assert_eq!(u.what, SLUICE_FILE);
        let said = u.said.unwrap();
        for named in ["mystery", "sluice", SLUICE_REVISION] {
            assert!(said.contains(named), "{said}");
        }
    }

    #[test]
    fn a_checkout_with_no_policy_of_sluices_reads_as_none() {
        let dir = tempfile::TempDir::new().unwrap();
        assert_eq!(read_in(dir.path()), Ok(None));
        std::fs::create_dir(dir.path().join(".config")).unwrap();
        std::fs::write(dir.path().join(SLUICE_FILE), POOLED).unwrap();
        assert_eq!(read_in(dir.path()), read(POOLED).map(Some));
    }

    /// Cargo.lock holds each crate of sluice's at the revision a refusal
    /// names, and no other.
    #[test]
    fn the_revision_named_is_the_one_the_build_takes() {
        let lock: toml::Table = toml::from_str(include_str!("../../../../../Cargo.lock")).unwrap();
        let mut held = Vec::new();
        for package in lock["package"].as_array().unwrap() {
            let name = package["name"].as_str().unwrap();
            if name.starts_with("sluice-") {
                let source = package["source"].as_str().unwrap();
                assert!(
                    source.ends_with(&format!("#{SLUICE_REVISION}")),
                    "{name}: {source}"
                );
                held.push(name);
            }
        }
        assert_eq!(
            held,
            [
                "sluice-core",
                "sluice-events",
                "sluice-seams",
                "sluice-setup"
            ]
        );
    }
}
