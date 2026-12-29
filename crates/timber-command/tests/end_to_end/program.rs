//! The program that the tests start: the example `timber`, the whole command
//! line with a build's name of its own, so a commit builds no test again
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The name of the example's build, as examples/timber.rs gives it.
pub const TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
pub const BUILT_BY: &str = "rustc 0.0.0 for a-test";

const BUILDS: &str = "cargo build -p timber-command --features tools --example timber";

/// The example `timber`, which cargo builds in the folder beside the tests'
/// own. A run narrowed to this program builds no example, so each task that
/// runs it builds the example first, and an example older than a file that it
/// was built from is refused here: it would answer for other code.
pub fn timber() -> PathBuf {
    static EXAMPLE: OnceLock<PathBuf> = OnceLock::new();
    EXAMPLE.get_or_init(built).clone()
}

fn built() -> PathBuf {
    let tests = std::env::current_exe().expect("the test program's path");
    let example = tests
        .parent()
        .and_then(Path::parent)
        .expect("the folder of the build")
        .join("examples/timber");
    assert!(
        example.is_file(),
        "{} is not built: {BUILDS}",
        example.display()
    );
    if let Some(changed) = changed_since(&example) {
        panic!(
            "{} is older than {}: {BUILDS}",
            example.display(),
            changed.display()
        );
    }
    example
}

/// The first file that `example` was built from, as cargo lists them in the
/// file beside it, that is gone or was written after it.
fn changed_since(example: &Path) -> Option<PathBuf> {
    let written = |path: &Path| fs::metadata(path).and_then(|held| held.modified());
    let at = written(example).expect("the example's time");
    let listed = fs::read_to_string(example.with_extension("d")).expect("the example's sources");
    let (_, sources) = listed.split_once(": ").expect("a line of sources");
    // A space within a path is written after a backslash.
    let sources = sources.trim_end().replace("\\ ", "\0");
    sources
        .split(' ')
        .map(|source| PathBuf::from(source.replace('\0', " ")))
        .find(|source| written(source).map_or(true, |changed| changed > at))
}
