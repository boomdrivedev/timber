# Verify: a-release-counts-what-a-named-computer-signed

Verified on 2026-12-26 against
`change/a-release-counts-what-a-named-computer-signed` at `083e892f3`, cut
from `bolt/timber-next` at `042d095`. The checks pass, every task is done,
the change is valid under `--strict`, and the work meets each requirement of
its specs.

## The checks

`sluice exec bolt/timber-next`, run once: exit 0, 25 tasks passed and
recorded for `083e892`. Tests passed: `verify` 369 and 3, `core` 785 and 36,
`seams` 136, `fakes` 46, `conformance` 43 and 11, `command` 1537 and 64,
`cli` 1. `verify:module`, `site:build`, `site:test`, `nix:test`,
`root:changes` and each lint and format task passed too.

Not run here:

- `cli:dist-*` and `site:release`, which sluice left out since they run only
  in `forge`.
- `check-tools`, which no gate requires. Task 6.4's assertions in
  `end_to_end/laptop.rs` are in it, so they were read and not run by this
  stage.

sluice also said that `crates/timber-core/tests/core/publish.rs` would
conflict with #613, `fix/timber-next--two-publishes-at-once-lose-nothing`.
Whichever lands second takes the other's tests.

## OpenSpec

- `openspec instructions apply --change ... --json`: `all_done`, 22 of 22.
- `openspec validate ... --strict`: valid, exit 0.

## The specs

Each requirement, and what holds it. All of these ran in the checks above.

| capability | requirement | held by |
|---|---|---|
| host-key-signer | One signing name for what is asked | `signing_name_*`, `a_signature_in_another_namespace_is_refused_naming_it`, `sluices_example_is_kept_as_sluice_signed_it` |
| host-key-signer | sign signs in timber's name alone | `a_verdict_that_timber_signs_is_no_result` |
| host-key-signer | The listing that would name a key | `listing_of_*` |
| host-key-signer | verify by the listed public key | the profile's earlier tests, now asked as a claim |
| seam-contracts | Asked of a claim or of a result | `told_as_*` |
| seam-contracts | A signer may give the listing | the seam's default, none, which the workflow, KMS and passkey profiles keep; no test asks the workflow's |
| seam-fakes | The fake records what it was asked | `signed_as_*` |
| attestation-verification | A computer's carried verdict counts | `told_as_a_result_a_move_carried_as_a_verdict_does_not_count` counts the real result beside the move; another check by `result_by_counts_a_listed_key_in_the_merge_queues_name_alone` |
| attestation-verification | Verify counts as a new move would | `own_key_is_not_counted_by_verify` |
| move-checks | A computer's result counts | `a_listed_computers_result_is_released`, `refused_*` |
| move-checks | A key for results moves no channel | `moves_nothing_*` |
| move-checks | No change names its own key | `own_key_*`, `judging_*` |
| move-checks | A refusal names the signer and why | `uncounted_*` of `core` |
| move-checks | A refusal gives the line | `uncounted_*` of `verify`, and `refused_with_the_key_taken_out_and_released_once_its_lines_are_written` |
| version-checks | A computer's pass meets a check | `a_computers_pass_*` |
| version-checks | A refusal names each pass | `uncounted_pass_*` |
| publishing | A pass gives the files' digests | `a_computers_files_*` |
| publishing | A refused publish names the pass | `uncounted_files_*` |

The code follows the design's decisions 1 to 5: `result_by` is the one rule
that a move, a required check, a publish, a layout and `verify` ask, and it
is told as a result by where the caller holds the envelope. The guides say
what task 7.1 asks.
