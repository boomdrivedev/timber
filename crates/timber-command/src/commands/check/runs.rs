//! When a merge into a branch runs a check, by sluice's own policy at one
//! revision and moon's files in one tree. A gate that names the check's task
//! runs it before the merge, and so does one with a tag that the task has. A
//! policy or a task that cannot be read is unreadable, and never a branch that
//! runs no such check (absent-refused-and-unreadable-are-three-answers).
//!
//! The reader of sluice's that this timber holds knows no list of checks that
//! run after a merge, and refuses a policy that has one, so [`Runs::After`] is
//! not answered yet (the-policy-names-the-checks-that-run-after-each-merge).

use timber_seams::{Branch, Check, Runs, SeamError, SeamResult};

use super::gates::{self, SLUICE_FILE};
use super::tasks::{self, Tree};

/// When a merge into `branch` runs `check`: `policy`, sluice's as the revision
/// that judged the merge holds it, none where it holds none, and `tree`, the
/// one that holds the task.
pub fn runs(
    policy: Option<&str>,
    branch: &Branch,
    tree: &dyn Tree,
    check: &Check,
) -> SeamResult<Runs> {
    let Some(policy) = policy else {
        return Ok(Runs::Never);
    };
    let of = gates::of_branch(policy, branch.as_str())?;
    let Some(gate) = of.gate else {
        return Ok(Runs::Never);
    };
    let named = |entry: &String| entry == check.as_str();
    if gate.require.iter().any(named) || of.command.as_deref() == Some(check.as_str()) {
        return Ok(Runs::Before);
    }
    let mut required = gate
        .require
        .iter()
        .filter_map(|entry| entry.strip_prefix('#'))
        .peekable();
    if required.peek().is_none() {
        return Ok(Runs::Never);
    }
    let tags = tasks::tags(tree, of.runner.as_deref(), check.as_str()).map_err(|why| {
        SeamError::unreadable(
            &gates::source(),
            format!(
                "whether a tag that {} of {SLUICE_FILE} requires is one of {check}",
                gate.table()
            ),
            Some(why),
        )
    })?;
    Ok(if required.any(|tag| tags.contains(tag)) {
        Runs::Before
    } else {
        Runs::Never
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The project `web`, whose `dist` is tagged `archive` and whose `pages`
    /// has no tag.
    struct Moon;

    impl Tree for Moon {
        fn file(&self, path: &str) -> SeamResult<Option<Vec<u8>>> {
            let text = match path {
                ".moon/workspace.yml" => "projects:\n  web: 'site'\n",
                "site/moon.yml" => {
                    "tasks:\n  dist: {command: tar, tags: [archive]}\n  pages: {command: x}\n"
                }
                _ => return Ok(None),
            };
            Ok(Some(text.as_bytes().to_vec()))
        }

        fn under(&self, _: &str) -> SeamResult<Vec<String>> {
            Ok(Vec::new())
        }
    }

    fn asked(policy: Option<&str>, branch: &str, check: &str) -> SeamResult<Runs> {
        runs(policy, &Branch::new(branch), &Moon, &Check::new(check))
    }

    /// A policy whose gate of main requires `require`.
    fn requiring(require: &str) -> String {
        format!("[tests]\nrunner = \"moon\"\n\n[branches.main]\nrequire = [{require}]\n")
    }

    // Requirement: The landing says when a merge runs a check

    #[test]
    fn a_check_that_the_gate_names_or_tags_runs_before_the_merge() {
        for require in [
            r#""web:dist""#,
            r##""#archive""##,
            r##""#lint", "#archive""##,
        ] {
            let runs = asked(Some(&requiring(require)), "main", "web:dist");
            assert_eq!(runs, Ok(Runs::Before), "{require}");
        }
    }

    #[test]
    fn a_check_that_no_gate_of_the_branch_names_never_runs() {
        let tagged = requiring(r##""#archive""##);
        assert_eq!(asked(Some(&tagged), "main", "web:pages"), Ok(Runs::Never));
        assert_eq!(asked(Some(&tagged), "bolt/x", "web:dist"), Ok(Runs::Never));
        let other = requiring(r#""web:lint""#);
        assert_eq!(asked(Some(&other), "main", "web:dist"), Ok(Runs::Never));
        assert_eq!(asked(None, "main", "web:dist"), Ok(Runs::Never));
    }

    #[test]
    fn a_policy_or_a_task_that_cannot_be_read_is_never_a_check_that_does_not_run() {
        let unwritten = asked(Some(&requiring(r##""#archive""##)), "main", "web:gone");
        let unknown = format!("{}after_merge = [\"web:dist\"]\n", requiring(""));
        let unknown = asked(Some(&unknown), "main", "web:dist");
        for answer in [unwritten, unknown] {
            assert!(
                matches!(answer, Err(SeamError::Unreadable(_))),
                "{answer:?}"
            );
        }
    }
}
