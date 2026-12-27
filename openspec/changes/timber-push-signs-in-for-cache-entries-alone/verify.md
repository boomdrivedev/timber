# Verify report

Read at `7060621c4`, against `bolt/timber-reaches-the-clouds-registry` at
`8fc6ca588`. **The checks fail: `command:test` has five failed tests. The
change is not archived.** Read against its specs, the work's behaviour
meets each requirement. What fails is in the tests that the new protocol
number touches.

## The checks

`sluice exec bolt/timber-reaches-the-clouds-registry`, run once on
`7060621c4`: exit 1, `failed: command:test`, 20 results recorded for the
head. `core:test`, `cli:test` and `site:build` are among those that pass.
In `command:test`, 1,596 tests of the library pass and 5 fail, and cargo
ran no test program after the library's.

Each failed test writes the protocol's number as a literal that task 1.1
made old by raising `PROTOCOL` from 9 to 10:

| test, in `crates/timber-command/src/` | what it says | the literal |
|---|---|---|
| `commands::status::page_asked::by_a_newer_timber_is_answered_by_a_process_of_its_own` | "it speaks protocol 9, and this timber speaks 10. It is timber 0.51.0. Run timber 0.51.0 or newer." | `hello(9, ..)` in `commands/status.rs:863`, the process that is started, and `:891` |
| `commands::status::page_asked::by_an_older_timber_uses_the_process_as_it_is` | the same words | `hello(9, ..)` in `commands/status.rs:903` |
| `commands::sync::serving_reached::by_a_newer_timber_is_a_process_of_its_own` | the same words | `hello(9, ..)` in `commands/sync.rs:908`, the process that is started, and `:931` |
| `commands::sync::serving_reached::by_an_older_timber_is_the_process_as_it_is` | the same words | `hello(9, ..)` in `commands/sync.rs:939` |
| `profiles::drive_store::drive::reach::table::a_later_protocol_is_unreadable_naming_both_and_the_version_to_run` | "the command was answered Ok(Some(Asking { .. protocol: 10, version: \"0.60.0\" .. }))" | `process(&command, 10, "0.60.0")` and the words `"protocol 10", "9"` in `profiles/drive_store/drive/reach.rs`, where 10 is no later protocol now |

The code does what the design says of an older process: a command of
another protocol does not use it as it is, and a newer one has it end. So
the tests are to take their numbers from `PROTOCOL`, the last one a number
above it, and the code stays.

`command:tools`, the end-to-end tests, is in no gate, and this stage did
not run it. The change edits five of its files.

## OpenSpec

- `openspec instructions apply --change
  timber-push-signs-in-for-cache-entries-alone --json`: 24 of 24 tasks
  complete, state `all_done`.
- `openspec validate timber-push-signs-in-for-cache-entries-alone
  --strict`: valid.
- `openspec archive`: not run, since the checks fail.

## The specs against the work

Each test named here passed in the run above. "Read" means held by the
code or the page as read, with no test of that exact scenario.

| requirement | held by |
|---|---|
| An attached host binds the registry of an account's drive | `an_attached_hosts_writers_bind_the_registry_that_the_serving_process_names` |
| An attached host with no registry writes none | `an_attached_host_whose_account_names_no_registry_binds_a_store_refusing_each_put`, `an_attached_host_whose_sync_gives_no_token_is_unreadable_in_its_words` |
| An attached host signs in to the hosted registry with its key | `an_attached_hosts_push_signs_in_with_its_statement_for_timbers_cloud` |
| An attached host's push refuses an outside registry | `an_attached_hosts_push_to_an_outside_registry_is_refused_naming_it` |
| A pool's push of a folder takes the registry its run gives | `a_pools_push_of_a_folder_binds_the_registry_its_run_gives_and_makes_no_trade`, `a_run_registry_of_another_form_is_unreadable_naming_the_variable`, `a_run_registry_changes_no_other_command_and_no_attached_host` |
| timber reads no registry variable | the last of those three |
| A job's hosted registry is signed in to as the job | `a_store_opened_with_a_sign_in_and_an_end_keeps_both` for the sign-in; the rest read in `sign_in_at` |
| A host signs in to the hosted registry with its statement | `a_host_signs_in_with_a_new_statement_at_each_challenge`, `a_host_with_no_key_is_unreadable_and_sends_nothing` |
| The host's statement goes only to the cloud's realm | `a_hosts_statement_is_not_asked_for_a_realm_elsewhere`, `no_answer_repeats_a_hosts_statement`, `a_registry_statement_is_never_printed` |
| A record's store keeps its sign-in and its end together | `a_store_opened_with_a_sign_in_and_an_end_keeps_both` |
| One login of a registry's host serves each repository of a push | `a_pools_push_trades_one_login_for_each_repository_it_writes` |
| The credential is the host's, reached at use | read in `Client::credential`, which asks a sign-in's token or the Docker configuration at each challenge |
| The process names a drive's registry | `led_registry_of_a_drive_with_no_sync_is_unreadable`; the registry that a sync names is read in `LiveDriveStore::registry` |
| The process gives a registry statement to its asker alone | `led_gives_a_registry_statement_for_the_origin_asked_while_the_store_is_held`; that a drive with no account reads no key is read in `Leading::registry_statement` |
| The process's hello gives its version and who keeps it | `the_hello_names_protocol_10_its_version_who_started_it_and_its_build` |
| A landing on one host replays on another | read; its proof is an end-to-end test, not run here |
| setting-up-timber teaches the rules of a release that the check holds | read in the skill, which names `[cache] push = "timber push {folder}"` in both places |

Task 4.4's search finds no page that names a release that fetches main and
pushes, and task 4.5's finds the push in `README.md`.
