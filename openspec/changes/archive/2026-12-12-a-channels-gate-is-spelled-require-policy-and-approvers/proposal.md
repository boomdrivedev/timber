# Proposal

## Why

Every promotion in the family passes one gate. Each tool's policy file
spells it with `require`, `policy` and `approvers`, and an auto channel
moves once its required checks pass while a manual one waits for an
approval by its approvers
(`every-tools-policy-spells-a-gate-with-require-policy-and-approvers@cbc088199b9d`).
timber's channel tables still spell how a channel moves in words of
their own: `on_each_publish`, a binding that only a person's move
follows, and a channel that moves "by a promotion alone". So a channel's
gate reads apart from an installation's, which already names `policy`
and `approvers`, and no channel bound to another can move by itself. A
tool's `stable` that follows `beta` once its slower suite passes, while
the `stable` that others take waits for the person
(`beta-takes-each-landing-and-stable-waits-where-others-take-it@aafdb71b8de2`),
needs both.

## What Changes

- **BREAKING** A channel's table spells its gate with `require`,
  `policy` and `approvers`, beside `bound_to` and `prereleases`. `policy`
  is `auto` or `manual`, and `auto` where the table in force writes
  none, as an installation's is.
- **BREAKING** `on_each_publish` written in a repository's file is
  unreadable, naming the table and `policy` as the key that takes its
  place.
- **BREAKING** `approvers` under an auto channel is unreadable, naming
  the table and the key, as it is on an auto installation: no one
  approves an auto channel's promotions.
- The givens: `beta` is `auto`, and `stable`, bound to `beta`, is
  `manual`. Every repository that writes no channel line moves as it
  did.
- At `timber follow <version>`, an auto channel bound to no other moves
  to each published version whose required checks pass, as a channel
  that named `on_each_publish = true` did. An auto channel bound to
  another moves in the same run to the version where its bound channel's
  chain holds it, and the run takes it after the channel it is bound to.
- A manual channel moves only by a person's move, signed by one of its
  approvers, or by a member that may claim a promotion where it names
  none. The policy's move never moves it. A person's move of an auto
  channel stays, signed by any member that may claim a promotion, since
  it is how a wrong move is undone (34).
- A channel that an installation's words make takes its installation's
  policy: `manual` for a manual installation, and `auto` for one that an
  `after` makes.
- The channels answer gives each channel its promotion policy, its
  binding, the installations it comes after and whether it takes
  prereleases, in the gate's words. `timber policy` and `timber status`
  show `auto` or `manual` for each channel.

Out of scope:

- What runs `timber follow` again once a bound channel holds a version
  that its auto channel did not take at the first run: after a person's
  move of a manual `stable` that an auto `lts` is bound to, or after a
  slower suite's verdict lands on a version. Only main's CI job runs it,
  after its publish
  (`the-core-starts-nothing-after-an-offer-or-a-landing`). It waits on
  the change that carries a slower suite's verdict onto a published
  version, which
  `beta-takes-each-landing-and-stable-waits-where-others-take-it` asks
  for and which no change plans yet.
- A policy's move that takes an auto channel back to an older version,
  as `timber follow` run again for an older version does today. It
  waits on the same change, which decides when that run happens.
- The store's record of the policy that each landing declares names
  each channel's binding and the installations it comes after, and not
  its promotion policy (`a-stores-gate-records-use-the-gates-words`). It
  waits on a later change to the store's events, which no change plans
  yet.
- The names of a person's move: `timber promote` and the asker's kind
  `person` keep their names.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: a channel's table names `policy`, `auto` where it
  writes none; `on_each_publish` is unreadable naming `policy`;
  `approvers` and `prereleases` are read only where the policy lets them
  mean something; the fragment's keys are laid as the gate's; a line
  under a made channel keeps its installation's policy.
- `channel-movement`: each channel says its promotion policy and its
  binding; the givens are `beta`, auto, and `stable`, manual and bound
  to `beta`; who may ask for a manual and an auto channel; a made
  channel takes its installation's policy; the held givens' scenarios
  name a fragment that holds them.
- `policy-moves`: `timber follow` moves each auto channel, one bound to
  another only to what its bound channel held and after it, and never a
  manual channel.
- `move-checks`: the policy's move counts only of an auto channel, with
  its cause.
- `seam-contracts`: a gate's promotion policy is a seam type, and the
  channels answer gives each channel's policy and binding.
- `seam-fakes`: the fake policy is scripted with each channel's policy.
- `conformance-suite`: the policy's group and the moves' groups hold a
  channel's policy and an auto channel bound to another.
- `command-line`: `timber policy` shows each channel's policy.

## Impact

- `crates/timber-seams`: the promotion policy type and the declared
  channel's fields in place of `Moves` (`policy.rs`), the words of the
  refusal of a cause that does not fit (`error.rs`), the declared
  policy's channels (`ledger.rs`) and the generators (`arbitrary.rs`).
- `crates/timber/src/profiles/policy/file`: the profile reads `policy`
  and refuses `on_each_publish`; `givens.toml`, its tests, its wrong
  files and their snapshots.
- `crates/timber-core`: `follow.rs` moves auto channels in the order of
  their bindings; `check.rs`, `after.rs`, `status.rs` and `landed.rs`
  read the new fields; their tests in `tests/core`.
- `crates/timber-fakes`: the fake policy's scripting of a channel's
  policy.
- `crates/timber-conformance`: the policy's group, the checks', the
  follow's and the status' groups, and the fakes' rig.
- `crates/timber/src/commands`: `policy.rs`, `status.rs`,
  `serve/page.rs` and their tests; the binary tier's `policy_file.rs`
  and `cli.rs`.
- The site's self-hosting guide, its signers page and the README's line
  on `follow`.
- Boom: the summary of `a-channel-is-its-component-and-its-name`, which
  says a channel moves in one of three ways, gains a new version.
- A repository whose file writes `on_each_publish`, or `approvers` under
  an auto channel, reads unreadable until it writes `policy`. No
  repository of the family does: boomdrive-cloud's file writes
  installations alone.
