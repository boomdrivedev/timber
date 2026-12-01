# Verify: timbers-specs-meet-its-accepted-claims

Verified on 2026-11-30 against `change/timbers-specs-meet-its-accepted-claims`
at `87fc17b9`. The change is **not archived**. The whole checks fail:
`check-fast` fails on `cli:test`.

## The whole checks

Each layer ran once, as CLAUDE.md names it, inside `devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-fast` | `devenv shell -- moon run ':#check-fast'` | **fails**, exit 1, on `cli:test` |
| `check-tools` | `devenv shell -- moon run ':#check-tools'` | passes, exit 0 (`cli:tools`, every test result ok) |

`cli:test` failed in the `end_to_end` test binary (89 passed, 1
failed) with these words:

```
---- serve::a_served_layout_is_handed_the_base_of_the_address_the_process_is_bound_at stdout ----

thread 'serve::a_served_layout_is_handed_the_base_of_the_address_the_process_is_bound_at' (1262277229) panicked at crates/timber/tests/end_to_end/serve.rs:501:39:
the process answers: Unreadable(Unreadable { source: Source { seam: Host, profile: "serve at http://127.0.0.1:23166" }, what: "the serving process at http://127.0.0.1:23166, which was started and did not answer in 5 seconds", said: None })

error: test failed, to rerun pass `-p timber --test end_to_end`
```

The panic is `serving_with`'s `find_or_start(...).expect("the process
answers")`. The serving thread did not answer within `find_or_start`'s
5 seconds. The run held every crate's cargo tasks at once on one host,
and they waited on cargo's lock on the build directory. No file on
this branch changes the serve command
(`crates/timber/src/commands/serve/`) or its test
(`crates/timber/tests/end_to_end/serve.rs`).

After `cli:test` failed, moon cancelled the tasks that had not
finished. Thus this run gives no outcome for `seams:lint`, `core:lint`
and `conformance:lint`. Every other `check-fast` task finished and
passed: `root:format`, `root:changes` ("1 open, each valid under
openspec validate --strict and archiving to specs that are" valid),
`root:specs` (52 passed, 0 failed), `root:changes-cases`,
`root:toolchain`, `root:versions`, `root:release`, `root:targets`,
`root:targets-cases`, `root:hooks`, `root:compile-server`,
`root:marketplace`, `root:next-version`, `root:lint-*`, `seams:test`
(103), `seams:typecheck`, `core:test` (24 and 518), `core:typecheck`,
`fakes:test` (106), `fakes:typecheck`, `fakes:lint`,
`conformance:test`, `conformance:typecheck`, `conformance:coverage`,
`cli:typecheck`, `cli:lint`, `site:build`, and the `nix` and plugin
tasks. `cli:test`'s other binaries passed (957 passed, 1 ignored).

## OpenSpec

- `openspec instructions apply --change timbers-specs-meet-its-accepted-claims --json`:
  `state: all_done`, 31 of 31 tasks done.
- `openspec validate timbers-specs-meet-its-accepted-claims --strict`:
  "Change 'timbers-specs-meet-its-accepted-claims' is valid", exit 0.
- `root:changes` passes, so each spec that the archive writes passes
  `openspec validate --strict`. The three requirements that task 5.1
  shortens keep their clauses and the claims they cite: command-line
  "Push takes a landed revision", and seam-contracts "One interface per
  seam" and "The build's contract".

## The work against the specs

Each scenario of the delta specs has a test or a check that holds it.
Each test named here passed in this run's `check-fast`:

- **command-line.** `the_binary_names_its_revision_and_its_build` and
  `a_signer_no_bound_profile_reads_makes_verify_unreadable`
  (`crates/timber/tests/end_to_end/cli.rs`).
  `push_with_one_archive_missing_prints_one_written_and_one_absent_and_exits_0`
  and `a_push_in_a_checkout_whose_run_left_nothing_writes_nothing_and_exits_0`
  (`crates/timber/src/commands/command_line.rs`). `VERSION_LINE` in
  `crates/timber/src/lib.rs` is `revision <revision>, built by <build>`.
- **release-version.** `.github/workflows/ci.yml` holds the build job
  and the binaries job to `timber revision …, built by `.
  `check-release.sh` names both, and `root:release` passed.
- **seam-contracts.** The `reads` operation is in `Signer`
  (`crates/timber-seams/src/signer.rs`). The tests are
  `declarations_round_trip_through_json`,
  `a_listing_no_bound_signer_profile_reads_is_unreadable`,
  `a_listing_one_of_two_bound_profiles_reads_is_told` and
  `each_output_is_handed_with_its_task`. The conformance signer group has
  "a listing of the profile's form" and "a listing of no profile's form".
- **host-key-signer.** `a_host_key_listed_is_read_by_every_kind_and_reads_no_file`,
  `a_listed_key_with_a_broken_body_is_read_and_verify_names_it` and
  `listings_of_no_ssh_key_type_are_not_read`.
- **key-service-signer.** `a_key_arn_listed_is_read_and_reaches_no_service`,
  `a_broken_key_arn_is_read_and_verify_names_it` and
  `listings_that_are_no_kms_key_arn_are_not_read`.
- **seam-fakes.** `a_listing_the_test_named_is_not_read`,
  `declarations_set_for_one_revision` and `declarations_made_to_fail`.
- **policy-file.** The five scenarios are in
  `crates/timber/src/profiles/policy/file/tests.rs`, from
  `two_components_and_a_task_are_answered_as_written` to
  `two_components_with_one_prefix_are_refused_naming_both`. The
  conformance policy group has the three declarations scenarios.
- **landed-policy.** `the_policys_declarations_are_used_over_the_historys_file`,
  `the_declarations_are_asked_only_at_a_landed_revision`,
  `declarations_that_cannot_be_read_are_the_whole_answer` and
  `the_core_names_no_policy_file` (`crates/timber-core/tests/core/publish.rs`).
  No file under `crates/timber-core/src` names the policy file.
- **moon-build.** `the_moon_build_names_no_policy_file` and
  `ensure_runs_the_task_it_is_handed_not_the_files`. The policy file is
  named only in that test module's source scan.
- **cache-push.** `a_checkout_that_ran_nothing_pushes_nothing` and
  `a_build_the_checkouts_run_did_not_leave_is_absent_naming_the_checkout`
  (`crates/timber-core/tests/core/push.rs`). In the tools layer, which
  passed, `push_after_landing`, `laptop` and `landings_end_to_end` push
  from the candidate's place.

The two decisions that the tasks propose are in Boom as proposed, and
no version of either is accepted:
`a-signer-profile-says-which-listings-are-of-its-form@8bc8e535ebd4` and
`the-push-after-a-landing-runs-in-the-checkout-that-ran-its-checks@bb3d2eac4e48`.

## What fails

The work holds every scenario, and OpenSpec's checks pass. The whole
checks fail. `check-fast` fails on `cli:test`:
`serve::a_served_layout_is_handed_the_base_of_the_address_the_process_is_bound_at`
panicked at `crates/timber/tests/end_to_end/serve.rs:501:39`, because
"the serving process at http://127.0.0.1:23166, which was started
and did not answer in 5 seconds". The branch does not change that test or
the serve command. Either the test fails on main too when the whole
layer runs, or this branch makes the serving process slow to answer.
The code stage must find which, and make `check-fast` pass. Then the
whole checks must run again, because this run gives no outcome for
`seams:lint`, `core:lint` and `conformance:lint`.
