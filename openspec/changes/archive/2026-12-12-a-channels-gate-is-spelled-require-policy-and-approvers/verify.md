# Verify

The verify stage of `a-channels-gate-is-spelled-require-policy-and-approvers`,
on `change/a-channels-gate-is-spelled-require-policy-and-approvers` at
`cd5265ee`, cut from `bolt/timber-gates-a-channel-by-require-policy-and-approvers`.

**Verdict: the work holds, and the change goes to its archive.** The whole checks
pass. Every task is done, and the change passes strict validation. The
code meets each of the 139 scenarios of the eight delta specs. Some of
those scenarios are held by a test in part only, or by no test, and are
listed below under Observations.

## The whole checks

Each layer ran once, inside `devenv shell`, on the branch as it stood. The
tree was clean before and after.

| layer | command | outcome |
|---|---|---|
| `check-static` | `moon run ':#check-static'` | exit 0. 19 tasks completed (2 cached), in 2m 31s. |
| `check-fast` | `moon run ':#check-fast'` | exit 0. 50 tasks completed (2 cached), in 2m 13s. Every test result reads `0 failed`, among them `cli:test` 635 passed, `core:test` 237, `conformance:test` 40. `root:changes`, `root:specs`, `site:build`, `site:test` and `plugin-herdr:test-sh`/`test-dash` also passed. |
| `check-tools` | `moon run ':#check-tools'` | exit 0. `cli:tools` passed the binary tier's `end_to_end`: 45 passed, 0 failed. The 8 filtered out are the `live::` tier, which `cli:tools` skips by design. |

## OpenSpec

- `openspec instructions apply --change a-channels-gate-is-spelled-require-policy-and-approvers --json`
  answers `"state": "all_done"`. All 18 tasks, 1.1 to 6.1, are `done: true`.
- `openspec validate a-channels-gate-is-spelled-require-policy-and-approvers --strict`
  answers `Change 'a-channels-gate-is-spelled-require-policy-and-approvers' is valid`.
- Task 6.1: `boom show a-channel-is-its-component-and-its-name` answers the
  new version `8936d1c1be3d`. It is proposed, amends `632dc3523d0a`, rests
  on `every-tools-policy-spells-a-gate-with-require-policy-and-approvers`
  and `beta-takes-each-landing-and-stable-waits-where-others-take-it`, and
  its origin is this change's `design.md`.

## The requirements and scenarios

Each delta spec was read against the code and the tests of the change's
commits. A scenario is **met** where the code does what it says and a test
holds it. It is **partly** where the code does it and a test holds part of
the THEN, or holds it under a different WHEN. It is **no test** where the
code does it and no test holds it. No scenario is contradicted by the code
that this change wrote.

| delta spec | scenarios | met | partly | no test |
|---|---|---|---|---|
| `policy-file` | 36 | 32 | 1 | 3 |
| `channel-movement` | 30 | 19 | 9 | 2 |
| `seam-contracts` | 9 | 5 | 2 | 2 |
| `seam-fakes` | 7 | 5 | 2 | 0 |
| `policy-moves` | 17 | 12 | 5 | 0 |
| `move-checks` | 11 | 7 | 4 | 0 |
| `conformance-suite` | 21 | 19 | 1 | 1 |
| `command-line` | 8 | 5 | 2 | 1 |

Each requirement this change adds or rewrites is met and held by a test:

- `policy` read from a channel's table, `auto` where none is written, and
  a word other than `auto` or `manual` unreadable. Held by
  `a_hand_declared_channel_is_read_in_the_gates_words` and
  `a_policy_word_there_is_not_is_unreadable`.
- `on_each_publish` refused, naming `policy`. Held by
  `on_each_publish_is_unreadable_naming_policy` and the snapshot
  `on-each-publish-written`.
- `approvers` refused under an auto channel. Held by
  `approvers_under_an_auto_channel_are_unreadable` and the snapshot
  `approvers-on-an-auto-channel`.
- A person's move of an auto channel signed by any member. Held by
  `an_auto_channels_person_move_is_signed_by_any_member`.
- `prereleases` read only on an auto channel bound to none. Held by
  `prereleases_on_a_channel_that_takes_no_publish_of_its_own_is_unreadable`
  and its three snapshots.
- A key the repository writes replaces the fragment's alone. Held by
  `a_key_the_repository_writes_replaces_the_fragments_alone` and
  `a_given_the_repository_binds_takes_no_prereleases_of_the_fragments`.
- A made channel takes its installation's policy, and a line under it
  never changes that. Held by `a_made_channel_takes_its_installations_policy`,
  `a_line_under_a_made_channel_restates_its_policy_and_never_changes_it`
  and the snapshot `a-line-making-a-manual-installations-channel-auto`.
- The shipped fragment: `beta` auto, and `stable` manual and bound to
  `beta`. Held by `the_shipped_fragment_gives_beta_auto_and_stable_manual`.
