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
   `test_result.rs`). The second reading below compares it with the reader that
   it replaced.
2. **Bytes after a Test Result** are refused for that reason, as "the envelope
   holds no Test Result: trailing characters".
3. The design's part 4 says "a file's name, digest, order and check".

## The second reading, of what changed since `dc0ad8bdf`

Measured outside the tree, with the reader of `b2fccf4ec` beside the one of
`dc0ad8bdf`, to which the parser itself gives the bytes. Both ran on
`serde_json` 1.0.154.

- **The bytes found are the ones that the typed read counted.** 1,381,800
  generated payloads: strings that hold brackets, commas, quotes and
  backslashes, names written with an escape, numbers beside a bracket, white
  space at each place, empty lists and objects, nesting to 300, members out of
  order and twice, and half of them with bytes changed at random. Both readers
  read the same 497,347 to the same run, 438,845 replays among them, and refused
  882,920 in the same words. The other 1,533 are not UTF-8. The reader of before
  refused bytes that are not UTF-8 in an entry or a mark. The one of now passes
  over them in what it does not read, as it does elsewhere in a statement. Each
  such payload that it read gave the run that the reader of before gives with
  those bytes replaced. No failure and no replay was read as a pass.
- **Long and deep entries.** An entry a million lists deep, alone or in a named
  entry, one of five million characters, and a hundred thousand entries were each
  passed over, in 46 ms or less.
- **The time is in proportion to the length.** Replays with other marks beside:
  9.9, 20.0 and 40.7 ms for 10,000, 20,000 and 40,000 subjects. Passes with a
  file each: 14.0, 28.3 and 59.2 ms for 10,000, 20,000 and 40,000 checks.
- **`raw_value` is in no build.** `cargo tree` gives `serde_json` without it for
  the program on the three targets of the archives and on both Linux targets of
  the flake, and for the workspace with its tests. The new test runs in the
  gate's `command:test`, on the host's target. It does not run in a released
  build, so a crate that only another target takes would escape it. There is
  none today.
- **Tasks 1.13, 1.14 and 3.4 and the design's part 4** say what the code does.
  One sentence of the design is loose: the read of the whole payload refuses
  `replayed` twice, and `pushed` twice is refused by the read of its entry.

## Beside the work

The standing scenario "Subjects that say other than the results" gives one
sentence for each such refusal, that the subjects are not the run's results and
their files. That sentence is of sluice's own form, whose results name their
files. For a Test Result the delta's own scenarios give other words, and the
code says those. The scenario does not say that it is of the one form.
