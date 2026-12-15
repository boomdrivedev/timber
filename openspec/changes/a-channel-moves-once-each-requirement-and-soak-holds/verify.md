# Verify: a-channel-moves-once-each-requirement-and-soak-holds

Verified on `change/a-channel-moves-once-each-requirement-and-soak-holds`
at `b440040d`, against `bolt/a-channel-moves-when-its-requirements-hold`.

## Outcome

The work falls short, so the change is not archived. The checks pass,
every task is done, and the change validates strictly. Every scenario
that the change adds or rewords has a test that holds it. But three
requirements of the delta specs are not met by the code, each in a case
that no scenario names. The work goes back to the apply stage with the
findings below.

## The checks

`sluice exec bolt/a-channel-moves-when-its-requirements-hold`, run once
with no command, ran the checks that the head touches since `ddc214f`:
`root:format`, `root:lint-cargo-deny`, `nix:typecheck`,
`cli:schema-generated`, and the lint and typecheck of `seams`, `fakes`,
`core`, `verify`, `conformance` and `cli`. **Passed: 16 tasks, exit 0.**
The results are recorded under their keys for `b440040`.

## OpenSpec

- `openspec instructions apply --change a-channel-moves-once-each-requirement-and-soak-holds --json`:
  state `all_done`, 20 of 20 tasks done.
- `openspec validate a-channel-moves-once-each-requirement-and-soak-holds --strict`:
  `Change 'a-channel-moves-once-each-requirement-and-soak-holds' is valid`.
- Task 6.1: `boom show timber-follow-moves-each-auto-channel-bound-to-another-once-every-requirement-holds`
  answers the decision proposed, at `40fa4f9fda17`. Its sources are the
  four claims that the task names.

## Findings: requirements that the code does not meet

### 1. A soak on the move on reports is judged as a plain report

The code: `check::for_cause` (`crates/timber-core/src/check.rs:251`)
removes the soak time from every required claim whenever the cause is
`Cause::Reports`. The policy's move on reports always has that cause
(`crates/timber-core/src/after.rs:803`, through
`crates/timber-core/src/promotion.rs:877`), and so does an apply's check
of that move (`crates/timber-core/src/apply.rs:404`). The removal is
right for a move back (policy-moves: "A channel that soaks still follows
its installations back", "since a soak gates only a move forward"). But
it is also made on the move forward of a channel that an `after` makes
with no `soak_time`.

The policy file reads a soak in such a channel's `require`. This can be
its installation's `require` or a line under the channel. For example,
`eu` comes after `us`, names no `soak_time`, and has
`require = [{ kind = "report", installation = "staging", soak_time = "2h", signers = [...] }]`.
Only an auto channel bound to no channel is refused
(`crates/timber/src/profiles/policy/file/mod.rs:1760`).

The result has two parts:

- If `staging`'s report is on the version's index, `eu` moves forward
  with no soak. This does not meet move-checks, "A soak holds once its
  installation ran the version, or a later one, for its soak time".
- If the report is missing, `Wants::of_installation`
  (`promotion.rs:712`) no longer sees a soak. So the version is refused
  and recorded, and the channel does not wait. This does not meet
  policy-moves, "A channel wanting a requirement waits": "On a publish
  or on reports, a version wanting a test naming an installation, or a
  soak, SHALL wait in the same way".

No test writes a soak into the `require` of a channel that moves on
reports. The soak time must be removed only on a move back. Or, if the
apply stage finds a reason, the policy file must refuse such a soak.
Then the spec must say so.

### 2. On the policy's move, a soak reads its ends as last read

Move-checks, "Each check judges a test and a soak as of the move's
moment", says: "The policy's move SHALL read them [reports, refusals and
promotions] from the drive store's source". `soak::judged`
(`crates/timber-core/src/soak.rs:92-131`) reads only the reports from
the source when `acted` (`acted_reports`).

- It reads the followed channel's chain (`drive_store.chain(follows)`)
  and ignores `Chain.read`. So a chain as last read is used to find the
  moves back, with no error.
- It reads `drive_store.refusals()`, whose seam reports no read state.
  So the policy's move cannot tell whether the failed applies came from
  the source.

Design 7 names only the reports. The spec names all three, and the spec
binds. The tests (`tests/core/check.rs:1648`, `tests/core/soak.rs:339`)
hold only the reports as last read.

### 3. A soak refused at an apply or a person's move has no soak time and no time run in its machine-readable form

Move-checks, "A soak found wanting says how long it ran", says it names
"its installation, its soak time, and the time the installation has run
the version … in its answer's words and its machine-readable form
alike". The wait (`Waits`, `crates/timber-seams/src/error.rs:641`)
carries both. But a soak found wanting at an apply or at a person's move
is answered through `check::refused` (`check.rs:132`). Its `Why::Wanting`
(`error.rs:362`) names `kind`, `check`, `installation` and `signers`,
with no soak time and no time run. These are only in the `said` words.
When a refusal is recorded, its `why` must still not change the drive
store's events (design 11). If the apply stage cannot meet this
requirement without such a change, it says so.

## Smaller findings

