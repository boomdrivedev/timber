//! The program that the tests start: the example `timber`, the whole command
//! line with a build's name of its own, so a commit builds no test again
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::path::{Path, PathBuf};

/// The name of the example's build, as examples/timber.rs gives it.
pub const TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
pub const BUILT_BY: &str = "rustc 0.0.0 for a-test";

/// The example `timber`, which cargo builds in the folder beside the tests'
/// own. A run narrowed to this program builds no example, so each task that
/// runs it builds the example first.
pub fn timber() -> PathBuf {
    let tests = std::env::current_exe().expect("the test program's path");
    let example = tests
        .parent()
        .and_then(Path::parent)
        .expect("the folder of the build")
        .join("examples/timber");
    assert!(
        example.is_file(),
        "{} is not built: cargo build -p timber-command --features tools --example timber",
        example.display()
    );
    example
}
