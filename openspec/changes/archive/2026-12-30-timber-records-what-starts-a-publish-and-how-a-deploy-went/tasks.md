# Tasks

Built once the crate `timber-starts` and the pin of the published set are on
`bolt/timber-next`.

## 1. What this change stands on

- [x] 1.1 `timber-core` depends on `timber-starts`, and a test hands the crate a start, a begin, an end, a lapse and an ask of the pinned set's types. Check: `sluice exec main -- moon run core:test-files -- the_rule_takes_each_event_of_a_run`
- [x] 1.2 Hold this change's specs to the published forms, to the crate's `next` and `counts`, and to what `timber-has-the-kinds-publish-and-apply` says of an answer's `start`, and mend them where they differ. Check: `sluice exec main -- moon run root:changes`

## 2. The seam and the drive store

- [x] 2.1 The drive store's seam records a start, a begin, an end, a lapse and an ask, each held or waiting, and answers one installation's events; the fake keeps them, with another writer's event placed by a test; the drive store's group holds both. Check: `sluice exec main -- moon run conformance:test-files -- the_fake_drive_store_keeps_the_drive_stores_contract`
- [x] 2.2 The live store writes the five events and keeps the table `starts`. Check: `sluice exec main -- moon run command:test-files -- the_table_of_starts_keeps_each_of_the_five_events`
- [x] 2.3 A report and its run's end, and a refusal and its run's end, are each one commit. Check: `sluice exec main -- moon run command:test-files -- a_report_and_its_end_are_one_commit`
- [x] 2.4 The socket carries the new records and the installation's events under a new protocol number, with its reason in the comment. Check: `sluice exec main -- moon run command:test-files -- the_hello_names_protocol`

## 3. The run in the core

- [x] 3.1 The module `runs` records a begin, goes on only where it counts, and applies the head as it reads it then. Check: `sluice exec main -- moon run core:test-files -- a_run_whose_begin_does_not_count_changes_nothing`
- [x] 3.2 Each way out records one end, and an end that the store does not take undoes nothing. Check: `sluice exec main -- moon run core:test-files -- each_way_out_of_a_run_records_one_end`
- [x] 3.3 A host's apply asks the rule, writes its start and goes on once it is taken; with no cloud it writes a lapse that is due first. Check: `sluice exec main -- moon run core:test-files -- a_hosts_apply_writes_the_start_that_the_rule_makes`
- [x] 3.4 The question comes before the start, and a move after the yes asks again. Check: `sluice exec main -- moon run core:test-files -- a_no_writes_no_event`
- [x] 3.5 An installation that runs its version is kept up to date with no run. Check: `sluice exec main -- moon run core:test-files -- an_installation_that_runs_its_version_starts_no_run`
- [x] 3.6 The apply group of the conformance suite holds an apply that can't read its key to a begin and an end `unreadable` and no report, and a start that does not count to no call. Check: `sluice exec main -- moon run conformance:test-files -- the_core_applies_over_the_fakes`

## 4. The hour

- [x] 4.1 A host's run ends its adapter's program and what that started one hour after its begin, by a clock that counts sleep, which the test gives. Check: `sluice exec main -- moon run command:test-files -- a_run_ends_its_programs_an_hour_after_its_begin`

## 5. The commands

- [x] 5.1 `timber apply --start`, the answer's `start` and `run`, the line `nothing:`, and a job with no start; the self-hosting guide and the skills `using-timber` and `setting-up-timber` say so. Check: `sluice exec main -- moon run command:test-files -- an_apply_in_a_job_with_no_start_applies_nothing`
- [x] 5.2 `timber apply --again`, with its help and its part of the guide. Check: `sluice exec main -- moon run command:test-files -- again_asks_once_more_after_a_refusal`
- [x] 5.3 `timber status` shows each installation's newest start and what it waits for, as text and JSON, with its part of the guide. Check: `sluice exec main -- moon run command:test-files -- the_status_shows_an_installations_newest_start`

## 6. The workflow

- [x] 6.1 `timber init actions` writes the input `start` and `timeout-minutes: 60`; this repository's `timber.yml` holds both, and the guide shows them. Check: `sluice exec main -- moon run command:test-files -- the_workflow_takes_the_dispatchs_start`

## 7. What each answer says

- [x] 7.1 At a terminal a given start is asked about before its begin, and a no leaves no begin and no end. Check: `sluice exec main -- moon run core:test-files -- a_no_to_a_given_start_writes_no_begin`
- [x] 7.2 `timber status` takes what a stopped deploy waits for from the rule's answer, a try that is due now among them. Check: `sluice exec main -- moon run core:test-files -- the_status_asks_the_rule_what_a_stopped_deploy_waits_for`
- [x] 7.3 `timber status` shows the newest start of an installation that follows a pattern, with its channel, and the guide says so. Check: `sluice exec main -- moon run core:test-files -- the_status_shows_the_newest_start_of_an_installation_that_follows_a_pattern`
- [x] 7.4 A program that the hour ends beside the target's apply gives an end that names the hour. Check: `sluice exec main -- moon run core:test-files -- a_program_that_the_hour_ends_beside_the_apply_is_told_of_by_the_hour`
- [x] 7.5 An answer after the start names the start, and the run where its begin was written, an error among them. Check: `sluice exec main -- moon run command:test-files -- an_apply_that_fails_after_its_start_names_it`

