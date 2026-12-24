# Verify: timber-verify-checks-a-channels-moves-from-its-records

Verified on `change/timber-verify-checks-a-channels-moves-from-its-records`
at `fd0b434d2`, against `bolt/timber-checks-a-followed-version-from-signed-records`
at `3cf64e7`.

## Outcome

The checks pass, every task is done, and the work meets every requirement
and scenario of the change's specs. The change can be archived.

## The checks

`sluice exec bolt/timber-checks-a-followed-version-from-signed-records`,
run once with no command: **passed, 35 tasks, 19 of them replayed from
their cache, exit 0.** Among them:

| task | tests passed |
|---|---|
| `core:test` | 8 and 426 |
| `conformance:test` | 11 and 41 |
| `seams:test` | 71 (replayed) |
| `verify:test` | 236 and 3 (replayed) |
| `verify:module` | 25 (replayed) |
| `cli:test` | 818 and 63 |

sluice left out the three `cli:dist-*` and `site:release`, which run only
in the forge. The binary tier, `check-tools`, is run by hand and was not
run.

## OpenSpec

- `openspec instructions apply --change timber-verify-checks-a-channels-moves-from-its-records --json`:
  24 of 24 tasks done, none remaining.
- `openspec validate timber-verify-checks-a-channels-moves-from-its-records --strict`:
  `Change 'timber-verify-checks-a-channels-moves-from-its-records' is valid`.

## Requirements and scenarios

Read in the code and in the tests that assert them.

| delta | requirements | where it is met |
|---|---|---|
| `followed-moves` | all 14 | `followed/{policy,order,judged}.rs` and their tests; the last in `timber-core/tests/core/followed.rs`, where an apply and a follower answer one move alike with every claim and with each of eight checks failing |
| `move-checks` | The check of a move is one | an apply and a follower both call `check::head` |
| `move-checks` | A move names its version's revision | `check::names_revision`, asked by `check::head`, by the record of a signed move (`promotion.rs`) and by a layout (`render::judge`); a test for each scenario, the layout's with a `ci` and a person's promotion |
| `policy-file` | `policy_landing` is no kind a signer claims or a require names | two wrong cases and their snapshots |
| `seam-contracts` | A policy's landing is a kind of claim | three tests in `claim.rs` |
| `verify-module` | all 3 | the tests of `module.rs`, and the ten example channels replayed natively and in bun |

Read but not run: the scenario "An answer that differs" of
`verify-module`. Both replays name the case and the first line that
differs; no example was changed to see them fail. No example holds a
private key.

A layout compares the revision only where the version's index names one,
as the requirement says. An upstream's public artifact has no index of
timber's, so it is asked none.
