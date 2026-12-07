//! The coverage check over this tree: every one of the statement's
//! clauses on timber and on its seams cited by a scenario or named in the
//! register. It prints every registered clause and every registered part
//! as pending, the clauses cited, the counts, and every finding, and
//! exits 1 on any finding
//! (every-profile-passes-the-one-conformance-suite).

use std::process::ExitCode;

use timber_conformance::{citations, coverage, register, statement};

fn main() -> ExitCode {
    let coverage = coverage::check(
        statement::PARTS,
        &citations(),
        register::PENDING,
        register::PARTS,
    );
    println!("{coverage}");
    println!("read at {}", statement::READ_AT);
    if coverage.passed() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
