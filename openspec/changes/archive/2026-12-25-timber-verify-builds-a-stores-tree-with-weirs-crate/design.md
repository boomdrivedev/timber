# Design

## Context

See proposal.md for why. `crates/timber-verify/src/export.rs` holds two
parts. The first, from `Document` to the private `included`, is the tree
and the checkpoint code. The second, from `TIMBER_STORE` on, reads timber's
own steps and answers the export.

weir's `crates/weir-tree` was made from the first part, and is on weir's
main and in each version from v0.3.0. Its code at v0.13.0 was compared with
timber's, comments left out. It differs in these places alone:

- `Document::origin(&self, domain)` and `proved(document, domain, keys)`
  take the domain that timber's write as `boomdrive.dev`.
- `leaf` hashes a public `leaf_data`, and the arguments' hash is the
  crate's own SHA-256 in place of `timber_seams::Digest`.
- `HeadKey::served` is new.

The types, their serde forms, each failure's words and the exact pins of
`tlog_tiles` and `signed_note` are the same. The crate builds for
`wasm32-unknown-unknown`.

timber takes weir's crates at `9485643a`, which has no `weir-tree`, and
`weir-git-tree` alone at `b3a12ed0`, weir's v0.13.0, which has it.

`timber-core`, `timber-command` and the tests name the first part's items
through `timber_verify::export`.

## Goals / Non-Goals

**Goals:**

- One tree of a store's log in timber's build, weir's.
- The tests prove that weir's crate answers as the copy did.

**Non-Goals:**

- No change of an answer, a word of a failure, or the module's interface.
- No new use of `HeadKey::served` or `leaf_data`.

## Decisions

### 1. `weir-tree` is taken at `b3a12ed0`, beside `weir-git-tree`

The workspace names `weir-tree` at
`b3a12ed09e39a29def2a326c390894f74bc5ea65`, so the lock file gains one
package and no third revision of weir. `weir-tree` takes no other crate of
weir's, so no type of the two revisions meets. The comment on
`weir-git-tree` in `Cargo.toml` says that it is alone at the newer
revision; it says so of the two crates. `nix/git-crates.nix` gains the
entry `weir-tree-0.0.0`, with the revision and the hash of
`weir-git-tree-0.0.0`, since the hash is of the revision's whole tree.

- Not taken: every crate of weir's at `b3a12ed0`. The newer ones refuse the
  older form of a policy's rules and call the cloud in a newer version.
- Not taken: v0.3.0, the first version with the crate. It adds a third
  revision of weir.

### 2. `export.rs` gives weir's items under the names it had

`export.rs` names each public item of the first part in one
`pub use weir_tree::{...}`: `chain_of`, `leaf`, `read_head`, `Answer`,
`Chained`, `ChainVerified`, `Consistency`, `Document`, `Event`, `HeadKey`,
`HeadRead`, `HeadVerified`, `Included`, `IncludedVerified`, `Proved` and
`TreeHash`. So `trust.rs`, `module.rs`, `timber-core` and `timber-command`
keep their imports.

It adds the constant `HEADS_DOMAIN`, `boomdrive.dev`, and keeps
`proved(document, keys)` as one call of
`weir_tree::proved(document, HEADS_DOMAIN, keys)`. The domain is thus
written once in timber's code. Everything else of the first part is
deleted.

- Not taken: each user imports `weir_tree` itself. It moves every import
  and gives no less code.
- Not taken: a trait of timber's that gives `Document` an `origin()` with
  no argument. The crate's own `origin` takes the name first, so the call
  does not compile.

### 3. The tests stay, and only calls of what is private or new change

The tests prove the change, so each keeps its name, its cases and the
values it expects. The example exports under `tests/exports` are not
written again: their `answer.json` files are the copy's answers. weir's
crate forces these edits and no other:

| where | today | after |
|---|---|---|
| `signer`, a helper in `export.rs` | `HeadKey(signing.verifying_key())` | `HeadKey::parse` of the key's 32 bytes in base64 |
| `leaf_of_the_claims_example`, `leaf_of_no_arguments` | the copy's private `rfc_8785` | the same function as a helper of the test module, on `serde_json_canonicalizer` |
| `document_with_only_a_whole_log`, and a helper in each of `module.rs`, `tests/verify/exports.rs` and `command_line.rs` | `document.origin()` | `document.origin(HEADS_DOMAIN)` |
| `head_signed_note_reference_verifies` | the copy's private `signed_by` | the note verified by `signed_note` under `HeadKey::verifier_key`: it verifies under the example's key, and is `UnverifiedNote` under another |

One test cannot stay: `chain_root_at_each_size_is_rfc_9162s` feeds raw
leaves to the private `Edge`. It goes with `Edge`. weir's crate holds the
test under the same name, with the same vectors, and
`chain_of_five_events_holds` still holds the roots to a tree that the tests
write apart, as RFC 9162 defines it.

- Not taken: every test of the first part deleted, since weir holds a copy
  of each. timber would then prove its take of the crate by the examples
  alone, and lose the cloud's verifier key under the cloud's own origin,
  which weir's tests leave out since it names a tool.
- Not taken: `Edge` and `signed_by` made public in weir for these tests.

### 4. The dependency check holds the copy out

`tlog_tiles`, `signed_note` and `serde_json_canonicalizer` become
dev-dependencies of `timber-verify`, which its tests alone use.
`base64` and `ed25519-dalek` stay, for the envelopes and for the module's
own signature checks.

`check-dependencies.sh`, which `verify:lint` runs at every gate, also reads
the crates that `timber-verify` takes itself
(`cargo tree -e normal --depth 1`), for the machine and for
`wasm32-unknown-unknown`. It fails where `weir-tree` is missing, and where
one of the three is there. The missing `weir-tree` also catches a read that
finds nothing. Its read of the banned packages stays as it is
(`timbers-verify-crate-takes-no-git-sqlite-runtime-network-or-cloud-sdk@13d7e1a7979e`).

- Not taken: a test that reads the source for a function's name. A copy
  under another name passes it.

## Risks / Trade-offs

- [`weir-tree` takes `sha2` 0.11, and timber-verify 0.10] → The lock file
  holds both already. The module may grow by a second SHA-256, which no
  limit of timber's refuses.
- [A later weir changes a failure's words or an answer] → timber pins the
  revision, and the kept tests and the example exports fail at the move of
  the pin.
- [A copy written on `sha2` alone passes the dependency check] → The check
  stops a copy on the same libraries. A review sees any other.
