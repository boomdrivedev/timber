//! What the binary says of itself, in place of any version: the revision
//! it was built from and the build that made it
//! (`timbers-binary-names-its-revision-and-its-build`). The flake gives the
//! revision as TIMBER_REVISION, since a nix build has no `.git`; a cargo
//! build in a checkout reads git's HEAD, and runs again whenever HEAD or
//! the branch it names moves, so no two builds of one commit stamp two
//! revisions.

use std::path::Path;
use std::process::Command;

#[path = "build/revision.rs"]
mod revision;

fn main() {
    let checkout = Path::new(".");
    let revision = std::env::var("TIMBER_REVISION")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| revision::head(checkout))
        .unwrap_or_else(|| "unknown".to_string());
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compiler = Command::new(&rustc)
        .arg("-V")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "rustc".to_string());
    let target = std::env::var("TARGET").unwrap_or_default();
    println!("cargo:rustc-env=TIMBER_REVISION={revision}");
    println!("cargo:rustc-env=TIMBER_BUILD={compiler} for {target}");
    println!("cargo:rerun-if-env-changed=TIMBER_REVISION");
    for path in revision::watched(checkout) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
