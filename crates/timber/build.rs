//! The name of the program's build: the tree id of its files, its compiler
//! and its target. The paths are every file that a build of timber reads:
//! the crates with what they compile in, the manifests, the lock, and the
//! pins of Rust and of the archives' zig. The component `timber` in
//! `.config/timber.toml` names more: the shell, the plugins and the flake,
//! which a version ships or is checked with and cargo never reads, and
//! `schema`, of which the tree has none. An edit there, not committed, runs
//! no build again; the id names it from the next commit or edit of code.

fn main() {
    weir_git_tree::stamp(
        "TIMBER",
        &[
            "crates",
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain.toml",
            ".prototools",
        ],
    );
}