## 8. What a deploy may rely on

- [x] 8.1 One run of an installation goes on, whichever branch's policy it runs by, and a later begin ends itself. Check: `sluice exec main -- moon run core:test-files -- a_run_by_another_branchs_policy_holds_the_installation`
- [x] 8.2 An installation is kept up to date only while no run of it goes on. Check: `sluice exec main -- moon run core:test-files -- an_installation_is_not_kept_up_to_date_beside_a_run`
- [x] 8.3 A run's end is written until the store holds it, and never twice. Check: `sluice exec main -- moon run core:test-files -- an_end_that_could_not_be_written_is_written_again`
- [x] 8.4 An end that waits for the cloud is said. Check: `sluice exec main -- moon run core:test-files -- an_end_that_waits_for_the_cloud_is_said`
- [x] 8.5 The programs of a run end with timber. Check: `sluice exec main -- moon run command:test-files -- a_program_ends_with_the_timber_that_started_it`
- [x] 8.6 The drive store answers the events under each name of the repository. Check: `sluice exec main -- moon run command:test-files -- the_events_of_a_renamed_repository_are_read_across_its_names`
- [x] 8.7 An apply hands the names on, and the rule reads the events as one repository's. Check: `sluice exec main -- moon run core:test-files -- a_renamed_repository_goes_on_deploying`
- [x] 8.8 The exit of an apply that applies nothing says whether the version is there, and the guide and the skills say so. Check: `sluice exec main -- moon run core:test-files -- an_apply_that_applies_nothing_says_what_the_installation_waits_for`
- [x] 8.9 `--again` puts the channel's version there after a converged end, and a target that runs another version is answered with that command. Check: `sluice exec main -- moon run core:test-files -- an_installation_that_runs_its_version_starts_no_run`
- [x] 8.10 A launch waits for its start. Check: `sluice exec main -- moon run core:test-files -- a_launch_waits_for_its_start`
- [x] 8.11 The wait of 30 seconds for the cloud is held by a test. Check: `sluice exec main -- moon run core:test-files -- a_host_waits_for_the_cloud_to_take_its_start`
- [x] 8.12 No end holds a word of the target's program, also with no key named. Check: `sluice exec main -- moon run core:test-files -- each_way_out_of_a_run_records_one_end`
- [x] 8.13 A begin that comes after its start's lapse is answered by the rule, as one before a begin is. Check: `sluice exec main -- moon run core:test-files -- a_begin_after_its_starts_lapse_says_what_the_installation_waits_for`
- [x] 8.14 A run's program that has a limit ends with timber too. Check: `sluice exec main -- moon run command:test-files -- each_program_of_a_run_ends_with_a_timber_that_is_killed`
- [x] 8.15 In a run the registry's credential helper is started by timber itself, so it ends with timber. Check: `sluice exec main -- moon run command:test-files -- a_credential_helper_of_a_run_is_started_by_timber_itself`
- [x] 8.16 An end that is found at a second look, on this computer's copy alone, is said to wait for the cloud. Check: `sluice exec main -- moon run core:test-files -- an_end_found_at_a_second_look_is_said_to_wait_for_the_cloud`
- [x] 8.17 The bolt's `Governed` decides what a run by another branch may reach, and a preview goes to the target that the default branch's policy names. Check: `sluice exec main -- moon run core:test-files -- a_bolts_run_goes_to_the_target_that_mains_policy_names`
- [x] 8.18 The rule counts no ask where no start is held. Check: `sluice exec main -- moon run starts:test-files -- an_ask_counts_for_nothing_where_no_start_is_held`
- [x] 8.19 `--again` is refused, says what to do and records nothing where no start is held, under a pattern too. Check: `sluice exec main -- moon run core:test-files -- with_no_start_held_is_refused`
- [x] 8.20 An end that is tried again says what is live and what Ctrl-C leaves, and the guide says so. Check: `sluice exec main -- moon run command:test-files -- an_end_that_is_tried_again_says_what_is_live_and_what_ctrl_c_leaves`
- [x] 8.21 A run that was left open says until when it holds the installation. Check: `sluice exec main -- moon run core:test-files -- a_run_left_open_says_until_when_it_holds_the_installation`
- [x] 8.22 In a CI job an end that the cloud did not take is said not to be recorded. Check: `sluice exec main -- moon run command:test-files -- an_end_that_the_cloud_did_not_take_is_not_recorded_in_a_job`
- [x] 8.23 The Migration Plan names each part that moves, in its order, and each exit that changes, and the change's specs hold. Check: `sluice exec main -- moon run root:changes`
- [x] 8.24 The core's own git in a run ends at the run's hour, with what it started. Check: `sluice exec main -- moon run command:test-files -- the_cores_git_ends_an_hour_after_the_begin_of_its_run`
- [x] 8.25 The core's own git in a run ends with timber, with what it started. Check: `sluice exec main -- moon run command:test-files -- each_program_of_a_run_ends_with_a_timber_that_is_killed`
- [x] 8.26 The binding has the core's own git started as each other program is. Check: `sluice exec main -- moon run command:test-files -- a_binding_starts_the_cores_git_as_each_other_program`
- [x] 8.27 A read of a run that the hour ended gives an end that names the hour, the repository's roots among them. Check: `sluice exec main -- moon run core:test-files -- a_git_that_the_hour_ends_is_told_of_by_the_hour`