- `timber follow` moves each auto channel, one bound to another after its
  bound channel and only to what that channel's chain holds, and never a
  manual channel. Held in `crates/timber-core/tests/core/follow.rs` from
  line 1237, and by the conformance scenario `an_auto_channel_bound_to_another`.
- A `ci` move of a manual channel is refused, naming its cause and that the
  channel is manual. Held by
  `the_policys_move_of_a_manual_channel_is_refused_naming_its_cause` and
  the conformance scenario at `core/check.rs:757`.
- The seam's `PromotionPolicy`, spelled `auto` and `manual`, and the
  declared channel's fields. Held by `a_promotion_policy_is_spelled_auto_or_manual`
  and `a_declared_channel_is_written_in_the_gates_words`.
- `timber policy` and `timber status` show each channel's policy before
  its binding. Held in `commands/command_line.rs` and the binary tier's
  `cli.rs`.

## Observations

None of these holds the archive back. Each is for a later change.

### Scenarios the tests hold only in part

- **policy-moves, "beta's approvers and a publish".** The delta rewrote
  the WHEN so that `beta` names no approvers. The conformance scenario
  `a_version_a_publish_offered_moves_beta` (`crates/timber-conformance/src/core/follow.rs:444`)
  still scripts `beta` through `beta_promoted_by_ci` (line 370). That
  helper names `desk` as an approver of an auto `beta`, a shape that the
  policy file now refuses. The THEN holds. The same helper feeds the
  scenarios at lines 505, 542 and 561.
- **policy-moves, ADDED "each auto channel bound to another".** The tests
  at `crates/timber-core/tests/core/follow.rs` lines 1237, 1279, 1306 and
  1338 hold the order and which channels move. They do not assert every
  word of the THEN:
  - that the host signed each claim, or that the cause names `0.2.0`'s
    revision;
  - the claim `slow:test`, where the test uses a review;
  - that `beta`'s refusal names the review;
  - that `beta` answers `There` on the second run.
- **move-checks.** "A cause that does not fit how the channel moves" and
  "The policy's move of an auto channel bound to another" are held at the
  check of the signer (`check::may_sign`) and in `moved()`. Neither is held
  by an apply. Reading `apply.rs`, the refusal comes before the target is
  asked anything.
- **channel-movement.** Switching a held given on is tested only with
  `canary` (auto, takes prereleases) in component form:
  `a_held_given_is_in_force_only_where_its_table_is_written`. Three cases
  have no test:
  - the no-component form `[channels.<name>]`;
  - a manual held given that is bound, such as `extended`;
  - a fragment of other names, which `PolicyFile::with_givens` takes.

  "beta moved back by a member" is held only in pieces.
- **command-line.** Two scenarios are held in part:
  - "No given held off" is held over fakes that script the givens.
  - "A channel that names no approvers shown" does not assert `beta`'s or
    `stable`'s lines.

  "A given switched on leaves the held part" has no test.
- **seam-contracts.** No test asserts the `after` key in a declared
  channel's JSON. `eu` is only written and read back.

### What the spec leaves open

- **An installation that is both `manual` and names `after`.** The
  profile accepts it, as the base did. `Made::policy`
  (`crates/timber/src/profiles/policy/file/mod.rs:563`) makes its channel
  auto, because `after` is not empty. It still carries the installation's
  approvers, and `channel_policy` answers `Approvers::Named` for it.

  Two clauses of the delta now disagree for this installation:
  - "approvers names who may ask": every auto channel names no approvers,
    and a manual installation's channel takes its installation's approvers.
  - "A made channel takes its installation's policy": a manual
    installation's channel is manual, and an `after`'s is auto.

  No scenario writes this installation. Two ways would settle it: a
  refusal of `policy = "manual"` together with `after`, or a clause that
  says which of the two wins.
- **"Approvers under a made channel", carried unchanged from the main
  spec.** With `approvers = ["ci"]`, the check of approvers on every table
  in force (`mod.rs:1271`) answers first. It names `[channels.prod]` and
  the approver `ci`, but not `[installations.prod]`. The snapshot
  `approvers-on-a-channel-an-installation-makes` uses `chuck` and reaches
  the made channel's refusal. The order is the base's.
- **"A held channel not written", carried unchanged.** While an
  installation names the held channel, the policy for that channel is
  unreadable, not absent, because `policy_for` resolves the whole table
  first (`mod.rs:2150`).

### Words of before

These are outside the scenarios. Some tests' doc comments still say that a
hand-declared channel moves "by a promotion alone":

- `crates/timber/tests/end_to_end/promote.rs:51`
- `crates/timber/tests/end_to_end/status_across_machines.rs:116`
- `crates/timber-conformance/src/core/status.rs:868`

In `status_across_machines.rs:154`, `[channels.rc]` writes no `policy` and
so now reads auto. The test makes only a person's move, so its assertions
hold.

Design decision 8 says that the fake lists a channel auto where a test
scripts its `after`. The fake applies a scripted `after` only where the
channel's policy names a binding (`crates/timber-fakes/src/policy.rs:290`).
Every channel an `after` makes is bound, so no test differs.
