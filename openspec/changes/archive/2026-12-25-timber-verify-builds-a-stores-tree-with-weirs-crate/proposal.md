# Proposal

## Why

timber-verify holds a copy of the hash tree of a store's log and of the
reading of its signed heads, in `crates/timber-verify/src/export.rs`.
weir now owns that code as its crate `weir-tree`, made from timber-verify's
own. A capability is built once, in the context responsible for it
(`a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`),
and two tools that answer one question alike take one owner's code
(`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). weir's main holds
the crate, and weir's versions from v0.3.0 carry it, so timber can take it.

## What Changes

- timber-verify takes `weir-tree` at weir's v0.13.0, the revision that
  timber takes `weir-git-tree` at.
- `export.rs` loses its copy: the form of a store's document, the leaf
  (`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments@de1d4c36d8d4`),
  the tree, the chain, the head key, the reading of a head, and the
  consistency and inclusion proofs. It gives weir's items under the names
  it had.
- timber gives weir's crate the domain of each head's origin,
  `boomdrive.dev`, since weir's crate names no tool.
- timber-verify's tests stay, each with its cases and the values it
  expects, and pass on weir's crate. One test goes with the private code
  that it calls: weir's crate holds it, under the same name.
- The crate's dependency check fails where timber-verify takes the tree's
  or the signed note's library itself.
- `timber verify --export` and the WebAssembly module answer as before,
  byte for byte.

## Out of scope

- timber's other crates of weir stay at their revision. Their move is a
  change of its own, since the newer ones refuse the older form of a
  policy's rules and call the cloud in a newer version.
- Boom's judge keeps its own leaf until Boom's own change takes
  `weir-tree`.
- timber's reading of its own store's steps, and the trusted root, stay in
  timber-verify.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `export-verification`: the leaf, the tree, the chain, the heads and the
  proofs of a store come from weir's one crate, and timber holds no copy.

## Impact

- `crates/timber-verify`: `Cargo.toml`, `src/export.rs`,
  `check-dependencies.sh`, and one call in the tests of `src/module.rs` and
  of `tests/verify/exports.rs`.
- `crates/timber-command/src/commands/command_line.rs`: one call in a
  test's helper.
- `Cargo.toml`, `Cargo.lock` and `nix/git-crates.nix`: the crate
  `weir-tree`.
- No command, output, file format or page of the site changes.
