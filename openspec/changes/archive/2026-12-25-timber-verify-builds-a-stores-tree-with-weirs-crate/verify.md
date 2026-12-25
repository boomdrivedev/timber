# Verify: timber-verify-builds-a-stores-tree-with-weirs-crate

Verified on 2026-12-25 against
`change/timber-verify-builds-a-stores-tree-with-weirs-crate` at
`32a83b3c1`, cut from
`bolt/timber-takes-the-tree-of-a-store-from-weir` at `84d49ec5f`. The
checks pass, every task is done, the change is valid under `--strict`,
and the work meets each scenario of its spec.

## The checks

`sluice exec bolt/timber-takes-the-tree-of-a-store-from-weir`, with no
command after it, ran once and exits 0: "passed: 27 tasks (23 replayed)".
The replayed tasks are passes that the cache holds for the same inputs.

- `verify:lint`, `verify:test` and `verify:module` pass: 298 unit tests
  and 3 seam tests of the crate, and 25 tests of the WebAssembly module.
- `core:test`, `command:test`, `cli:test`, `seams:test`, `fakes:test` and
  `conformance:test` pass, and so do each crate's lint, `nix:typecheck`,
  `root:lint-cargo-deny`, `root:changes` and `root:commits`.
- `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
  `cli:dist-aarch64-darwin` and `site:release` run only on the pool, so
  this run left them out. The bolt's merge builds them.

## OpenSpec

- `openspec instructions apply --change timber-verify-builds-a-stores-tree-with-weirs-crate --json`:
  `state: all_done`, 10 of 10 tasks done.
- `openspec validate timber-verify-builds-a-stores-tree-with-weirs-crate --strict`:
  "Change 'timber-verify-builds-a-stores-tree-with-weirs-crate' is valid".

## The requirement: a store's tree and heads are checked by weir's one crate

- `export.rs` gives the 16 items of `weir_tree` that the design names, and
  its `proved` is one call of weir's with `HEADS_DOMAIN`, `boomdrive.dev`,
  which timber's code writes once. No code of the tree, the chain, the
  heads or the proofs is left beside it.
- The workspace names `weir-tree` at `b3a12ed0`, `weir-git-tree`'s
  revision. `Cargo.lock` gains that package and its line under
  `timber-verify` alone.
- The deleted copy, compared with weir's `lib.rs` at that revision with
  comments left out, differs only where the design says: the domain given
  to `origin` and `proved`, `leaf_data`, the crate's own SHA-256, and
  `HeadKey::served`.

### Scenario: The crate's own dependencies

Met. `check-dependencies.sh`, in `verify:lint`, passes for the machine and
for `wasm32-unknown-unknown`. Run with a stand-in `cargo` whose tree lacks
`weir-tree`, or holds one of `tlog_tiles`, `signed_note` and
`serde_json_canonicalizer`, it exits 1 in each of the four cases and names
the crate for both targets.

### Scenario: The example exports

Met. No file under `crates/timber-verify/tests/exports` differs from the
bolt's. `exports::each_example_answers_as_written` passes natively, and
the module "answers the example export ... as written" in `verify:module`.

## The tests

The names of the tests in `export.rs`, `module.rs`, `trust.rs` and
`tests/verify/exports.rs` are the bolt's, but for
`chain_root_at_each_size_is_rfc_9162s`, which weir's crate holds under the
same name with the same vectors. The edits to the others are those of the
design's table, and no expected value changed.
