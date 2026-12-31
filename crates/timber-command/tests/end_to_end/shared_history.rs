//! The shared history reached with the git command: it answers the
//! suite's walk over a shared history and two clones as the fake does,
//! with the shell's git, so the core's tests can trust the fake
//! (a-fake-is-proved-by-its-seams-suite-alone).

use timber_conformance::shared::answers_as_git;
use timber_core::GitCommand;

#[test]
fn the_git_command_reaches_a_shared_history_as_the_suite_says() {
    answers_as_git(&GitCommand::default());
}
