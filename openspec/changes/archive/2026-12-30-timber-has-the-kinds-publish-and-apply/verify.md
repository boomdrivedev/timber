# Verify

The work at 0c272fd29b meets each requirement and scenario of the change, judged
by reading the code, the tests and the documents. This report confirms no test:
the runs below are owed.

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | started once at 0c272fd29b, against e7058441bf, and ended by its own process ID during its lints, on the person's word that no tests run on this computer. It is no pass, and sluice recorded nothing. No check had failed, and no test had started |
| `sluice exec main -- moon run root:format root:lint-biome root:lint-cargo-deny root:commits root:changes root:specs nix:typecheck nix:lint plugin-claude-code:validate core:lint command:lint` | passed at 0c272fd29b, all 11, 8 from moon's cache |
| `openspec instructions apply --change timber-has-the-kinds-publish-and-apply --json` | 24 of 24 tasks done |
| `openspec validate timber-has-the-kinds-publish-and-apply --strict` | valid |

### Runs owed

They run on the Mac Studio, on the bolt's newest head:

- `command:test`, with `commands::params`, `commands::publish::tests::params_`,
  `commands::apply::tests::params_` and `commands::apply::tests::same_credentials_`.
- `core:test`, with `publish::store_asked_` and `publish::uncounted_files_`.
- `command:tools`, with `kinds::`, `own_computer::`, `signed_results::` and
  `adapter::`, whose terminal is the shared one of `terminal.rs`.
- `site:build` and `site:test`, for the two guides.

The change's tasks name most of these as their checks, and are ticked as written.

## The requirements

| Requirement | Met by | Its test, read and not run |
|---|---|---|
| boomdrive-plugin: The plugin is a folder of timber's tree | `plugins/boomdrive` holds the policy, two kinds, the README, `moon.yml` and `tests/policies.sh`; `plugins/**` is in the component's paths | none; the files listed |
| boomdrive-plugin: The plugin's kinds lie in flume's folder | `flume/kinds/apply@1` and `publish@1`, and no `flume.lock` | `kinds_read_as_flume_reads_them_are_the_recorded_two` |
| command-line: Publish and apply read their arguments from a file | `commands/params.rs`, and `Cli::bound`, which takes the file before the store is bound | `params_publish_the_branch_into_the_drive_and_move_its_channels`, `params_put_live_what_the_typed_arguments_do_and_give_the_start_back` |
| command-line: A params file's drive is a named drive | `take_params` sets the argument of `--drive`; `Command::drive_named_by` and `Taken::line_naming` give the line's words | `params_name_the_drive_over_the_environments`, `a_launchs_file_names_its_drive_over_the_one_that_keeps_the_repository`. The first holds the line's words, the second the stores and the answer's `drive`. No test reads the line from the binary's standard error; `Cli::bound` hands the words to `bindings::load`, which prints them |
| command-line: An apply gives back the start that its file names | `start_line` and `json` of `commands/apply.rs`, for an apply made, none to make, declined and refused | `params_give_the_start_back_in_the_json_of_each_answer`, `params_without_yes_ask_at_a_terminal` |
| command-line: A params file outside its form is unreadable | `params::read`, whose words name the file and each wrong key and no value | `params_of_each_wrong_file_are_unreadable_naming_it`, `params_that_cannot_be_read_…` of both commands |
| command-line: A params file stands alone | `conflicts_with_all` on both commands, with `--json` and `--yes` left out of it | `params_beside_another_argument_…` of both commands |
| flume-kinds: timber gives flume two kinds, each one command | the two `kind.toml` | `kinds_read_as_flume_reads_them_are_the_recorded_two`, `kinds_read_with_a_stage_of_an_agent_are_refused_naming_the_state` |
| flume-kinds: The publish kind publishes the branch and makes the policy's moves | `publish@1` | `kinds_publish_a_landing_into_the_files_drive_and_then_change_nothing`, `kinds_publish_nothing_where_the_newest_landing_is_not_known`. That the latter moves no channel is held by the unit test `params_of_a_branch_whose_newest_landing_is_not_known_publish_nothing` |
| flume-kinds: The apply kind puts one installation live and asks nobody | `apply@1`, with `--yes` | `kinds_apply_two_installations_and_hand_neither_a_version_twice` |
| flume-kinds: Each kind takes every end of its command | the two transitions of each | `kinds_read_with_an_end_that_nothing_takes_are_refused_naming_it`, `kinds_apply_of_a_head_that_lacks_a_claim_exits_1_with_nothing_live` |
| flume-kinds: A kind names nothing of a computer or a repository | the packages name only the command and `{{params}}` | `kinds_apply_two_components_by_one_package_and_words_that_differ_in_the_path` |
| flume-kinds: A kind holds nothing for a credential | the packages; an unknown key is refused by name | `params_that_cannot_be_read_name_each_key_and_apply_nothing` |
| flume-kinds: The bytes of a kind's version stay as they are | the hash recorded for each in `kinds.rs` | `kinds_read_with_one_more_comment_are_refused_naming_both_hashes` |
| installation-credentials: An apply gets the same credentials whatever runs it | no code of the kinds: `timber apply` reads them | `same_credentials_reach_the_tool_and_the_report_from_a_job_and_a_kind`, `same_credentials_missing_are_the_same_words_from_a_job_and_a_kind` |
| installation-credentials: A computer's own variables give no credential | the same | `same_credentials_are_the_places_whatever_the_computers_own_variables_hold` |
| publishing: A publish refused for an entry names the pass that did not count | `asked_of` in `timber-core`'s `publish.rs`, after the words on passes | the two `uncounted_files_` tests |
| publishing: A publish refused for what its store lacks names the store | `asked_of`, over each component's answer | the `store_asked_` tests, and `own_computer`'s two `another_computer_` tests |

The README, the two guides and the skill `setting-up-timber` say what tasks 1.4,
2.3 and 4.1 to 4.4 ask of them. That flume's commit cac6bfcb9 ends such a place by
itself was not checked here.
