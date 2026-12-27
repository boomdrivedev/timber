# Verification

The repository's checks and OpenSpec's pass, and the work meets each
requirement and scenario of the change's spec. Verified at `87013c1cb`
against `bolt/timber-tells-other-tools-of-its-versions-and-deploys`, at
`918da4eae`.

## The checks

`sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`,
run once with no command after it: exit 0, "passed: 12 tasks (7 replayed)",
"recorded 5 results under their keys for 87013c1". It left out the three
`cli:dist-*` archives and `site:release`, which run only in the forge.

The proof against github.com, `moon run command:github-release`, was not
run: a person runs it, with a token that they make. Its code was read here,
and `command:lint` passes over it.

## OpenSpec

- `openspec instructions apply --json`: "All tracked tasks are complete",
  8 of 8.
- `openspec validate --strict`: "Change
  'timber-writes-a-checksum-file-beside-each-file-of-a-github-release' is
  valid".

## Requirements read against the work

The code is `mod.rs` and the tests are `tests.rs`, both under
`crates/timber-command/src/profiles/target/github_release/`. `command:test`
names each test here as passed.

| requirement | scenario | code and test | |
|---|---|---|---|
| Each named file has its checksum file beside it | A checksum file for each file | `apply`; `a_first_apply_makes_a_draft_uploads_its_assets_and_publishes_it_latest` | met |
| | A draft release's checksum files | `apply`; `a_draft_tables_release_holds_the_checksum_files` | met |
| | A release of notes alone has no checksum file | `apply`; `a_table_with_no_files_attaches_none` | met |
| A checksum file holds what shasum prints | The line of a file | `Attachment::checksum`; `checksum_line_is_what_shasum_prints` | met |
| No two assets of a release have one name | A file named as another's checksum file | `GithubRelease::unclashing`, read first by current, apply and report; `clashing_files_are_unreadable_naming_both_with_nothing_run` | met |
| | An output that the table does not name | `checksums_folder`, apart from the version's files; `an_output_named_as_a_checksum_file_that_files_does_not_name_changes_nothing` | met |
| Apply attaches each asset the release does not hold | Assets held already; An asset of other bytes | `attach`; the proptest `an_apply_uploads_each_named_asset_the_release_lacks_and_removes_none` | met |
| | A checksum file of other bytes | `attach`; `a_checksum_file_of_other_bytes_is_uploaded_alone` | met |
| | A release made before checksum files | `attach`; `a_release_made_before_checksum_files_takes_them_and_no_other_asset` | met |
| | A second apply | `attach`; `a_second_apply_uploads_nothing_and_leaves_the_release_as_it_was` | met |

The site's page on targets says what the work does: the file and its line,
the table that is refused, and the release made before.
