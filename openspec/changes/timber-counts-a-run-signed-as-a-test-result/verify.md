# Verification

The repository's checks and OpenSpec's pass, and the work meets each
requirement of the delta. The checks and the reading are of `b2fccf4ec`,
against `bolt/what-timber-writes-and-signs-has-its-lasting-form` at
`5ed68543a`.

## The checks

`sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form`, run once
with no command: exit 0, "passed: 46 tasks (43 replayed)", "recorded already
under their keys for b2fccf4". `command:test` was among the replays, with 1,288
unit tests passed, the tests of tasks 1.13 and 1.14 among them. The run left out
the three `cli:dist-*` archives and `site:release`, which run only in the forge.

## OpenSpec

- `openspec instructions apply --json`: 20 of 20 tasks done.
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

The site's page on landings names both forms.

## The points that the verification at `69e99d79d` found

1. **`raw_value` is off again.** No manifest of the workspace turns it on, and
   `an_object_named_as_a_raw_value_reads_as_the_object_it_is` holds the command's
   build to that, whichever crate would turn it on. The reader finds the bytes of
   an entry and of a mark with the parser as it stands (`parts` and `at` in
   `test_result.rs`). It looks up a member by its first name only after a typed
   read has refused that member twice, so no second one is passed over in
   silence. The code was read for this; no comparison with another reader was
   run.
2. **Bytes after a Test Result** are refused for that reason, as "the envelope
   holds no Test Result: trailing characters".
3. The design's part 4 says "a file's name, digest, order and check".

## Beside the work

The standing scenario "Subjects that say other than the results" gives one
sentence for each such refusal, that the subjects are not the run's results and
their files. That sentence is of sluice's own form, whose results name their
files. For a Test Result the delta's own scenarios give other words, and the
code says those. The scenario does not say that it is of the one form.
