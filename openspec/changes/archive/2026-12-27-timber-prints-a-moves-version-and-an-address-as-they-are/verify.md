# Verification

Verified at `85d77aea4` against `bolt/timber-releases-from-your-own-computer`
at `d0c3a8a`. The work holds by reading. No test ran in this stage.

## Checks

`sluice exec bolt/timber-releases-from-your-own-computer` was started once and
ended by its own process while it waited for room on the host, before any
check began (exit 143). boomdrive-ops directed that no test runs on this
computer: the bolt's tests run on the Mac Studio. So the checks have neither
passed nor failed here.

Owed on the Mac Studio, on the bolt's newest head:

- the checks that the gate names for this change: the format, lint and tests of
  `seams`, `verify`, `core` and `command`, with whatever else depends on them,
  and the site's build and page checks;
- `check-tools` for `crates/timber-command/tests/end_to_end/landing_sluice.rs`,
  which holds the scenarios of `sluice-landing` and which no gate requires.

The forge alone runs `cli:dist-*` and `site:release`, at the merge.

Task 4.1 records the format and the four crates' Clippy as passed in the apply
stage; this stage did not run Clippy again.

sluice warned that `crates/timber-core/src/publish.rs` would conflict with
submission #630, `change/beta-moves-by-the-computers-own-key`.

## OpenSpec

- `openspec instructions apply --json`: 7 of 7 tasks done, state `all_done`.
- `openspec validate --strict`: the change is valid.
- The search that each of tasks 1.1 to 3.3 gives as its check was run, and
  each finds what the task says.

## Requirements, by reading the code and its tests

| spec | scenario | code | test |
|---|---|---|---|
| command-line | a record's path that holds a line's end | `printable` | `a_records_path_and_its_words_are_told_with_no_control_character`, `a_record_whose_name_breaks_a_line_is_told_on_one` |
| command-line | a name that begins as a command | `printable` | `a_name_keeps_all_but_what_ends_a_line_or_begins_a_command`, `a_build_whose_name_breaks_a_line_is_told_on_one` |
| command-line | a reason that names an IPv6 address | `printable`, `render::not` | `an_address_in_a_reason_is_printed_as_it_is` |
| channel-status | a channel at a version that holds a line's end | `status.rs`, `channel`, `promoted` | `a_channels_version_that_breaks_a_line_is_on_one` |
| channel-status | a move from such a version | `status.rs`, `promoted` | `a_version_moved_from_that_breaks_a_line_is_on_one` |
| channel-status | an installation of such a version | `status.rs`, `installation`, `head` | `an_installations_versions_that_break_a_line_are_on_one` |
| channel-status | a version that holds nothing to escape | the same | `a_version_with_nothing_to_escape_is_printed_as_it_is` |
| sluice-landing | a ref that names a file | `Sluice::held` | `a_ref_that_points_at_no_commit_is_passed_over_and_named`, end to end |
| sluice-landing | a file under the tested commit | `Sluice::held` | `a_record_that_cannot_be_read_is_passed_over_and_named`, end to end |
| publishing | beside a failure; a stray ref beside a pass that does not count | `Run::by_task`, `Run::unread` | `a_refusal_with_no_pass_that_counts_names_each_record_that_cannot_be_read` |
| publishing | beside nothing; a file and a stray ref | `Run::may_hold_a_verdict` | `a_stray_ref_beside_a_file_that_is_no_record_is_refused_naming_both`, and the test above |
| publishing | a stray ref beside no result | `recorded_none` | `a_ref_that_points_at_no_commit_stops_no_build_of_a_landing_with_no_result` |

In the last scenario, the command names the ref through
`Landing::passed_over`, which `held` records and the program prints after every
command. The end-to-end test holds the record, and the tests of
`tell_passed_over` hold the line.

`printable` also has two property tests, over what it escapes and what it
keeps. The guide of the signers says what a stray ref stops. No gap was found.
