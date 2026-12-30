//! Writes the cases of the site's proofs that a run of a workflow signed, and
//! the trusted root that they are told under, then prints what `timber verify
//! --proof` answers for the first. The instance that signs is the tests' stand-in,
//! in this process: no key of it is kept, and nothing trusts its root
//! (no-credential-in-the-repository).

use std::path::Path;

use clap::Parser as _;
use timber_command::commands::verify::proof;
use timber_command::profiles::signer::workflow::Workflow;
use timber_command::{Cli, Command};
use timber_seams::{Revision, SignerId};

#[path = "../tests/keyless/mod.rs"]
mod keyless;
#[allow(dead_code)]
#[path = "../../timber-verify/tests/verify/proofs/made.rs"]
mod made;

fn main() {
    let stand_in = keyless::StandIn::start();
    let ci = SignerId::new(made::CI);
    // `statement` signed by a run on `branch` at its version's commit, or at
    // `commit`.
    let run = |branch: &str, commit: Option<&str>, revision: &Revision, statement: Vec<u8>| {
        stand_in.runs("timber.yml");
        let at = commit.unwrap_or(revision.as_str());
        stand_in.run_on(&format!("refs/heads/{branch}"), at);
        Workflow::new(ci.clone(), stand_in.instance())
            .asking(stand_in.job())
            .sign_statement(statement, &ci)
            .unwrap()
    };
    // Each record signed by a run on `main`, the move by one on `moved_on`.
    let made = |commit: Option<&str>, moved_on: &str| {
        made::by_workflow(
            &|revision, statement| run("main", commit, revision, statement),
            &|revision, statement| run(moved_on, commit, revision, statement),
        )
    };
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(made::KEPT);
    let [proof, at_another_commit, of_another_issuer, moved_elsewhere, root] =
        made::BY_WORKFLOW.map(|file| folder.join(file));
    std::fs::write(&proof, made(None, "main")).unwrap();
    std::fs::write(at_another_commit, made(Some(made::ANOTHER_COMMIT), "main")).unwrap();
    std::fs::write(moved_elsewhere, made(None, "topic")).unwrap();
    stand_in.issuing_for("https://token.actions.example.com");
    std::fs::write(of_another_issuer, made(None, "main")).unwrap();
    std::fs::write(root, stand_in.root_bytes()).unwrap();

    let cli = Cli::parse_from([
        "timber",
        "verify",
        "--proof",
        proof.to_str().unwrap(),
        "--policy-file",
        folder.join("cases/policy.toml").to_str().unwrap(),
        "--policy",
        "channel:beta",
        "--repository",
        "https://github.com/acme/shop",
        "--component",
        "shop",
        "--first",
    ]);
    let Command::Verify(args) = &cli.command else {
        unreachable!("a verify was parsed");
    };
    let root = stand_in.instance().root().clone();
    let code = proof::run(args, &folder, &root, &mut std::io::stdout());
    println!("exit {code}");
}
