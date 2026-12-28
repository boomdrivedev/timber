//! Every clause of the statement on timber and on its seams is cited by a
//! scenario or named in the register
//! (every-profile-passes-the-one-conformance-suite). The program `coverage`
//! prints what waits.

use timber_conformance::{citations, coverage, register, statement};

#[test]
fn every_clause_is_cited_or_registered() {
    let coverage = coverage::check(
        statement::PARTS,
        &citations(),
        register::PENDING,
        register::PARTS,
    );
    assert!(coverage.passed(), "{coverage}");
}
