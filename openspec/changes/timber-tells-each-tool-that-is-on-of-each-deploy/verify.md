# Verification

The repository's checks and OpenSpec's pass, both findings of the report at
`74fe91042` are mended, and the work meets its specs. The code verified is
that of `be695e03a`, which holds
`bolt/timber-tells-other-tools-of-its-versions-and-deploys` at `1334fbf1b`.

## The findings of the report before

- **An address is named before a key.** `Tools::open` is handed the reading of
  the key, and GitHub's code looks at the address first
  (`github::shown`). An installation with no address, or with one that not
  everyone can open, is named for that once, with no key named, read or looked
  for. Held by
  `untold_installation_that_github_does_not_show_is_named_for_its_address`,
  `deployment_of_an_installation_no_one_can_open_is_not_asked_for` and
  `tells_key_of_a_tool_left_out_is_neither_read_nor_named`.
- **The version's files have a minute of their own.** `Told::ready` reads them
  before the tool's minute begins, and the time that is left is given to the
  store as an end. Each request to a registry, each run of a credential helper
  and each file of a layout is held to it. The waits of the registry's client
  are of its writes alone, so no read waits outside the end. Held by
  `files_not_read_in_a_minute_are_read_again_for_the_next_state`,
  `files_that_take_long_spend_none_of_the_tools_minute`,
  `files_that_are_refused_are_read_again_within_their_minute`,
  `a_store_whose_end_is_over_reads_nothing`,
  `a_read_of_a_registry_that_hangs_is_ended_by_the_clients_end`,
  `a_credential_helper_is_asked_within_the_clients_end` and
  `deadline_ends_a_fed_run_and_each_process_it_started`.

## The requirements added with the mend

| Requirement | Held by |
|---|---|
| Files that were read serve each later state | `files_that_take_long_…`, `program_finds_the_versions_files_written_once_for_each_state` |
| Tools are told one after another | `untold_states_of_two_tools_hold_the_apply_for_two_minutes_each_at_most`: the target is asked at four minutes, and the end holds two more |
| The run names what a tool never took, the end alone among it | `untold_end_says_that_the_tool_still_shows_the_deploy_as_started` |
| No line of a tool's key is in the run's output | `untold_words_hold_no_line_of_a_key_of_three_lines` |
| The maker asks for the key only for a tool that it tells | `the_fake_tools_record_what_was_not_told`, `tells_key_of_a_tool_left_out_…` |

The credential lookup that has an end was read beside `docker_credential`
1.4.0, whose order it keeps: the registry's own helper, what the file holds,
and then the helper of every registry. Every other command opens its stores
with no end, as before.

`git diff 74fe91042..HEAD` was read for the code, its tests, the pages and the
change's documents. The rest of the change was verified by the reports before,
and the mend changes nothing else of it. The core's steps after the judging
were read again, and stand as the table of the design's decision 3 says.

## The checks

- `sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`,
  once with no command after it, on a clean tree at `be695e03a`: exit 0,
  "passed: 28 tasks (23 replayed)". It left out the three `cli:dist-*`
  archives and `site:release`, which run only in the forge.
- The binary tier was not run here, since the checks that the repository names
  leave it out. Task 8.10 records its run by the apply stage.
- The live test on GitHub was not run, since it needs a person's token.

## OpenSpec

- `openspec instructions apply --json`: 49 of 49 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.

## To know of

None is a shortfall against the specs.

- GitHub's code reads the key before it looks at the checkout's repository,
  which it needs too. An apply whose checkout names no repository ends at its
  drive store, before any tool is told, so no run shows this.
- A tool that fails at once is tried six times in about 31 seconds, by the
  design's decision 5. So is a read of the files that is refused at once.
- Another form of a tool's key, such as base64, is not taken out of its last
  words. The site says that a program must not print its key.
