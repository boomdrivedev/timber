//! Names the workspace's root to insta as INSTA_WORKSPACE_ROOT, which insta
//! otherwise asks `cargo metadata` for, so a test that compares a snapshot
//! starts no program
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). It reads
//! nothing of git, so a commit builds this library no second time
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::path::{Path, PathBuf};

fn main() {
    let folder = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    if let Some(workspace) = folder.parent().and_then(Path::parent) {
        println!(
            "cargo:rustc-env=INSTA_WORKSPACE_ROOT={}",
            workspace.display()
        );
    }
    println!("cargo:rerun-if-changed=build.rs");
}
