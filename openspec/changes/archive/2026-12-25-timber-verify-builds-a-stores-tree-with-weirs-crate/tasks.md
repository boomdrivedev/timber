# Tasks

Each check runs from the repository's root as
`sluice exec <branch> -- <command>`, `<branch>` the one that this change
lands on, one at a time. No task writes the files
under `crates/timber-verify/tests/exports` again: a difference there is a
failure of the change.

## 1. The crate

- [x] 1.1 In the workspace's `Cargo.toml`, add `weir-tree` at `b3a12ed09e39a29def2a326c390894f74bc5ea65` with the reason it is taken, and make the comment on `weir-git-tree` say that these two are at the newer revision (design decision 1). Add `weir-tree.workspace = true` to `crates/timber-verify/Cargo.toml`'s dependencies, and let cargo write the package into `Cargo.lock` with no other package moved. Check: `cargo tree --locked -p timber-verify -e normal --depth 1` lists `weir-tree`, and `git diff Cargo.lock` shows that package and its line under `timber-verify` alone.
- [x] 1.2 In `nix/git-crates.nix`, add `weir-tree-0.0.0` with the revision and the hash of `weir-git-tree-0.0.0`. Check: `moon run nix:typecheck` passes.

## 2. The copy goes

- [x] 2.1 In `crates/timber-verify/src/export.rs`, delete the first part, from `Document` to the private `included`, with the imports that only it used. Add the `pub use weir_tree::{...}`, `HEADS_DOMAIN`, and `proved` as one call (design decision 2). Bring the module's doc comment, and any comment in `src/lib.rs` that says the crate holds the tree, to what is there. Edit the tests as design decision 3's table gives them, with `chain_root_at_each_size_is_rfc_9162s` deleted, and make the one call in the tests of `src/module.rs` `document.origin(HEADS_DOMAIN)`. Change no other line of a test. Check: `moon run verify:test-files -- --lib export::` passes.
- [x] 2.2 Show that the trusted root's head keys and the module's native answers stand with no edit but 2.1's. Check: `moon run verify:test-files -- --lib trust::` and `moon run verify:test-files -- --lib module::` pass.
- [x] 2.3 In `crates/timber-verify/tests/verify/exports.rs`, make the one call `document.origin(HEADS_DOMAIN)`. Check: `moon run verify:test-files -- --test verify exports::` passes, and `git status --short crates/timber-verify/tests/exports` prints nothing.
- [x] 2.4 In `crates/timber-command/src/commands/command_line.rs`, make the one call in `write_store` `document.origin(HEADS_DOMAIN)`, imported through `timber_core::export`. Check: `moon run command:test-files -- --lib command_line::verify_export` passes.

## 3. The copy stays out

- [x] 3.1 In `crates/timber-verify/Cargo.toml`, move `tlog_tiles`, `signed_note` and `serde_json_canonicalizer` to the dev-dependencies, each with what the tests use it for, and bring the comments on them in the workspace's `Cargo.toml` to that use. Check: `cargo clippy -p timber-verify --all-targets --all-features -- -D warnings` and `cargo clippy -p timber-verify --target wasm32-unknown-unknown -- -D warnings` pass.
- [x] 3.2 In `crates/timber-verify/check-dependencies.sh`, read the crates that `timber-verify` takes itself, for each target, and fail, naming the crate, where `weir-tree` is missing or one of the three is there (design decision 4). Say so in the script's comment and its last line. Check: `sh crates/timber-verify/check-dependencies.sh` passes, and with `tlog_tiles.workspace = true` put back among the dependencies for one run it exits 1 naming `tlog_tiles`; take the line out again.
- [x] 3.3 Show that the WebAssembly module built on weir's crate answers each example export with its text. Check: `moon run verify:module` passes.
- [x] 3.4 With everything committed, run the whole gate once, and take the size of the WebAssembly module, `timber_verify_bg.wasm` as `build-wasm.sh` writes it, before this change and after it, for the delivery. Check: `sluice exec <branch>`, with no command after it, passes.
