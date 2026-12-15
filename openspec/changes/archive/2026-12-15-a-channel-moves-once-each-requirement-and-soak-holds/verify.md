# Verify: a-channel-moves-once-each-requirement-and-soak-holds

Verified on `change/a-channel-moves-once-each-requirement-and-soak-holds`
at `6a93a0cc`, against `bolt/a-channel-moves-when-its-requirements-hold`.

## Outcome

The work holds, and the change is archived. The checks pass, every task
is done, the change validates strictly, and every requirement and
scenario of its delta specs is met by the code, with a test that holds
each scenario's THEN, directly or through the code path it names.

## The checks

`sluice exec bolt/a-channel-moves-when-its-requirements-hold`, run once
with no command, ran the checks that the head touches since `ddc214f`:
`root:format`, `root:lint-cargo-deny`, `nix:typecheck`,
`cli:schema-generated`, and the lint and typecheck of `seams`, `fakes`,
`core`, `verify`, `conformance` and `cli`. **Passed: 16 tasks (2
replayed), exit 0.** The results are recorded under their keys for
`6a93a0c`.

## OpenSpec

- `openspec instructions apply --change a-channel-moves-once-each-requirement-and-soak-holds --json`:
  state `all_done`, 29 of 29 tasks done.
- `openspec validate a-channel-moves-once-each-requirement-and-soak-holds --strict`:
  `Change 'a-channel-moves-once-each-requirement-and-soak-holds' is valid`.
- Tasks 6.1 and 6.2: `boom show timber-follow-moves-each-auto-channel-bound-to-another-once-every-requirement-holds`
  answers the decision proposed, newest `23eae858d640`, amending
  `40fa4f9fda17`. Its sources are the four claims that task 6.1 names,
  and its considered options include the paths not taken that task 6.2
  names (options 14 and 15).

## The soak on a move on reports, as of the source, and in a refusal

The verify at `b440040d` found three requirements unmet. Each is met at
`6a93a0cc`:

