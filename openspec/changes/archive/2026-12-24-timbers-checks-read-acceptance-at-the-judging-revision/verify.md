# Verify

The verify stage's report on
`change/timbers-checks-read-acceptance-at-the-judging-revision` at
`f9a7e97b6`, cut from
`bolt/a-landing-is-published-accepted-and-applied-under-its-judging-revision`
at `735f202b4`.

**Outcome: the checks pass, every task is done, the change validates
strictly, and the work meets each requirement and scenario of its specs.**
One scenario stands on a test of the binary tier that this stage read and
did not run; "What was not run here" names it.

## The checks

`sluice exec` with the bolt's branch, run once in the place with no command
after it, exited 0. moon completed 23 tasks and none failed; sluice counted
22 passed and recorded 22 results for `f9a7e97`.

| project | tasks completed |
|---|---|
| `cli` | `cli:lint`, `cli:test` |
| `core`, `fakes`, `seams` | `lint` and `test` of each |
| `verify` | `verify:lint`, `verify:module`, `verify:test` |
| `conformance` | `conformance:lint`, `conformance:coverage`, `conformance:test` |
| `root` | `root:format`, `root:lint-biome`, `root:commits`, `root:changes` |
| `site` | `site:toolchain`, `site:install`, `site:build`, `site:test` |
| `nix` | `nix:typecheck` |

No test failed and none was ignored: `core:test` passed 576 integration
tests, `cli:test` 1058 library tests, `verify:test` 262 library tests.

### What was not run here

- sluice left out four tasks that run only on the pool:
  `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
  `cli:dist-aarch64-darwin` and `site:release`. No archive was built here.
- The binary tier, `end_to_end`, is in no gate. Two checks that the tasks
  name are in it: `cli::verify_names_a_listing_that_no_bound_profile_reads`
  (4.5) and `policy_file::the_policy_group_over_the_policy_file` (1.4).
  They rest on the apply stage's runs, which its ticked tasks state.

## OpenSpec

- `openspec instructions apply --change timbers-checks-read-acceptance-at-the-judging-revision --json`:
  state `all_done`, 23 of 23 tasks done.
- `openspec validate timbers-checks-read-acceptance-at-the-judging-revision --strict`:
  `Change 'timbers-checks-read-acceptance-at-the-judging-revision' is valid`.

## The specs against the work

Every test named below passed in the run above unless it says otherwise.

### move-checks (`core:test`, `check::` where no module is given)

| requirement | where the work meets it |
|---|---|
| A check reads the channel's policy at the governed branch's landed head | `follow::…a_channels_claim_landed_after_the_publish_refuses_the_policys_move`; the scenarios on an apply and on a head not landed keep the tests they had |
| A person's move counts through the counted approvers | the text alone changed: the promoters, the approvers and the channel's claims are still read at the head |
| A verdict of an output's task is asked of that output's artifact alone | `Judging::declared_for`; the tests for a task of two outputs and for an undeclared output now set their declarations at the judging revision |
| The claims each version requires are read at the version's judging revision | `Judging::read` through `Versions::judging`; one test per scenario, from `an_acceptance_landed_after_the_version_does_not_bind_it` to `an_unreadable_judging_revision_ends_the_check` |
| Each claim is asked by the declarations read with it | `a_task_renamed_after_the_version_is_asked_as_its_judging_revision_names_it`, `a_channels_verdict_is_asked_by_the_heads_declarations` |
| A new move counts each claim through its signer's entry at the landed head | `entries::SignerEntries::of`; `a_signer_the_head_dropped_counts_for_no_new_move`, `a_new_move_reads_a_signers_new_key`, `a_signer_that_may_claim_less_at_the_head_counts_for_less`, `a_version_beta_holds_is_judged_again_for_stable` |
| A refusal says that the landed head no longer lists a signer | `WhyWanting::Unlisted`; `a_dropped_signer_is_named_with_the_head`, `an_expired_signer_is_named_before_a_dropped_one` |
| A check holds a version to the policy its provenance names | `Judging::other_policy`; `a_provenance_that_names_the_judging_revisions_policy_counts`, `a_provenance_that_names_another_policy_refuses_the_version`, by another digest and by none, `a_version_whose_provenance_names_no_policy_passes`; `follow::…stable_never_waits_on_a_version_whose_provenance_names_another_policy` |
| An apply counts a claim its move counted through the entry at the move's revision | the five tests under `apply::` that task 3.5 names, and the two under `soak::` |

### The other specs

| spec and requirement | where the work meets it |
|---|---|
| installation-apply: Apply judges the head's claims before it hands over the version | `check::head`, which each apply calls; its tests stand |
| installation-apply: An acceptance landed after a move stops no apply | `apply::an_acceptance_landed_after_the_move_stops_no_apply` |
| attestation-verification: each audience's policy at the revision that judges the version; acceptance at the judging revision a landing names | `verify::acceptance_is_read_at_the_judging_revision_the_landing_names`, `verify::a_channels_policy_is_read_at_the_landed_head`, `verify::no_policy_for_the_audience_is_absent_naming_it_and_the_revision` |
| attestation-verification: a claim through the entry of the move that counted it; only from a move that counts | `verify::counted_entries` and `verify::counts`; the six tests that task 4.2 names |
| command-line: Policy shows the acceptance that judges the landed head's version | `in_force::accepted`; one test per scenario under `in_force::`, the text under `commands::policy::`, the JSON in `policy_names_the_revision_that_judged_the_head` |
| command-line: Verify names the revision it read the policy at | `verify_names_the_revision_its_policy_was_read_at`, the text and the JSON |
| command-line: Verify names a listing that no bound signer profile reads | `verify_names_a_listing_that_no_bound_profile_reads`, read and not run here |
| policy-file: The profile answers the signers the file names | `policy::file::tests::`, the four tests that task 1.2 names |
| seam-contracts: The policy answers the signers it names | `Policy::signers`; the policy group's scenario, over the fake policy |
| seam-fakes: The fake policy answers the signers a test sets | the two tests that task 1.3 names |
| conformance-suite: the check, verify and policy groups | each scenario is in its group's list, which `the_core_checks_each_move_over_the_fakes`, `the_core_verifies_over_the_fakes` and `the_fake_policy_keeps_the_policys_contract` ran |

## The design against the work

- The eight decisions are built as written. A view with no landing to ask,
  a follower's, answers none for `judging` and `landed`, so it reads as it
  did before and holds no version to the policy its provenance names.
- The `policy` that a promotion records stays the landed head.
- The site's four pages say which revision is read, as task 6.1 asks, and
  `site:build` passed.
