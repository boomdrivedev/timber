# Verify

**Verdict: holds.** The checks that ran pass, OpenSpec holds the change
valid with every task done, and reading the work against the specs found
no requirement that it misses. The change can be archived.

## The checks

`sluice exec bolt/timber-says-which-versions-break-something`, run at
1c22c52ad against the bolt at da98e2c33: 26 tasks passed, 4 of them
replayed, none failed, exit 0. In the Rust tests none failed and none was
ignored: `core:test` 520, `seams:test` 79, `cli:test` 1112 library tests
and 63 others. sluice ran `site:build` a second time itself, since moon
had replayed it with no result that sluice recorded.

The command was given twice. The first time it stood in the change's own
directory, where sluice opened no repository and exited 3 before any check
started. The run above is the only one that ran checks.

Not run here:

- `cli:dist-*` and `site:release`, which run only in the pool `forge`.
- The binary tier, `check-tools`, which is in no gate. Task 3.6's test,
  `another_tool_asks_a_drives_versions_on_the_socket`, is in it, and was
  read, not run.

## OpenSpec

- `openspec instructions apply --json`: 16 of 16 tasks done.
- `openspec validate --strict`: the change is valid.

## The requirements

Each was read against the code and its tests. The tests named passed in
the run above, but for the one of the binary tier.

| Requirement | Finding |
|---|---|
| `publishing`: a version's index says whether the version breaks something | Met: `Versioned::breaking` asks `change`, which chooses the number, of the same commits. `breaking_is_said_yes_or_no_where_the_number_is_the_same`, `breaking_elsewhere_in_the_repository_is_not_said_of_a_component`, `breaking_is_said_no_of_a_prerelease`, and a property over drawn histories |
| `publishing`: a repeat publish leaves what the index says | Met: `breaking_is_not_written_by_a_repeat_publish`, `breaking_said_once_is_the_same_on_a_repeat` |
| `layout-store`: an index holds the word in its bytes | Met: `breaking_yes_and_no_read_back_at_two_digests`, `breaking_left_unsaid_keeps_the_digest` |
| `layout-store`: an annotation that timber does not know refuses no index | Met: `breaking_of_another_value_says_nothing_and_the_index_is_read`, and `breaking_said_or_not_is_read_alike_by_a_published_timber` over a copy of the reader of `v0.28.0`, compared here with that tag |
| `store-copy`: a copied index keeps the word | Met: `breaking_is_copied_as_the_source_says_it_under_its_digest` |
| `versions-question`: each version says whether it breaks something | Met: `breaking_is_yes_no_or_absent_as_each_index_says`, with a version that no channel took |
| `versions-question`: the word comes from the index alone | Met: `breaking_that_only_the_history_shows_is_absent`, `breaking_is_read_in_the_store_each_version_was_published_to` |
| `versions-question`: an index that cannot be read is said to be unread | Met: `breaking_in_a_store_that_does_not_answer_is_unreadable_until_it_does`, `breaking_of_an_index_the_store_no_longer_holds_is_unreadable_naming_it`, `breaking_with_no_checkout_on_the_host_is_unreadable_saying_so` |
| `versions-question`: reading holds an answer back only so long | Met: `INDEX_READS` is 20 seconds, counted from the first read over the whole answer. `breaking_past_the_time_for_reads_says_to_ask_again_and_goes_on_then`, `breaking_is_asked_once_for_each_version_the_newest_of_every_component_first`, `breaking_index_whose_read_failed_is_read_again` |
| `versions-question`: the answer grows within its protocol | Met: `PROTOCOL` stays 8, and the test of the answer's shape gains the field and changes no other. The binary's own answer is the test of the binary tier, not run here |
| `versions-question`, modified: an answer holds nothing of another drive | Met: what is kept of an index is under its drive, repository and digest. `an_answer_for_one_drive_is_that_of_a_host_that_holds_it_alone` draws a word for each version, `breaking_index_is_read_once_for_its_own_drive_and_repository_alone` |

The site says the same in `stores`, `surfaces`, `how-it-works` and
`self-hosting`.
