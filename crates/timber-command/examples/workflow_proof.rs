//! Writes the case of the site's proofs that a run of a workflow signed, and
//! the trusted root that it is told under, then prints what `timber verify
//! --proof` answers for it. The instance that signs is the tests' stand-in,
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
    let signs = |revision: &Revision, statement: Vec<u8>| {
        stand_in.runs("timber.yml");
        stand_in.run_on("refs/heads/main", revision.as_str());
        Workflow::new(ci.clone(), stand_in.instance())
            .asking(stand_in.job())
            .sign_statement(statement, &ci)
            .unwrap()
    };
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(made::KEPT);
    let [proof, root] = made::BY_WORKFLOW.map(|file| folder.join(file));
    std::fs::write(&proof, made::by_workflow(&signs)).unwrap();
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
    ]);
    let Command::Verify(args) = &cli.command else {
        unreachable!("a verify was parsed");
    };
    let root = stand_in.instance().root().clone();
    let code = proof::run(args, &folder, &root, &mut std::io::stdout());
    println!("exit {code}");
}
