//! timber's profiles against their seams' suites, in one test program
//! that starts no process: the conformance suite's groups over the
//! profiles that run in process, over a stand-in for a service where
//! the profile reaches one, and each profile's own scenarios beside them
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). The
//! profiles' groups over the real tools they run are the binary tier's,
//! `tests/end_to_end`.

#[path = "../fixtures/mod.rs"]
mod fixtures;
#[path = "../keyless/mod.rs"]
mod keyless;
#[path = "../kms/mod.rs"]
mod kms;
#[path = "../npm/mod.rs"]
mod npm;
#[path = "../ports/mod.rs"]
mod ports;
#[path = "../upstream/mod.rs"]
mod upstream;

mod followed_channels;
mod kms_signer;
mod npm_projection;
mod person_key_signer;
mod projections;
mod proof_cases;
mod workflow_signer;
