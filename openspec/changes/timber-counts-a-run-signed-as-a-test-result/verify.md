# Verification

The repository's checks and OpenSpec's pass, and the work meets each
requirement and scenario of the delta. Verified at `69e99d79d` against
`bolt/what-timber-writes-and-signs-has-its-lasting-form`, at `5ed68543a`.

## The checks

`sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form`, run once
with no command: exit 0, "passed: 46 tasks (43 replayed)". `command:test` was
among the replays, on the key of this tree, with 1,285 unit tests passed, each
test that a task names among them. It left out the three `cli:dist-*` archives
and `site:release`, which run only in the forge.

## OpenSpec

- `openspec instructions apply --json`: 17 of 17 tasks done.
- `openspec validate --strict`: "Change
  'timber-counts-a-run-signed-as-a-test-result' is valid".

## The requirements

The tests are under `profiles::landing::sluice::`. Each was read against its
requirement, with the code that it runs.

| requirement | held by |
|---|---|
| A run signed as a Test Result is read | `one_run_reads_the_same_in_the_two_forms`, `a_test_result_in_a_pools_bundle_reads_and_is_kept_whole` |
| A record of another type is unreadable | `a_malformed_record_is_unreadable_naming_its_ref_and_path` |
| A Test Result names one combination and one executor | `a_test_result_names_one_combination_and_one_executor`, `a_replay_rests_on_a_pass_in_either_form` for another combination |
| A Test Result gives each member once | `a_member_that_stands_twice_in_a_test_result_is_refused` |
| Each member of a Test Result has its own shape | `a_member_of_another_shape_in_a_test_result_is_refused`, `what_a_test_result_holds_beside_is_passed_over_in_any_shape` |
| Each check of a Test Result is a subject on one system | `each_check_is_one_subject_on_one_system` |
| Each check of a Test Result passed, failed or was replayed | `each_check_passed_failed_or_was_replayed` |
| A Test Result's result agrees with its lists | `the_result_agrees_with_the_lists` |
| A Test Result's files are held to the same rules | `a_test_results_files_are_held_to_the_same_rules` |
| The form of a run changes no verdict and no publish | `a_replay_rests_on_a_pass_in_either_form`, both tests of `published.rs` |

The fixture is design 2's JSON, compared value by value. The site's page on
landings names both forms.

## The points that the verification at `67d83a572` found

1. **sluice's own form with a member twice** is refused again. `own.rs` reads
   the whole payload in one typed read, into structs with the names, fields and
   order of those at `84d49ec5f`. `a_member_that_stands_twice_is_refused` holds
   the four cases that had counted as a pass.
2. **A Test Result with the same faults** is refused. No part of it is read
   into a `Value`, each object is read from an object alone, and a null is no
   member left out.
3. **The refusals of sluice's own form** have their words and places again, and
   the odd records that read before read. `a_fault_is_told_with_its_place` and
   `what_read_before_a_test_result_was_read_still_reads` hold them. The reader
   of before was compared by reading its code and not run again.
4. **A file named twice or out of order** in a Test Result is named, with its
   check.

The design now says what follows where the executor's `system` differs from the
subjects': timber reads the subjects' alone, and the refusal is sluice's.

## Beside the work

The standing scenario "Subjects that say other than the results" gives one
sentence for each such refusal: that the subjects are not the run's results and
their files. It speaks of the files that a result names, which is sluice's own
form, where that sentence stands. For a Test Result, whose files are subjects
alone, the delta's own scenarios give other words, and the code says those. The
scenario does not say that it is of the one form.
