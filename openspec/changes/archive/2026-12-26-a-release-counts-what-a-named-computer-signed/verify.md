# Verify: a-release-counts-what-a-named-computer-signed

Verified on 2026-12-26 at `e6b5930d8`, tree `8ab3094f5`, cut from
`bolt/timber-next` at `3ff550b54`. The checks pass, each requirement was read
against the code, and nothing was found that falls short.

## The checks

`sluice exec bolt/timber-next`, run once: exit 0. 25 tasks passed, 11 of them
replayed, and 14 results were recorded for that tree. Tests passed: `verify`
382 and 3, `seams` 136, `fakes` 46, `core` 36 and 786, `conformance` 43 and 11,
`command` 1557 and 64, `cli` 1.

## OpenSpec

- `openspec instructions apply --change ... --json`: `all_done`, 40 of 40.
- `openspec validate ... --strict`: valid.

## Read and not run

- The `end_to_end` tests of tasks 6.4 and 6.9 are in `check-tools`, which no
  gate requires, so this run holds none of them.
- That status and verify pass over a move which names a policy older than its
  version's landing was read in `status.rs` and `verify.rs`, which call the
  `policy_of_move` that an apply calls. The test of it goes through an apply.

## The rules and what proves them

| capability | rule | proved by |
|---|---|---|
| host-key-signer | a signature is told in one signing name | `signing_name_*`, `a_verdict_that_timber_signs_is_no_result`, `sluices_example_is_kept_as_sluice_signed_it` |
| host-key-signer | the listing and the fingerprint of a key | `listing_of_*`, `fingerprint_of_*` |
| seam-contracts | a result is asked as a result, and a claim as a claim | `told_as_*` |
| seam-contracts | a pool's workflow is given as a policy lists it | `a_pool_records_workflow_is_given_as_a_policy_lists_it` |
| seam-fakes | the fake records what it was asked | `signed_as_*` |
| sluice-landing | a replay is answered as the pass of its own check that ran | the replay tests of `records.rs` |
| publishing | a listed key's pass gives the files | `a_computers_files_*` |
| publishing | a pass that counts, of the output's own task, chooses the build and its files | `a_publish_takes_the_archive_of_the_pass_that_counts`, `a_publish_takes_the_files_of_the_archives_own_task_alone`, `a_sync_takes_no_files_of_a_build_that_two_checks_name` |
| publishing | a provenance carries an earlier pass by a listed signer's replay, and none where the judging policy lists no signer of results | `an_earlier_pass_moves_a_channel_only_through_a_listed_signers_replay`, `a_landing_that_lists_the_first_signers_carries_no_earlier_pass` |
| publishing | a listed signer's unreadable record stops a publish and a sync | `a_record_that_cannot_be_read_stops_a_publish_only_under_a_listed_signers_name` |
| publishing | a refusal names the pass that did not count | `uncounted_files_*` |
| version-checks | a listed key's pass meets a check | `a_computers_pass_*` |
| version-checks | an earlier pass meets a check through a listed signer's replay | `an_earlier_pass_meets_a_check_only_through_a_listed_signers_replay` |
| version-checks | an unreadable record of a named signer leaves its check unreadable | `a_record_that_cannot_be_read_leaves_a_check_that_names_its_signer_unreadable` |
| version-checks | a refusal names each pass that did not count | `uncounted_pass_*` |
| move-checks | a listed computer's result is released | `a_listed_computers_result_is_released`, `refused_*` |
| move-checks | a key listed for results moves no channel | `moves_nothing_*` |
| move-checks | the judging policy counts each result that `[acceptance]` requires | `own_key_*`, `an_apply_holds_a_result_that_its_move_names_to_the_judging_policy` |
| move-checks | the signed statement alone says what a result is | `result_by_counts_what_the_signed_statement_says_alone` |
| move-checks | a signer that `[acceptance]` names vouches for a result | `a_provenance_vouches_only_by_a_signer_that_the_judging_acceptance_names`, `a_landing_that_renames_its_publisher_has_a_version_that_counts`, `a_result_counts_only_in_a_provenance_that_a_listed_signer_made` |
| move-checks | a move names the policy of its version's landing or a later one | `a_move_names_no_policy_older_than_its_versions_landing` |
| move-checks | a claim counts for the artifact that its statement names | `tell_counts_a_claim_only_on_the_subject_that_its_statement_names`, `a_test_counts_only_for_the_artifact_that_its_statement_names` |
| move-checks | an earlier pass moves a channel by a listed signer's replay, and never by one that the landing itself lists first | `an_earlier_pass_moves_a_channel_only_through_a_listed_signers_replay`, `a_landing_that_lists_the_first_signers_carries_no_earlier_pass` |
| move-checks | a key under two names counts by either | `result_by_counts_a_key_under_two_names_by_the_one_that_claims_the_check` |
| move-checks | a refusal names the signer, why, and the line | `uncounted_*`, `refused_*`, `a_refusal_gives_the_line_that_would_name_a_pools_workflow` |
| attestation-verification | verify asks the judging policy too | `own_key_is_not_counted_by_verify` |
| consumer-layouts | a layout asks a passing result in a provenance that counts | `a_layout_holds_a_version_only_on_a_result_that_says_its_check_passed` |