- **A move on reports judges a soak on a move forward alone**
  (policy-moves; move-checks, "A soak holds once its installation ran
  the version, or a later one, for its soak time"). `check::back`
  (`crates/timber-core/src/check.rs:256`) is the one reading of a move
  back, which `soak.rs` reads too. `check::for_cause` (`check.rs:272`)
  removes a soak's soak time only where the cause is reports and the
  move is back. The policy's move passes it from where the channel is
  (`promotion.rs:878`), and an apply from the head's promotion
  (`apply.rs:404`). So `Wants::of_installation` sees the soak on a move
  forward, and the channel waits. Test:
  `a_canary_on_reports_waits_on_a_soak_of_its_own_and_follows_back_at_once`
  (`tests/core/follow.rs`) holds both scenarios: `eu` waits naming
  `0.2.0` and the soak after ten minutes, with nothing signed, appended
  or recorded; it moves after three hours; and it follows `us` back to
  `0.1.0` at once, its cause `us`'s report.
- **The policy's move judges a soak on what the drive store's source
  holds** (move-checks). Where `acted`, `soak::judged`
  (`crates/timber-core/src/soak.rs:112-133`) answers unreadable naming
  the drive store and the refusals where `DriveStore::read` answers
  `Read::Kept`, and naming the chain of the followed channel where the
  chain answers `Read::Kept`. Any other check judges as before. Test:
  `the_policys_move_on_a_chain_or_refusals_as_last_read_is_unreadable_naming_them`
  (`tests/core/soak.rs`), over a drive store that answers each as last
  read. The unreadable soak goes up through `found` and `prepare` with
  `?`, so the channel does not move.
- **A soak found wanting says how long it ran, in a refusal's
  machine-readable form** (move-checks; seam-contracts, "The refusals a
  promotion gives"). `Why::Wanting` (`crates/timber-seams/src/error.rs:368`)
  carries `suite`, `soak_time` and `ran`, each left out of its JSON
  where none. `check::refused` (`check.rs:133`) fills them from the
  requirement and from `WhyWanting::Soaking`. The words name a soak's
  soak time and its time run, or that no report started it. Tests:
  `a_soak_refused_at_an_apply_names_its_soak_time_and_the_time_it_ran`
  (`tests/core/check.rs:1772`), and the property test
  `every_record_and_answer_of_the_drive_store_reads_back_from_its_json`.
  That property test generates a soak's refusal with and without `ran`,
  and holds each key present only where it names one. The drive store's
  events do not change: a refusal is recorded by its words.

These are met too:

- **conformance-suite.** "A test of another suite or on another
  installation" and "A move back ends a soak"
  (`crates/timber-conformance/src/core/check.rs`). "stable waits" holds
  that nothing is signed. "A version older than stable's head"
  (`crates/timber-conformance/src/core/follow.rs`) holds that `stable`
  is there already, with nothing signed, appended or recorded.
- **move-checks, "A version staging never ran".**
  `a_version_staging_never_ran_is_refused_naming_staging_and_no_start`.
- **move-checks, "A move's signer is one the channel's policy names for
  its kind".** The requirement now says "where it moves on them", which
  is `moves_on_requirements()`, as `signers_for` fits it.
- **channel-movement, "The policy of a channel an after makes that
  soaks".** A test in `policy/file/tests.rs` holds `eu`'s soak of `us`
  for `1h` and its promoters. The property test of the channels an
  installation makes generates a `soak_time`.
- **command-line.** `timber follow --help` says both moves, held by
  `follows_help_says_it_moves_on_the_reports_and_on_the_requirements`.

## Requirements and scenarios

Each scenario was traced to the code that does it and the test that
asserts its THEN.

| Spec | What holds it |
|---|---|
| policy-file | `policy/file/mod.rs`: an entry's `suite`, `installation` and `soak_time`, and the installation's `require` and `soak_time`, carried on `Made`. Tests in `tests.rs` for each new scenario, the eleven new `wrong/` snapshots, conformance `stables_suite_and_soak` and `a_canarys_soak`, and `end_to_end/policy_file.rs`'s `soaking`. |
| channel-movement | `mod.rs` puts the installation's `require` first, then the line's, then the reports, with the soak time. Tests: `a_channel_an_after_makes_requires_a_report_of_each_installation_in_order`, `a_made_channel_takes_its_installations_policy`, `eu_waits_for_the_smoke_check_on_us_and_soaks_on_us`, `a_canarys_second_installation_is_read`, and the test of `eu` soaking on `us` for `1h`. |
| seam-contracts | `SoakTime`, `Suite`, `TestResult`, `Cause::Requirements`, `Waits` and `Why::Wanting`'s suite, soak time and time run, each read back from its JSON. Tests: `the_policys_move_on_requirements_reads_back_naming_ci_and_each_claim`, `a_passed_test_reads_back_and_passed`, `a_test_that_warned_or_failed_did_not_pass`, `a_body_of_another_form_reads_as_no_tests`, `a_wait_reads_back_naming_its_version_its_soak_and_the_time_it_ran`, and the property tests. |
| move-checks | `check.rs` counts a test only where it passed, of its suite and on its installation. `soak.rs` is timber's one reading of a soak, reading its reports, refusals and chain from the source on the policy's move. `Asked.at` is set at each caller. `check::refused` names a soak's soak time and time run. Tests in `tests/core/check.rs` and `tests/core/soak.rs`. |
| policy-moves | `after.rs`'s `on_requirements` and `After::Waits`, and `check::for_cause` with `check::back`. Tests in `tests/core/follow.rs`: stable one soak behind beta, Thursday's run, a version older than stable's head, a manual channel, stable waiting on a soak and on a review, eu on us's soak and smoke check, a channel that soaks being no move on reports, two installations that disagree each soaked, eu back with us, a canary on reports waiting on a soak of its own and following back at once, and stable's cause. |
| conformance-suite | `seams/policy.rs`'s `stables_suite_and_soak` and `a_canarys_soak`. In `core/check.rs`: `a_failed_test`, `a_soak_across_three_versions`, `a_failed_apply_ends_a_soak`, `an_applys_check_as_of_the_moves_moment`, `a_test_of_another_suite_or_on_another_installation` and `a_move_back_ends_a_soak`. In `core/follow.rs`: `stable_one_soak_behind_beta`, `stable_waits`, `a_version_older_than_stables_head` and `eu_after_uss_soak`. |
| command-line | `commands/follow.rs` prints `<channel> waits for <version> (<index>): <requirement>`, and a wait exits 0. `commands/policy.rs` words each requirement. `timber follow --help` says both moves. Tests in `command_line.rs`. |

## Smaller findings

None of these is an unmet requirement. Each can wait for a later change.

- **move-checks, "A soak refused at an apply".** The test judges the
  check as of the moment the move names. It does not drive `apply`. The
  apply refuses through the same `judge(...)?.counted()?`
  (`apply.rs:399-409`) before it asks the target anything, and the
  conformance scenario `a_wanting_claim_stops_the_apply` holds that a
  wanting claim asks the target nothing.
- **move-checks, "The policy's move on a chain as last read" and "on
  refusals as last read".** The test holds the soak unreadable at
  `soak::judged`. It does not run `timber follow`. The policy's move
  takes the error up with `?`, as it does for reports as last read.
- **seam-contracts, "A soak's refusal read back".** No seam test reads
  back that exact refusal. The property test and the core test above
  hold its keys, its words and its round trip.
- **seam-contracts.** `SoakTime::parse` refuses text in the form whose
  seconds overflow `u64`, such as `99999999999999999999d`. Its
  documentation says this is on purpose.
- **`soak.rs`'s module documentation.** The paragraph on the source is
  between items 2 and 3 of the numbered list, so rustdoc starts a new
  list at item 3.

Scenarios that were in the main specs before this change and have no
test of their exact input: "A target whose profile names no table", "A
channel the file does not give" and "A workflow named beside the
installation's words" (policy-file); "A channel named to follow", "A
version never published", "No channel takes the prerelease" and "Two
channels follow a release" (command-line). The code handles each of
them.
