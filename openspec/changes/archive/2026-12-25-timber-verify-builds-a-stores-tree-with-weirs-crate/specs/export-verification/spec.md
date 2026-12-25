# Spec Delta

## ADDED Requirements

### Requirement: A store's tree and heads are checked by weir's one crate

`verify` SHALL take each event's leaf, the tree's root at each size, each
store's chain, the reading of each signed head and each consistency and
inclusion proof from weir's crate of a store's tree, at the revision that
timber's workspace names. timber SHALL hold no copy of them, and SHALL
give the crate the domain of each head's origin, `boomdrive.dev`.

#### Scenario: The crate's own dependencies

- **WHEN** the dependency check of the crate `timber-verify` reads the crates that it takes itself, for the machine and for `wasm32-unknown-unknown`
- **THEN** it finds `weir-tree` among them, and none of `tlog_tiles`, `signed_note` and `serde_json_canonicalizer`, and it fails, naming the crate, where either differs

#### Scenario: The example exports

- **WHEN** the native build and the WebAssembly module replay each example export
- **THEN** each answer is the example's text, which was written before timber took weir's crate
