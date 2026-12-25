# Tasks

Each `moon run` check runs as `sluice exec main -- <command>`, one at a time,
and waits while `uptime` shows a load above 45. End only a process that you
started, by its process ID. `git` runs as written. A `test-files` task is `cargo test` narrowed to the tests named
after `--`. Where a change to `Seams` or to a function breaks the build of
another crate, the task that makes it mends each caller.

## 1. Record the sentences

- [x] 1.1 In the tests of `crates/timber-command/src/commands/check.rs`, add tests named `refusal_words_no_store_in_a_job` and `refusal_words_no_store_on_a_host`, which hold the whole sentence as a literal, from `timber check` and from `timber apply` over the same policy, for the two "No store" scenarios of `installation-apply`. Change no other code. Check: `moon run command:test-files -- --lib refusal_words_no_store` passes, two tests run.
- [x] 1.2 There too, add `refusal_words_address_none_kept_in_a_job`, `refusal_words_address_another_kept_in_a_job` and `refusal_words_address_none_kept_on_a_host` for the three "kept" scenarios of `installation-apply`, over a version published and moved to `beta` as the helper `applied` makes one, the helper taking what the test sets of the credentials and the kept address. Check: `moon run command:test-files -- --lib refusal_words_address` passes, three tests run.
- [x] 1.3 There too, add `refusal_words_one_joined_name_in_jobs`, from `timber init`, `timber init actions` and `timber check`, and `refusal_words_one_joined_name_on_hosts`, from `timber init`, for the two scenarios of `installation-setup`. Commit 1.1 to 1.3 before any other code changes, with the subject `test(command): record the words of the refusals of a key's place`. Check: `moon run command:test-files -- --lib refusal_words_one_joined_name` passes, two tests run.

## 2. The words come from the GitHub profile

- [x] 2.1 Add `CiWords` of design decision 1 to `crates/timber-seams/src/bind.rs`, exported as `Seams` is, and `Seams::ci`, their docs naming no service. Add `WORDS` to `crates/timber-command/src/profiles/workflow/github/mod.rs`, its docs citing the claims that bind the words, and bind it in `crates/timber-command/src/bindings/mod.rs`. Add `CI_WORDS` of design decision 6 to `timber-fakes` and bind it in `Fakes::seams`, with the test `the_ci_words_are_of_no_real_service` for the scenario "The fakes bound". Check: `moon run fakes:test-files -- the_ci_words_are_of_no_real_service` passes.
- [x] 2.2 In `crates/timber-command/src/bindings/tests.rs`, add `an_apply_and_an_init_are_given_githubs_words` for the scenario "A host's binding". Check: `moon run command:test-files -- --lib an_apply_and_an_init_are_given_githubs_words` passes.
- [x] 2.3 In `crates/timber-core/src/place.rs`, take and choose the words by design decisions 1 and 2 in `no_store`, `checked` and `one_of_each_joined_name`, and remove `IN_A_JOB`. Hand them through in `reading.rs`, `actions.rs`, `setup.rs` and `apply.rs`, in `commands/check.rs` and in the profile's `written_from`, and mend each caller in the tests. In the helper `over` of `commands/check.rs`'s tests, set `seams.ci` to the profile's `WORDS`, and change no literal of group 1. Checks: `moon run command:test-files -- --lib refusal_words` passes, seven tests run, and `git diff <the commit of 1.3> -- crates/timber-command/src/commands/check.rs` shows no changed line in a `refusal_words` test.
- [x] 2.4 In `crates/timber-core/tests/core/apply.rs`, have `another_address_is_refused_naming_both_and_the_setup`, `none_kept_is_refused_naming_where_to_run_the_setup` and `a_policy_that_names_no_store_is_refused_naming_the_table_and_the_setup` run the installation by the CI service `builds` where they run it by `github-actions`, look for the fakes' words, and hold that no refusal there says `GitHub`. Add `another_ci_service_is_refused_in_a_hosts_words` for the scenario "A service with no words". Checks: `moon run core:test-files -- --test core is_refused_naming` passes, the three among the tests run, and `moon run core:test-files -- --test core another_ci_service_is_refused_in_a_hosts_words` passes.
- [x] 2.5 Have the same held of the joined name, in `two_names_that_join_alike_are_refused_whatever_runs_them` of `crates/timber-core/tests/core/setup.rs` and `actions_two_installations_of_one_name` of `tests/core/actions.rs`. Checks: `moon run core:test-files -- --test core two_names_that_join_alike` and `moon run core:test-files -- --test core actions_two_installations_of_one_name` each pass.

- [ ] 2.6 In the profile's `written_from`, filter by design decision 5, and add `actions_another_ci_services_installation_stops_nothing` to `profiles/workflow/github/tests.rs` for the scenario of `actions-workflow`. Check: `moon run command:test-files -- --lib profiles::workflow::github` passes, no snapshot changed.

## 3. The core's files name no GitHub

- [ ] 3.1 Rewrite the comments of `place.rs`, `setup.rs` and `apply.rs` of `crates/timber-core/src/` by design decision 3, each citation kept whole on one line. Add `the_core_names_no_github_but_in_a_cited_rules_name` to `crates/timber-core/tests/core/setup.rs`, which reads the five files with `include_str!` and takes out the two names alone. Check: `moon run core:test-files -- --test core the_core_names_no_github_but_in_a_cited_rules_name` passes.
