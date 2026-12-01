# Verify: timbers-specs-meet-its-accepted-claims

Verified on 2026-11-30 against `change/timbers-specs-meet-its-accepted-claims`
at `1b5ca83f`. The whole checks pass, every task is done, the change is
valid under `--strict`, and the work holds each scenario of its specs.
The change is archived with
`openspec archive timbers-specs-meet-its-accepted-claims --yes`.

## The whole checks

Each layer ran once, as CLAUDE.md names it, inside `devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-fast` | `devenv shell -- moon run ':#check-fast'` | passes, exit 0: 43 tasks, 28 replayed from moon's cache |
| `check-tools` | `devenv shell -- moon run ':#check-tools'` | passes, exit 0: `cli:tools`, every test result ok |

In `check-fast`, these tasks ran fresh: `cli:test`, `cli:lint`,
`cli:typecheck`, `conformance:test`, `conformance:lint`, `seams:lint`,
`core:lint`, `root:format`, `root:changes`, `root:toolchain`,
`root:hooks`, `root:compile-server`, `nix:typecheck` and the site's
toolchain and install. `cli:test`'s `end_to_end` binary passed 90 of 90,
the serve tests among them, and its other binaries 957 (1 ignored),
25 and the rest. `conformance:test` passed 37 and 34. `root:changes`
said "1 open, each valid under openspec validate --strict and archiving
to specs that are" valid. The tasks that replayed had passed with the
same inputs on this host: `seams:test` (103), `core:test` (24 and 518),
`fakes:test` (106), `root:specs`, `root:release`, `site:build`, the
typechecks of seams, core, fakes and conformance, `fakes:lint`,
`conformance:coverage`, the `root:lint-*` linters, and the `nix` and
plugin tasks.

`check-tools` ran `cli:tools` in 3m 22s, every binary ok, among them
`push_after_landing`, `laptop`, `landings_end_to_end`, `build_moon`,
`landing_sluice`, `moon_cache` and `one_host`.

## OpenSpec

- `openspec instructions apply --change timbers-specs-meet-its-accepted-claims --json`:
  `state: all_done`, 32 of 32 tasks done.
- `openspec validate timbers-specs-meet-its-accepted-claims --strict`:
  "Change 'timbers-specs-meet-its-accepted-claims' is valid", exit 0.
- `root:changes` passes, so each spec that the archive writes passes
  `openspec validate --strict`.

## The work against the specs

Each of the 53 scenarios of the delta specs has a test or a check that
holds it, and each test named here passed in this run:

- **command-line.** `the_binary_names_its_revision_and_its_build` and
  `a_signer_no_bound_profile_reads_makes_verify_unreadable`
  (`crates/timber/tests/end_to_end/cli.rs`).
  `push_with_one_archive_missing_prints_one_written_and_one_absent_and_exits_0`
  and `a_push_in_a_checkout_whose_run_left_nothing_writes_nothing_and_exits_0`
  (`crates/timber/src/commands/command_line.rs`). `VERSION_LINE` in
  `crates/timber/src/lib.rs` is `revision <revision>, built by <build>`.
- **release-version.** `.github/workflows/ci.yml` holds the build job
  (`"timber revision $(git rev-parse HEAD), built by "*`) and the
  binaries job (`"timber revision $COMMIT, built by "*`) to the line
  with no version. `check-release.sh` names both, and `root:release`
  passes.
- **seam-contracts.** The seams' traits hold exactly the operations of
  "Each seam's operations": the build's `ensure`, `report` and `left`,
  the signer's `sign`, `verify` and `reads`, and the policy's
  `policy_for`, `channels`, `environments`, `cache_kept` and
  `declarations`, with the store, landing, projection, target and keeper
  unchanged. The tests are `declarations_round_trip_through_json`,
  `a_listing_no_bound_signer_profile_reads_is_unreadable`,
  `a_listing_one_of_two_bound_profiles_reads_is_told` and
  `each_output_is_handed_with_its_task`. The conformance signer group
  has "a listing of the profile's form" and "a listing of no profile's
  form", and the policy group the three declarations scenarios.
- **host-key-signer.** `a_host_key_listed_is_read_by_every_kind_and_reads_no_file`,
  `a_listed_key_with_a_broken_body_is_read_and_verify_names_it` and
  `listings_of_no_ssh_key_type_are_not_read`.
- **key-service-signer.** `a_key_arn_listed_is_read_and_reaches_no_service`,
  `a_broken_key_arn_is_read_and_verify_names_it` and
  `listings_that_are_no_kms_key_arn_are_not_read`.
- **seam-fakes.** `a_listing_the_test_named_is_not_read`,
  `declarations_set_for_one_revision` and `declarations_made_to_fail`.
- **policy-file.** The five scenarios in
  `crates/timber/src/profiles/policy/file/tests.rs`, from
  `two_components_and_a_task_are_answered_as_written` to
  `two_components_with_one_prefix_are_refused_naming_both`.
- **landed-policy.** `the_policys_declarations_are_used_over_the_historys_file`,
  `the_declarations_are_asked_only_at_a_landed_revision`,
  `declarations_that_cannot_be_read_are_the_whole_answer` and
  `the_core_names_no_policy_file` (`crates/timber-core/tests/core/publish.rs`).
  No file under `crates/timber-core/src` names `.config/timber.toml`.
- **moon-build.** `the_moon_build_names_no_policy_file` and
  `ensure_runs_the_task_it_is_handed_not_the_files`. Outside its test
  module's source scan, no file under
  `crates/timber/src/profiles/build/moon` names the policy file.
- **cache-push.** `a_checkout_that_ran_nothing_pushes_nothing` and
  `a_build_the_checkouts_run_did_not_leave_is_absent_naming_the_checkout`
  (`crates/timber-core/tests/core/push.rs`). In `check-tools`,
  `a_landing_pushed_on_its_host_replays_on_another_host`
  (`push_after_landing`), the `laptop` tests and `landings_end_to_end`
  push from the candidate's place.

Task 6.1's two serve tests,
`a_served_layout_is_handed_the_base_of_the_address_the_process_is_bound_at`
and `a_process_ends_at_its_idle_where_the_only_layout_is_of_a_projection_serving_none`,
passed in `cli:test`'s fresh run of the whole layer.

The two decisions that tasks 2.1 and 3.1 propose are in Boom as
proposed, and no version of either is accepted:
`a-signer-profile-says-which-listings-are-of-its-form@8bc8e535ebd4` and
`the-push-after-a-landing-runs-in-the-checkout-that-ran-its-checks@bb3d2eac4e48`.
They wait on the person.
