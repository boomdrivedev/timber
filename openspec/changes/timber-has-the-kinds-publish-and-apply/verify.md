# Verify

The work at 4d5cb37bec meets each requirement and scenario of the change, judged
by reading the code, the tests and the documents. No test was run.

## Checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | started once at 4d5cb37bec, and ended by its own process ID while it waited for room, before any check ran. The person's word: no tests run on this computer |
| `sluice exec main -- moon run root:format root:changes root:specs core:lint command:lint nix:typecheck plugin-claude-code:validate` | passed at 4d5cb37bec, all 7, six of them from moon's cache |
| `openspec instructions apply --change timber-has-the-kinds-publish-and-apply --json` | 18 of 18 tasks done |
| `openspec validate timber-has-the-kinds-publish-and-apply --strict` | valid |

### Runs owed

They run on the Mac Studio, on the bolt's newest head:

- `command:test`, with `commands::params`, `commands::publish::tests::params_`,
  `commands::apply::tests::params_` and `commands::apply::tests::same_credentials_`.
- `core:test`, with `publish::store_asked_` and `publish::uncounted_files_`.
- `command:tools`, with `kinds::`, `own_computer::` and `adapter::`, whose terminal
  is now the shared one of `terminal.rs`.

The change's tasks name these runs as their checks. This report does not confirm
that they passed.

## What the bolt's newest head asks of the merge

The branch was cut at 6ab4689a8d. `bolt/timber-next` is now at 6a4328a543. Its
commit 816eb6030f gives a command the drive that keeps its repository. Git's trial
merge of the two shows two things to mend, neither a fault against this change:

1. `crates/timber-command/tests/end_to_end/own_computer.rs` conflicts. Both sides
   add tests at the end of the file. Both stay.
2. `params_name_the_drive_over_the_environments`, in
   `crates/timber-command/src/commands/publish.rs`, calls `open::command_drive`,
   which the bolt moved to `bindings::command_drive`, with the checkout as its first
   argument and an answer of `Taken`, whose `id` is the drive. Git merges the file
   without a conflict, and the unit tests then do not compile.

## The requirements

| Requirement | Met by | Its test |
|---|---|---|
| boomdrive-plugin: The plugin is a folder of timber's tree | `plugins/boomdrive` holds the policy, two kinds, the README, `moon.yml` and `tests/policies.sh`; `plugins/**` is in the component's paths | read |
| boomdrive-plugin: The plugin's kinds lie in flume's folder | `flume/kinds/apply@1` and `publish@1`, and no `flume.lock` | `kinds_read_as_flume_reads_them_are_the_recorded_two` |
| command-line: Publish and apply read their arguments from a file | `commands/params.rs`, and `Cli::bound`, which takes the file before the store is bound | `params_publish_the_branch_into_the_drive_and_move_its_channels`, `params_name_the_drive_over_the_environments`, `params_put_live_what_the_typed_arguments_do_and_give_the_start_back` |
| command-line: An apply gives back the start that its file names | `start_line` and `json` of `commands/apply.rs`, for an apply made, none to make, declined and refused | `params_give_the_start_back_in_the_json_of_each_answer`, `params_without_yes_ask_at_a_terminal` |
| command-line: A params file outside its form is unreadable | `params::read`, whose words name the file and each wrong key and no value | `params_of_each_wrong_file_are_unreadable_naming_it`, `params_that_cannot_be_read_…` of both commands |
| command-line: A params file stands alone | `conflicts_with_all` on both commands, with `--json` and `--yes` left out of it | `params_beside_another_argument_…` of both commands |
| flume-kinds: timber gives flume two kinds, each one command | the two `kind.toml` | `kinds_read_as_flume_reads_them_are_the_recorded_two`, `kinds_read_with_a_stage_of_an_agent_are_refused_naming_the_state` |
| flume-kinds: The publish kind publishes the branch and makes the policy's moves | `publish@1` | `kinds_publish_a_landing_into_the_files_drive_and_then_change_nothing` |
| flume-kinds: The apply kind puts one installation live and asks nobody | `apply@1`, with `--yes` | `kinds_apply_two_installations_and_hand_neither_a_version_twice` |
| flume-kinds: Each kind takes every end of its command | the two transitions of each | `kinds_read_with_an_end_that_nothing_takes_are_refused_naming_it`, `kinds_apply_of_a_head_that_lacks_a_claim_exits_1_with_nothing_live` |
| flume-kinds: A kind names nothing of a computer or a repository | the packages name only the command and `{{params}}` | the test of two installations, `production` and `staging`. It takes two installations of one component, where the scenario has two components; the package and its words are the same for both |
| flume-kinds: A kind holds nothing for a credential | the packages; an unknown key is refused by name | `params_that_cannot_be_read_name_each_key_and_apply_nothing` |
| flume-kinds: The bytes of a kind's version stay as they are | the hash recorded for each in `kinds.rs` | `kinds_read_with_one_more_comment_are_refused_naming_both_hashes` |
| installation-credentials: An apply gets the same credentials whatever runs it | no code of the kinds: `timber apply` reads them | `same_credentials_reach_the_tool_and_the_report_from_a_job_and_a_kind`, `same_credentials_missing_are_the_same_words_from_a_job_and_a_kind` |
| installation-credentials: A computer's own variables give no credential | the same | `same_credentials_are_the_places_whatever_the_computers_own_variables_hold` |
| publishing: A publish refused for an entry names the pass that did not count | `asked_of` in `timber-core`'s `publish.rs`, after the words on passes | the two `uncounted_files_` tests |
| publishing: A publish refused for what its store lacks names the store | `asked_of` | the `store_asked_` tests, and `own_computer`'s two `another_computer_` tests |

The README, the two guides and the skill `setting-up-timber` say what tasks 1.4,
2.3 and 4.1 to 4.4 ask of them. That flume's commit cac6bfcb9 ends such a place by
itself was not checked here.
