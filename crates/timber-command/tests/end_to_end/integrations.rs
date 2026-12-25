//! The installations that the policy file declares by an integration's
//! release table, read with git at three revisions of a scratch repository:
//! one landed with the table of before, `[installations.cli.github]` and its
//! `assets`; the landed head, which moved to the release table and lists one
//! more file; and a branch's, which turns on a second integration that has
//! not landed (the-policy-is-read-from-a-landed-revision). The reader's
//! judgment of each table is its unit tests'.

use serde_json::{json, Value};
use timber_command::profiles::policy::file::PolicyFile;
use timber_seams::{InstallationName, Policy, Revision};

use crate::scratch::{Scratch, MAIN, POLICY_FILE};

const CLI: &str = "\
[[component]]
name = \"cli\"
outputs = [\"cli-linux.tar.gz\", \"cli-darwin.tar.gz\"]
paths = [\"cli/**\"]
prefix = \"v\"

";

const OLD: &str = "\
[installations.cli.github]
channel = \"stable\"
runs = { ci = \"github-actions\" }
target.github_release = { credential = \"CLI_RELEASES\", assets = [\"cli-linux.tar.gz\"] }
";

const NEW: &str = "\
[integrations.github.releases.cli]
channel = \"stable\"
files = [\"cli-linux.tar.gz\", \"cli-darwin.tar.gz\"]
";

const SECOND: &str = "
[integrations.mirror]
adapter = \"github\"

[integrations.mirror.releases.cli]
channel = \"beta\"
";

/// Each installation that `policy` declares at `revision`, with its target
/// and the files it lists.
fn declared(policy: &dyn Policy, revision: &str) -> Vec<(InstallationName, String, Value)> {
    let read = policy.installations(&Revision::new(revision)).unwrap();
    read.into_iter()
        .map(|installation| {
            let component = installation.channel.component.as_ref();
            assert_eq!(component.map(|c| c.as_str()), Some("cli"));
            let target = installation.target.expect("each names a target");
            let files = target.settings["files"].clone();
            (installation.name, target.profile.to_string(), files)
        })
        .collect()
}

#[test]
fn a_release_is_read_at_each_landed_revision_and_a_branchs_is_not_the_heads() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    let commit = |tables: &str| {
        repo.write(POLICY_FILE, &format!("{CLI}{tables}"));
        repo.commit("feat: a policy")
    };
    let before = commit(OLD);
    let head = commit(NEW);
    repo.push();
    repo.git(&["checkout", "-q", "-b", "mirror"]);
    let branch = commit(&format!("{NEW}{SECOND}"));
    let landed = repo.git(&["rev-parse", &format!("origin/{MAIN}")]);
    assert_eq!(landed, head);

    let policy = PolicyFile::new(&repo.path);
    let release = |name: &str, files: Value| {
        (
            InstallationName::new(name),
            "github_release".to_string(),
            files,
        )
    };
    let linux = json!(["cli-linux.tar.gz"]);
    let both = json!(["cli-linux.tar.gz", "cli-darwin.tar.gz"]);
    let first = [release("github", linux)];
    assert_eq!(declared(&policy, &before), first);
    assert_eq!(declared(policy.older().as_ref(), &before), first);
    assert_eq!(
        declared(&policy, &landed),
        [release("github", both.clone())]
    );
    assert_eq!(
        declared(&policy, &branch),
        [release("github", both), release("mirror", Value::Null)]
    );
}
