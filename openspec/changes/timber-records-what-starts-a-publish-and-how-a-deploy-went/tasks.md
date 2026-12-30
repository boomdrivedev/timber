# Tasks

Built once the crate `timber-starts` and the pin of the published set are on
`bolt/timber-next`.

## 1. What this change stands on

- [ ] 1.1 `timber-core` depends on `timber-starts`, and a test hands the crate a start, a begin, an end, a lapse and an ask of the pinned set's types. Check: `sluice exec main -- moon run core:test-files -- the_rule_takes_each_event_of_a_run`
- [ ] 1.2 Hold this change's specs to the published forms, to the crate's `next` and `counts`, and to what `timber-has-the-kinds-publish-and-apply` says of an answer's `start`, and mend them where they differ. Check: `sluice exec main -- moon run root:changes`

## 2. The seam and the drive store

- [ ] 2.1 The drive store's seam records a start, a begin, an end, a lapse and an ask, each held or waiting, and answers one installation's events; the fake keeps them, with another writer's event placed by a test; the drive store's group holds both. Check: `sluice exec main -- moon run conformance:test-files -- the_fake_drive_store_keeps_the_drive_stores_contract`
- [ ] 2.2 The live store writes the five events and keeps the table `starts`. Check: `sluice exec main -- moon run command:test-files -- the_table_of_starts_keeps_each_of_the_five_events`
- [ ] 2.3 A report and its run's end, and a refusal and its run's end, are each one commit. Check: `sluice exec main -- moon run command:test-files -- a_report_and_its_end_are_one_commit`
- [ ] 2.4 The socket carries the new records and the installation's events under a new protocol number, with its reason in the comment. Check: `sluice exec main -- moon run command:test-files -- the_hello_names_protocol`

## 3. The run in the core

- [ ] 3.1 The module `runs` records a begin, goes on only where it counts, and applies the head as it reads it then. Check: `sluice exec main -- moon run core:test-files -- a_run_whose_begin_does_not_count_changes_nothing`
- [ ] 3.2 Each way out records one end, and an end that the store does not take undoes nothing. Check: `sluice exec main -- moon run core:test-files -- each_way_out_of_a_run_records_one_end`
- [ ] 3.3 A host's apply asks the rule, writes its start and goes on once it is taken; with no cloud it writes a lapse that is due first. Check: `sluice exec main -- moon run core:test-files -- a_hosts_apply_writes_the_start_that_the_rule_makes`
- [ ] 3.4 The question comes before the start, and a move after the yes asks again. Check: `sluice exec main -- moon run core:test-files -- a_no_writes_no_event`
- [ ] 3.5 An installation that runs its version is kept up to date with no run. Check: `sluice exec main -- moon run core:test-files -- an_installation_that_runs_its_version_starts_no_run`
- [ ] 3.6 The apply group of the conformance suite holds an apply that can't read its key to a begin and an end `unreadable` and no report, and a start that does not count to no call. Check: `sluice exec main -- moon run conformance:test-files -- the_core_applies_over_the_fakes`

## 4. The hour

- [ ] 4.1 A host's run ends its adapter's program and what that started one hour after its begin, by a clock that counts sleep, which the test gives. Check: `sluice exec main -- moon run command:test-files -- a_run_ends_its_programs_an_hour_after_its_begin`

## 5. The commands

- [ ] 5.1 `timber apply --start`, the answer's `start` and `run`, the line `nothing:` with exit 0, and a job with no start; the self-hosting guide and the skills `using-timber` and `setting-up-timber` say so. Check: `sluice exec main -- moon run command:test-files -- an_apply_in_a_job_with_no_start_applies_nothing`
- [ ] 5.2 `timber apply --again`, with its help and its part of the guide. Check: `sluice exec main -- moon run command:test-files -- again_asks_once_more_after_a_refusal`
- [ ] 5.3 `timber status` shows each installation's newest start and what it waits for, as text and JSON, with its part of the guide. Check: `sluice exec main -- moon run command:test-files -- the_status_shows_an_installations_newest_start`

## 6. The workflow

- [ ] 6.1 `timber init actions` writes the input `start` and `timeout-minutes: 60`; this repository's `timber.yml` holds both, and the guide shows them. Check: `sluice exec main -- moon run command:test-files -- the_workflow_takes_the_dispatchs_start`
