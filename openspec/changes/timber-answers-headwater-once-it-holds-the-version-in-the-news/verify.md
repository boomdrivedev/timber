# Verify: timber-answers-headwater-once-it-holds-the-version-in-the-news

The verify stage's report on the branch
`change/timber-answers-headwater-once-it-holds-the-version-in-the-news` at
21f3a686c, which holds `bolt/timber-says-what-caused-each-version` at
df11c0f64. The checks pass, OpenSpec's checks pass, and the work meets
every requirement.

## The repository's checks

`sluice exec bolt/timber-says-what-caused-each-version`, run once at
21f3a686c with no command after it: passed, 18 tasks, exit 0. They compared
the branch with the bolt at df11c0f64.

| what | outcome |
|---|---|
| lint | `core:lint`, `cli:lint` and `conformance:lint` passed |
| typecheck | `core:typecheck`, `cli:typecheck` and `conformance:typecheck` passed |
| tests | `core:test`, `cli:test` and `conformance:test` passed, none failed or ignored |
| the generated schema | `cli:schema-generated` is not among the 18, since the branch changes none of its inputs; run by itself through `sluice exec main` with moon's `--force`, so that it compiled this code and replayed no earlier pass, it passed. At #362 it had failed to compile, on two functions of one name, `published` |
| end to end | the `serve` tests of the binary tier, the one file of it that the change touches, compiled and run through `sluice exec main`: 6 passed, none failed or ignored, `another_tool_asks_a_drives_versions_on_the_socket` among them |

Not run here: `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
`cli:dist-aarch64-darwin` and `site:release`, which run only in the pool,
and the other tests of the binary tier.

The bolt is now at 0e5659cb0, past df11c0f64. A trial merge of the two has
no conflict. The merged tree was not built or tested here.

## Published formats

No file of a published version changed. Against the bolt, the branch
changes nothing in `crates/timber-verify`, which holds the store's events
`v1.rs`, `v2.rs` and `v3.rs`, nothing in `crates/timber-seams`, which holds
the record types, and nothing in the files that pin the published schema
set. The change adds a question and its answer on the socket, whose
protocol goes from 7 to 8.

## OpenSpec

- `openspec instructions apply --change … --json`: 16 of 16 tasks done.
- `openspec validate … --strict`: the change is valid.

## Requirements

Test names are in `crates/timber/src/commands/serve/` unless said.

| requirement | met by |
|---|---|
| Asked on the serving process's socket | `Leading::serve`, `protocol::Question`, `PROTOCOL` 8; `the_hello_names_protocol_8`, `question_and_a_commands_ask_are_answered_in_turn_on_one_connection` |
| The one answer form | `answer_json` on one line; `question_with_no_drive_is_unreadable_and_leaves_the_connection_open`, `question_of_no_drives_form_is_refused_and_opens_no_store` |
| Each repository that the store names | `LiveDriveStore::repositories`; `answers_each_repository_of_the_drive_in_order`, `answers_the_one_repository_named_in_any_case`, `answers_absent_for_a_repository_the_drive_has_nothing_of` |
| Each channel's newest version and its moment | `timber_core::versions::entry`; core's `entry_of_a_channel_moved_twice_is_at_its_last_move`, `entry_of_a_channel_moved_back_gives_the_older_version_both_its_moves`, `entry_with_no_move_has_no_channel_and_its_versions` |
| Each head its own answer | core's `entry_with_a_fork_answers_the_channel_beside_it` |
| Versions with their notes | `timber_core::published_versions`, whose part `overview` shares; core's `published_alone_is_the_part_the_whole_of_status_holds`, `answers_the_heads_with_no_checkout_on_the_host` |
| Notes are text, absent or unreadable | core's `entry_gives_notes_as_text_absent_or_unreadable_and_nothing_else`, `answers_the_heads_beside_notes_that_cannot_be_had` |
| Which channels moved to a version | core's `entry_of_a_version_no_channel_took_has_no_moves`, `entry_of_a_version_with_no_publish_recorded_says_so_beside_its_move` |
| Where a version runs | `answers_which_installation_runs_a_version`, `answers_the_heads_and_the_notes_where_the_landing_cannot_be_read` |
| The wait for a named event | `Leading::wait`, 30 seconds from the line's read, the store's lock let go between looks; `wait_for_an_event_the_store_holds_ends_at_the_first_look`, `wait_is_ended_by_a_commit_that_a_command_makes_meanwhile`, `a_copys_head_reaches_an_event_only_once_its_pull_brings_it`; end to end, `another_tool_asks_a_drives_versions_on_the_socket` |
| Only a numbered event counts | `head_of` reads `heads.copy`; `head_of_a_synced_store_counts_the_objects_events_alone`, `wait_in_a_store_that_is_cut_off_never_takes_a_waiting_event_for_its_objects` |
| A missing event is said | `wait_for_an_event_that_never_comes_says_what_the_copy_holds`, `wait_that_ends_gives_the_syncs_trouble_before_it_says_to_ask_again`, `question_of_an_event_that_comes_later_is_answered_when_asked_again` |
| Nothing of another drive | each read takes the one `DriveId`, and `Host::bind_of` binds for it; the property test `an_answer_for_one_drive_is_that_of_a_host_that_holds_it_alone`, `a_checkout_is_bound_for_the_drive_asked_whatever_its_entry_names` |
| How it was read | `answers_the_drive_local_as_read_from_its_source`, `answers_a_store_cut_off_after_a_read_as_last_read_then`; a store never read is unreadable in `repositories` and `channels`, by reading the code |
| Writes nothing and starts nothing | `LedDriveStore` refuses `append` and `record`; `led_reads_and_refuses_each_write_leaving_the_store_as_it_was`, `answers_a_drive_asked_twice_alike_and_records_nothing`, `answers_absent_for_a_drive_this_computer_keeps_no_store_of` |

The site's `surfaces.mdx` and `ledgers.mdx` say what the question and its
answer are, as task 4.5 asks, and `site:build` passed with their links.

## Findings

None that keeps the change from its archive.
