# Verify: timbers-specs-meet-its-accepted-claims

Verified on 2026-11-30 against `change/timbers-specs-meet-its-accepted-claims`
at `e15a9b4f`. The change is **not archived**. The whole checks fail: the
specs that its archive writes fail `openspec validate --strict`.

## The whole checks

Each layer ran once, as CLAUDE.md names it, inside `devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-fast` | `devenv shell -- moon run ':#check-fast'` | **fails**, exit 1, on `root:changes` |
| `check-tools` | `devenv shell -- moon run ':#check-tools'` | passes, exit 0 (`cli:tools`, every test result ok) |

`root:changes` (`check-changes.sh`) failed with these words:

```
changes: timbers-specs-meet-its-accepted-claims would not archive cleanly: the spec command-line it writes fails openspec validate --strict:
  Specification 'command-line' has issues
  ⚠ [WARNING] requirements[7]: Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior.
changes: timbers-specs-meet-its-accepted-claims would not archive cleanly: the spec seam-contracts it writes fails openspec validate --strict:
  Specification 'seam-contracts' has issues
  ⚠ [WARNING] requirements[0]: Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior.
  ⚠ [WARNING] requirements[8]: Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior.
```

These are three requirements of the change's delta specs, each over
OpenSpec's 500 characters:

- `specs/command-line/spec.md`, MODIFIED "Push takes a landed revision"
  (requirements[7] of the archived `command-line`).
- `specs/seam-contracts/spec.md`, MODIFIED "One interface per seam"
  (requirements[0] of the archived `seam-contracts`).
- `specs/seam-contracts/spec.md`, MODIFIED "The build's contract"
  (requirements[8] of the archived `seam-contracts`).

The current specs under `openspec/specs/` pass (`root:specs`: 52 passed,
0 failed). An archive in a scratch copy of `openspec/` gave the same
three warnings and no other. Every other spec that the archive writes
passes `--strict`: cache-push, moon-build, landed-policy, policy-file,
seam-fakes, host-key-signer, key-service-signer and release-version.

After `root:changes` failed, moon cancelled the `check-fast` tasks that
were still waiting on cargo's lock. Thus this run gives no outcome for
these tasks: `seams`, `fakes`, `core`, `conformance` and `cli`'s `test`,
`lint` and `typecheck`, `conformance:coverage` and `site:build`. These
tasks finished and passed: `root:format`, `root:toolchain`,
`root:versions`, `root:release`, `root:targets`, `root:hooks`,
`root:specs`, `root:changes-cases`, `root:lint-*`, and the `nix` and
plugin tasks.

## OpenSpec

- `openspec instructions apply --change timbers-specs-meet-its-accepted-claims --json`:
  `state: all_done`, 30 of 30 tasks done.
- `openspec validate timbers-specs-meet-its-accepted-claims --strict`:
  "Change 'timbers-specs-meet-its-accepted-claims' is valid", exit 0.
  The change's own validation does not catch the three long
  requirements. Only the specs that its archive writes show them.

## The work against the specs

Each scenario of the delta specs has a test or a check that holds it:

- **command-line.** `the_binary_names_its_revision_and_its_build` and
  `a_signer_no_bound_profile_reads_makes_verify_unreadable`
  (`crates/timber/tests/end_to_end/cli.rs`).
  `push_with_one_archive_missing_prints_one_written_and_one_absent_and_exits_0`
  and `a_push_in_a_checkout_whose_run_left_nothing_writes_nothing_and_exits_0`
  (`crates/timber/src/commands/command_line.rs`). `VERSION_LINE` in
  `crates/timber/src/lib.rs` is `revision <revision>, built by <build>`.
- **release-version.** `.github/workflows/ci.yml:55` and `:174` hold the
  build job and the binaries job to `timber revision …, built by `.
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

The work holds the scenarios, but the change cannot archive cleanly. Its
delta specs give three requirements that are longer than 500
characters, and `openspec validate --strict` fails them in the specs
that the archive writes. These are command-line "Push takes a landed
revision", and seam-contracts "One interface per seam" and "The build's
contract". Each one must be shortened, or its examples moved into
scenarios, or it must be split. Then the whole checks must run again,
because this run gives no outcome for the cargo tests, lint, typecheck
or `site:build` of `check-fast`.
