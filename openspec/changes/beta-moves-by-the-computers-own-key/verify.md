# Verify: beta-moves-by-the-computers-own-key

Verified on 2026-12-27 at `d2017a182`, cut from
`bolt/timber-releases-from-your-own-computer` at `af1c2d397`. Each requirement
was read against the code, its tests and the site's pages, and nothing was
found that falls short. The verdict is by reading: the gate did not finish
here.

## The checks

`sluice exec bolt/timber-releases-from-your-own-computer` was started once at
`d2017a182`, and this stage ended its own run before it finished, by the
person's word of the same day that tests of this bolt run on the Mac Studio
and not on this computer: exit 130, "stopped: the run was ended; nothing
recorded".

Before it ended, these had passed, and nothing that it had printed failed:

- `verify:test`, 393 and 3 tests, and `fakes:test`, 46 tests.
- `seams:lint`, and `core:lint` from Moon's cache for these same inputs.
- `root:specs`, `root:changes`, `root:commits`, `root:format`,
  `root:lint-biome`, `root:marketplace`, `nix:typecheck`, `nix:test`, and the
  plugin's `validate` and `skills`.

Owed on the Mac Studio, on the bolt's newest head:

- The whole gate for what the change touches. Not finished here: `seams:test`,
  `verify:lint`, `verify:module`, `core:test`, and each check of `conformance`,
  of `command` and of the site.
- The four tests that task 7.2 mends:
  `a_layout_that_reads_the_landing_holds_a_file_to_its_named_result`, the
  publish cases over `two_sites`, `a_key_that_signs_a_persons_move_is_refused`
  and `one_computer_builds_moves_and_applies_a_version`.
- The case that task 7.3 adds,
  `a_named_result_beside_a_stray_ref_refuses_the_version`.
- `check-tools`, which no gate requires. It alone holds the end-to-end tests:
  `own_computer.rs`, `landing_sluice.rs`, `cargo_served.rs` and
  `npm_served.rs`.

`cargo fmt --all -- --check` is clean at `d2017a182`.

## OpenSpec

- `openspec instructions apply --change ... --json`: 25 of 25 tasks done.
- `openspec validate ... --strict`: valid.

Each test that a task adds stands in the tree. `.config/timber.toml` does not
differ from `origin/main`, and the two searches of tasks 6.1 and 6.2 find no
sentence that they forbid.

Read of task 7.3: in `publish.rs`, a record found under no revision stops no
build, and before this host builds anything, each output whose check the
landing commit names a result for goes through `by_task`, which refuses the
version where no such result is recorded. The refusal names the stray record
through `why_none_counts`.

## Read, with no test of its own

- A member's move of a channel bound to no other, to a version that a trusted
  computer built. `Judging::built_for` asks the same `build_record` for it as
  for the policy's move, and that has tests.
- A key service's key that builds and moves. `lists_a_key` is tested for its
  form of listing, and the path after that is the host key's.

## The rules and the tests that hold them

These tests were read. Of them, the run above passed only those of `verify` and
`fakes`; the rest are owed.

| capability | rule | held by |
|---|---|---|
| move-checks | a listed key's move counts with no run, a workflow's only from the governed branch | `a_move_counts_only_made_where_its_kind_is_made`, `a_computers_key_moves_beta_and_an_apply_runs_it`, `a_policys_move_by_a_key_or_on_another_branch` |
| move-checks | a key not named for promotion, or taken out of the policy, moves nothing | `a_key_named_for_provenance_alone_moves_nothing`, `a_key_taken_out_of_the_policy_moves_nothing` |
| move-checks | a promoter's provenance of the landed revision is the build record | `a_trusted_keys_provenance_is_a_build_record`, `a_keys_provenance_of_another_revision_is_none`, `a_key_and_a_workflow_among_the_promoters_each_count`, `a_computer_builds_and_a_workflow_moves`, `a_computers_version_that_never_landed_moves_nothing` |
| move-checks | a file is the one that its landing's signed result names, for each promoter | `named_result_*` |
| move-checks | a key counts only where the landing is read | `a_keys_provenance_is_none_where_the_landing_is_not_read` |
| move-checks | a policy with no key reads as before | `a_policy_of_workflows_alone_is_refused_in_the_words_of_before`, `a_build_records_words_name_a_run_only_for_a_workflow` |
| move-checks | the record names the key's signer, and a key signs no person's move | `a_computers_move_is_told_as_the_policys_by_its_signer`, `a_key_that_signs_a_persons_move_is_refused` |
| move-checks | a stated executor counts for nothing by itself | `a_stated_executor_changes_no_answer` |
| followed-moves | a follower refuses a computer's move and build | `a_computers_move_is_refused_by_a_follower_that_reads_no_landing`, `a_version_that_a_computer_built_is_refused_by_a_follower`, `a_computer_that_the_policy_record_does_not_name_is_refused` |
| consumer-layouts | a listed key's move admits a version of the layout's own repository, and none elsewhere | `a_listed_keys_ci_promotion_admits_its_version`, `a_keys_ci_promotion_is_refused_where_the_landing_is_not_read`, `a_keys_build_that_a_workflow_moved_wants_the_landing`, `a_key_that_the_layout_does_not_name_admits_nothing`, `one_move_answered_alike_by_an_apply_and_a_layout` |
| consumer-layouts | an unreadable landing is no refusal, and a workflow's move asks none | `a_landing_that_cannot_be_read_is_no_refusal`, `a_workflows_ci_promotion_asks_no_landing` |
| policy-moves, channel-movement | a promoter's key signs the policy's move, which states an open executor | `one_computer_builds_moves_and_applies_a_version`, `each_policys_move_states_an_open_executor` |
| attestation-verification | verify counts a computer's move as an apply does | `verify_counts_a_claim_by_a_computers_move`, `verify_passes_over_a_move_by_a_key_that_is_no_promoter` |
| publishing | a publish takes the named result or refuses the version | `a_publish_takes_the_named_result`, `a_named_result_*`, `a_landing_that_names_none_publishes_as_before` |
| publishing | beside a stray ref, a named result that is not recorded still refuses the version, naming both | `a_named_result_beside_a_stray_ref_refuses_the_version` |
| publishing | each provenance states its executor | `each_provenance_states_the_signer_and_an_open_executor` |
| seam-contracts | a signer says whether a listing names a key | `each_profile_says_whether_a_listing_names_a_key` |
| seam-contracts | landed names the results, and reads back without them | `a_landed_answer_reads_back_with_its_results`, `an_answer_without_results_reads_back_as_none` |
| seam-contracts | one form states an executor, and a body with none keeps its bytes | `a_provenance_reads_its_executor_in_both_layouts`, `slsas_layout_states_the_executor_by_timbers_name_alone`, `a_ci_promotion_reads_back_with_its_executor`, `a_persons_move_states_no_executor`, `*_that_states_no_executor_keeps_its_bytes` |
| seam-fakes | the fakes script a key and a named result | `a_scripted_key_is_told_as_one`, `an_identity_not_scripted_is_no_key`, `a_landing_scripted_with_a_result_names_it` |
| sluice-landing | the trailer is read, or unreadable, and never taken for none | `two_results_are_read_with_their_checks_systems_and_digests`, `none_and_later_entry_and_no_trailer_name_no_result`, `a_result_of_another_form_is_unreadable` |
| sluice-landing | a result is known by the digest of its bytes | `a_results_digest_is_of_the_bytes_that_sluice_wrote`, `another_signature_gives_another_digest` |
