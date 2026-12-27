# Verify report

Read at `9c60748f0`, against `bolt/timber-reaches-the-clouds-registry` at
`8fc6ca588`. **The checks pass, and the work meets each requirement of the
change's specs. The change can be archived.**

## The checks

`sluice exec bolt/timber-reaches-the-clouds-registry`, run once on
`9c60748f0`: exit 0, 20 tasks passed, 8 of them replayed, and 12 results
recorded for the head. `core:test` passes 815 tests of the library.
`command:test` passes 1,620 tests of the library and 64 of its test program.
`cli:test`, `command:lint` and `site:build` pass too. Each test that
`tasks.md` names in a check is in that run's log as passed.

The run left out `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
`cli:dist-aarch64-darwin` and `site:release`, which run only in the forge:
the merge builds them. `command:tools`, the end-to-end tests, is in no gate,
and this stage did not run it. The change edits five of its files.

The tests of another user stand one in by its number: no test runs a process
of a second user of the computer.

## OpenSpec

- `openspec instructions apply --change
  timber-push-signs-in-for-cache-entries-alone --json`: `all_done`, all 51
  tasks complete.
- `openspec validate timber-push-signs-in-for-cache-entries-alone
  --strict`: valid.

## The specs against the work

Each test named here passed in the run above. "Read" means held by the
code or the page as read, with no test of that exact scenario.

| requirement | held by |
|---|---|
| An attached host binds the registry of an account's drive | `an_attached_hosts_writers_bind_the_registry_that_the_serving_process_names` |
| An attached host with no registry writes none | `an_attached_host_whose_account_names_no_registry_binds_a_store_refusing_each_put`, `an_attached_host_whose_sync_gives_no_token_is_unreadable_in_its_words` |
| An attached host signs in to the hosted registry with its key | `an_attached_hosts_push_signs_in_with_its_statement_for_timbers_cloud` |
| An attached host's push refuses an outside registry | `an_attached_hosts_push_to_an_outside_registry_is_refused_naming_it` |
| A pool's push of a folder takes the registry its run gives | `a_pools_push_of_a_folder_binds_the_registry_its_run_gives_and_makes_no_trade`, `a_run_registry_of_another_form_is_unreadable_naming_the_variable`, `a_run_registry_that_is_no_text_is_given_and_unreadable_naming_the_variable` |
| A run's empty address never becomes the job's sign-in | `a_run_registry_that_is_empty_in_a_job_is_refused_by_name_and_asks_no_token`, `a_pools_push_of_a_folder_binds_the_registry_its_run_gives_and_makes_no_trade`, whose last case sets no address |
| A computer that is attached to an account reads no run's registry | `a_push_of_a_folder_in_a_job_on_an_attached_computer_is_refused_and_asks_no_token`, with an address, an empty one and none, `a_run_registry_changes_no_other_command_and_no_attached_host` |
| A run's push takes the run's own login alone | `a_runs_push_with_no_login_of_its_own_is_refused_and_sends_nothing`, `a_pools_push_trades_one_login_for_each_repository_it_writes`, whose login has helpers beside it |
| A run's Docker configuration is a plain file outside the checkout | `a_runs_docker_folder_that_is_relative_or_in_the_checkout_is_refused_by_name`, `a_runs_docker_configuration_that_is_no_plain_file_is_refused_by_name` |
| An unreadable host.toml is no lack of an account | `an_unreadable_host_toml_is_unreadable_by_name_and_binds_no_writer`; that `local` is bound by the file is read in `Accounts::named` |
| timber reads no registry variable | `a_run_registry_changes_no_other_command_and_no_attached_host` |
| A job's hosted registry is signed in to as the job | `a_store_opened_with_a_sign_in_and_an_end_keeps_both`, `a_recorded_registry_at_the_hosted_host_signs_in_as_the_job`; the rest read in `sign_in_at` |
| A host signs in to the hosted registry with its statement | `a_host_signs_in_with_a_new_statement_at_each_challenge`, `a_host_with_no_key_is_unreadable_and_sends_nothing` |
| The host's statement goes only to the cloud's realm | `a_hosts_statement_is_not_asked_for_a_realm_elsewhere`, `a_hosted_realm_is_at_the_clouds_scheme_host_and_port_alone`, `no_answer_repeats_a_hosts_statement`, `a_registry_statement_is_never_printed` |
| A record's store keeps its sign-in and its end together | `a_store_opened_with_a_sign_in_and_an_end_keeps_both` |
| One login of a registry's host serves each repository of a push | `a_pools_push_trades_one_login_for_each_repository_it_writes` |
| A token is asked for the one repository of its request | `a_read_asks_to_pull_the_repository_it_reads_whatever_the_challenge_names`, `a_repositorys_name_that_would_widen_a_scope_is_refused_before_a_token_is_asked` |
| A write asks to pull and push its repository | the tests of `client.rs` that send a put, a delete and a read; the read's scope by the two tests above |
| The credential is the host's, reached at use | read in `Client::credential`, which asks at each challenge |
| The process names a drive's registry | `led_registry_of_a_drive_with_no_sync_is_unreadable`; the registry that a sync names is read in `LiveDriveStore::registry` |
| The process gives a registry statement to its asker alone | `led_gives_a_registry_statement_for_the_origin_asked_while_the_store_is_held`, `a_registry_statement_under_an_unreadable_host_toml_names_the_file`, `what_an_answer_holds_is_never_in_its_debug_text` |
| The process signs a statement for its own cloud alone | `a_registry_statement_for_another_origin_is_unreadable_and_reads_no_key`, `a_process_started_with_another_timber_cloud_signs_for_that_origin_alone` |
| A process that a command starts takes no cloud | `a_serving_process_that_a_command_starts_is_handed_no_timber_cloud`, on the command that `detached` runs |
| The process answers its own user alone | `the_socket_and_its_folder_are_the_users_own_whatever_the_umask`, `an_asker_of_another_user_or_of_none_known_is_not_answered`, `a_connection_of_another_user_is_closed_with_no_line_and_its_ask_is_not_taken` |
| A command speaks to its own user's process alone | `a_process_of_another_user_is_unreadable_naming_both_and_hears_nothing`; that the answer names the socket is read in `Reaching::unread`, and the case of no user given in `Asking::open_as` |
| The process's hello gives its version and who keeps it | `the_hello_names_protocol_10_its_version_who_started_it_and_its_build` |
| A landing on one host replays on another | read; its proof is an end-to-end test, not run here |
| setting-up-timber teaches the rules of a release that the check holds | read in the skill, which names `[cache] push = "timber push {folder}"` in both places; no fresh session was asked |

Task 4.4's search, run again, finds no page that names a release that
fetches main and pushes, and task 4.5's finds the push in `README.md`.
