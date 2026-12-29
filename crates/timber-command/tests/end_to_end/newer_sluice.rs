//! The tests that wait for a newer sluice than the shell pins, each marked
//! `#[ignore]` with what it needs: `tools.sh`, which `command:tools` runs,
//! leaves them out by name where the sluice it is given lacks that, and runs
//! them with the rest where it has it.

use std::path::Path;
use std::process::Command;

use crate::scratch::pinned;

/// Once the shell pins a sluice that names a run's signed results in its
/// landing, no test waits for one: this fails until the marks are gone, and
/// `tools.sh`, its probe and this module with them. A sluice that
/// `TIMBER_TOOLS_SLUICE` names in the pin's place changes nothing here.
#[test]
fn no_test_waits_for_a_sluice_that_the_shell_pins() {
    let pin = pinned("TIMBER_TOOLS_SLUICE_PIN", "the pinned sluice");
    let probe = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/end_to_end/scratch/sluice-names-results.sh");
    let out = Command::new("sh").arg(probe).arg(&pin).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    match out.status.code() {
        Some(1) => {}
        Some(0) => panic!(
            "{} holds b1af29aaf: remove each `#[ignore]` that waits for it, tools.sh, \
             sluice-names-results.sh and this module",
            pin.display()
        ),
        _ => panic!("the probe did not answer: {said}"),
    }
}
