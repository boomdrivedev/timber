# Verification

The head read is `cc83d8434a`, against `bolt/timber-keeps-each-accounts-ledger-of-keys`.

**The work meets the change, judged by reading the code, the tests and the
documents. No test was run in this stage.** The person's word of 2026-12-28 moves
each test run to the Mac Studio, on the bolt's newest head.

## The checks

`sluice exec bolt/timber-keeps-each-accounts-ledger-of-keys` was started once and
ended by hand (exit 143) when that word came. It has no verdict.

| Outcome | Tasks |
|---|---|
| passed before the end | `cli:lint`, `conformance:lint`, `nix:typecheck`, `root:format`, `root:commits`, `root:lint-biome`, `root:lint-cargo-deny` |
| passed from the cache | `command:lint`, `verify:lint` |
| cut off with no verdict | `core:lint`, `seams:lint`, `fakes:lint` |
| failed | none |

## Runs owed

- The whole gate on the bolt's newest head, with `core:lint`, `seams:lint` and
  `fakes:lint`, and each `test` task of `seams`, `fakes`, `verify`, `core`,
  `conformance` and `command`.
- Each filter that `tasks.md` names as a check, which those tasks hold.
- `site:build` and `plugin-claude-code:validate`.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 29 of 29 tasks.
- `openspec validate --strict`: valid.

## The requirements

Each row was read in the code and in the tests named; "test" means that a test of
the scenario is written, not that it was seen to pass.

| Spec | Where it is met | Tests |
|---|---|---|
| `version-proof` | `timber-seams` `proof.rs`, `timber-core` `proof.rs`; the guide says that no part of the policy comes from the file | `proof::tests` of both crates, `apply::proof_`, `proofs::proof_example_` |
| `proof-verification` | `timber-verify` `proof.rs` | `proof::tests::{moves_,last_,claims_,unshown_,told_}` |
| `command-line` | `commands/verify.rs`, `commands/verify/proof.rs`; no binding is made | `proof_asked_`, `proof_answer_`, `proof_cases_`, three wrong-input cases |
| `installation-apply` | `converge` in `timber-core` `apply.rs`: after `current`, before the person and `started` | `apply::proof_`, a move during a person's decision among them |
| `adapter-definitions` | `adapter/proof.rs`, `adapter/runs.rs`, `Adapter::apply` | `adapter::tests::proof_`, `runs::tests::proof_` |
| `alchemy-adapter` | the same variables, by the adapter's runs | the deploy's test names `TIMBER_PROOF` |
| `deploy-telling` | `tools/program.rs`, `tools/mod.rs` | `program_proof_`, `program_inactive_` |
| `seam-contracts` | `Store::bytes_of`, in the layout, the registry, the unmade layout and the fake | `bytes_of_` in each |
| `conformance-suite` | the store's group and the core's group for apply | the scenarios themselves |

## Noted, and no work for the apply stage

- `proof_asked_with_each_way_to_write_the_address_answers_the_same` compares the
  exit and the number of lines, not the text. The spec's scenario still holds by
  the code: each form is read by `Address::of_remote`.
- Picked alone onto the local `main` (task 7.5), the first commit, `fb90ae583b`,
  conflicts in `crates/timber-conformance/src/core/apply.rs`,
  `crates/timber-core/src/apply.rs` and `crates/timber-core/tests/core/apply.rs`.
  The second commit's pick was not repeated here.
- `each-signed-record-names-its-repository-and-component`, on which the second
  commit stands, is still an open change on this branch.