None of these is an unmet requirement on its own. The apply stage can
add them with the fixes above.

- **conformance-suite, "The checks over the fakes judge a test and a
  soak".** The requirement's text holds the check group to a test "of
  its suite and on its installation", and to a soak "ended … by a move
  back". No group scenario holds either. Only core tests hold them
  (`tests/core/check.rs:1468`, `tests/core/soak.rs:279`).
- **conformance-suite, "The policy's move on requirements over the
  fakes".** The requirement says "never to a version older than its
  head" and "nothing signed". The group's `stable_waits`
  (`crates/timber-conformance/src/core/follow.rs:823`) checks for no
  append and no record, but not for no sign. No group scenario holds a
  version older than the head. Core tests hold both
  (`tests/core/follow.rs:2233`, `:2266`).
- **move-checks, "A move's signer is one the channel's policy names for
  its kind".** The spec lets a cause of requirements count "where it is
  bound". `signers_for` (`check.rs:214`) fits it only where
  `moves_on_requirements()` holds, so it refuses a channel that an
  `after` makes with no `soak_time`. This is stricter than the spec's
  words but matches design 9. The spec's words can say
  `moves_on_requirements()`.
- **move-checks, "A version staging never ran".** The words say "no
  report started it". The requirement says "that it reported none since
  its last failed apply and last move back". No test asserts that the
  answer names `staging`.
- **channel-movement, "The policy of a channel an after makes that
  soaks".** No test asserts the promoters for an `eu` that soaks, and
  the property test generates no `soak_time`. The code gives the same
  promoters (`policy/file/mod.rs:2452`).
- **seam-contracts.** `SoakTime::parse` refuses text in the form whose
  seconds overflow `u64`, such as `99999999999999999999d`. Its
  documentation says this is on purpose.
- **command-line.** The help for `FollowArgs` (`commands/follow.rs:34-41`)
  describes only the move on reports, not the move on requirements.

## Requirements and scenarios

Each scenario was traced to the code that does it and the test that
asserts its THEN. Every scenario that this change adds or rewords is met.

| Spec | What holds it |
|---|---|
| policy-file | `policy/file/mod.rs`: an entry's `suite`, `installation` and `soak_time`, and the installation's `require` and `soak_time`, carried on `Made`. Tests in `tests.rs` for each new scenario (:2450 to :2726), the eleven new `wrong/` snapshots, conformance `stables_suite_and_soak` and `a_canarys_soak`, and `end_to_end/policy_file.rs`'s `soaking`. |
| channel-movement | `mod.rs:1690-1714` puts the installation's `require` first, then the line's, then the reports, with the soak time. Tests: `a_channel_an_after_makes_requires_a_report_of_each_installation_in_order`, `a_made_channel_takes_its_installations_policy`, `eu_waits_for_the_smoke_check_on_us_and_soaks_on_us` and `a_canarys_second_installation_is_read`. |
| seam-contracts | `SoakTime`, `Suite`, `TestResult`, `Cause::Requirements` and `Waits`, each read back from its JSON. Tests: `the_policys_move_on_requirements_reads_back_naming_ci_and_each_claim`, `a_passed_test_reads_back_and_passed`, `a_test_that_warned_or_failed_did_not_pass`, `a_body_of_another_form_reads_as_no_tests`, `a_wait_reads_back_naming_its_version_its_soak_and_the_time_it_ran`, and the property tests. |
| move-checks | `check.rs:954-977` counts a test only where it passed, of its suite and on its installation. `soak.rs` is timber's one reading of a soak. `Asked.at` is set at each caller. Tests in `tests/core/check.rs` (:1450, :1468, :1591, :1648, :1693) and `tests/core/soak.rs` (:206 to :339). Findings 2 and 3 are the parts not met. |
| policy-moves | `after.rs`'s `on_requirements` (:583-734) and `After::Waits`. Tests in `tests/core/follow.rs`: stable one soak behind beta, Thursday's run, a version older than stable's head, a manual channel, stable waiting on a soak and on a review, eu on us's soak and smoke check, a channel that soaks being no move on reports, two installations that disagree each soaked, eu back with us, and stable's cause. Finding 1 is the part not met. |
| conformance-suite | `seams/policy.rs`'s `stables_suite_and_soak` and `a_canarys_soak`. In `core/check.rs`: `a_failed_test`, `a_soak_across_three_versions`, `a_failed_apply_ends_a_soak` and `an_applys_check_as_of_the_moves_moment`. In `core/follow.rs`: `stable_one_soak_behind_beta`, `stable_waits` and `eu_after_uss_soak`. |
| command-line | `commands/follow.rs` prints `<channel> waits for <version> (<index>): <requirement>`, and a wait exits 0. `commands/policy.rs` words each requirement. Tests in `command_line.rs`: :1553, :1590, :1620, :3259 and :3326. |

Scenarios that were in the main specs before this change and have no
test of their exact input: "A target whose profile names no table", "A
channel the file does not give" and "A workflow named beside the
installation's words" (policy-file); "A channel named to follow", "A
version never published", "No channel takes the prerelease" and "Two
channels follow a release" (command-line). The code handles each of
them.
