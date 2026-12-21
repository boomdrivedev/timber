//! `docker-credential-timber`, the credential helper timber ships for the
//! cloud's own registry (docker-credential-timber-signs-in-to-the-clouds-registry):
//! a Docker configuration whose `credHelpers` names `timber` for a
//! registry's host runs it with a verb of Docker's credential helper
//! protocol. It reads the verb from its arguments and, for `get`, `store`
//! and `erase`, its standard input, and prints what
//! [`helper::run`] answers, in this process's GitHub Actions job where it
//! runs in one; every answer is made in the library.

use std::io::Read as _;

use timber::profiles::drive_store::drive::job::JobSync;
use timber::profiles::store::registry::helper;

fn main() {
    let verb = std::env::args().nth(1).unwrap_or_default();
    let mut input = String::new();
    if helper::reads_input(&verb) {
        if let Err(error) = std::io::stdin().read_to_string(&mut input) {
            eprintln!(
                "{}: its standard input could not be read: {error}",
                helper::NAME
            );
            std::process::exit(1);
        }
    }
    let ran = helper::run(&verb, &input, JobSync::process());
    if !ran.out.is_empty() {
        println!("{}", ran.out);
    }
    if !ran.err.is_empty() {
        eprintln!("{}", ran.err);
    }
    std::process::exit(ran.code);
}
