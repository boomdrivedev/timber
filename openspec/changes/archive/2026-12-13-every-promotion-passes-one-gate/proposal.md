# Proposal

## Why

Every promotion passes one gate, of required checks, a promotion policy
and approvers (`every-promotion-passes-one-gate`,
`every-tools-policy-spells-a-gate-with-require-policy-and-approvers@cbc088199b9d`).
timber's policy file spells each channel's gate in those words, and each
check of a move reads it. But timber's store does not record it. The
`Declared` event of each landing names each channel's binding and the
installations it comes after, and not its `require`, its `policy` or
its `approvers`. So the cloud, which reads a repository's channels from
its newest `Declared` event alone, cannot tell a channel that waits for
an approval from one that moves on its own, who may approve it, or
what it requires. Each store records a gate in the gate's words
(`a-stores-gate-records-use-the-gates-words@af2c8eac28d3`), and the
change that spelled the channel's gate left the store's record of it to
a later change.

## What Changes

- Each channel of a `Declared` event names its gate beside `bound_to`
  and `after`: `policy`, `auto` or `manual`; `require`, each claim a move
  into the channel requires, the claims each version requires first,
  each with its `kind`, its `check` or `installation` where it names
  one, and its `signers` by the policy's names; and `approvers`, the
  member id of each approver the channel names.
- The keeper records each channel's gate with its policy and answers it
  back. A policy whose channels' gates differ from the repository's
  newest is another policy, written again.
- A publish reads the policy for acceptance and for each channel in
  force at the landed revision, beside the channels and the
  installations, to hand the keeper each channel's gate.
- Version 1 of the store's schema takes the three keys in place, none of
  them required. A `Declared` event written before them reads as
  written, each channel naming no gate, and the next publish records the
  policy again.
- The site's page on the store names each channel's gate in the
  `Declared` event.

Out of scope:

- An installation's row names no gate. The channel it follows, the one
  made for it where it waits or comes after others, carries it (design
  1).
- The `Promoted` event's words. A person's move, timber's approval, is
  the promotion claim that the event holds whole, with its index and its
  signature. The record of each promotion in its chain is the change
  `timbers-promotion-chain-holds-each-signed-promotion`, of the same
  bolt.
- The verdict of a tool's slower suite, which main's CI job runs after
  the landing and signs, and which a tool's auto `stable` requires
  (`beta-takes-each-landing-and-stable-waits-where-others-take-it@aafdb71b8de2`),
  with the run of `timber follow` that moves `stable` once the verdict
  is there. A verdict counts today only carried in the artifact's
  provenance, which the publish signs before the suite runs, and no
  claim decides how a verdict signed after the publish counts. It waits
  on a design of that verdict, which no change plans yet. timber's own
  policy file is the bolt `timber-is-released-by-its-own-publish`'s.
- Approvers named by a principal of a trust domain that the policy pins
  (`a-policy-pins-its-trust-domain-by-its-first-entry`) are the bolt
  `timber-keeps-each-accounts-ledger-of-keys`'s. The record names each
  approver by the id that the policy lists it by, so it takes a
  principal's id the same way once that bolt lands.
- boomdrive-cloud speaks the three keys once its pin of timber's version
  1 moves
  (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`),
  in its own change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: a `Declared` event names each channel's `require`,
  `policy` and `approvers`; version 1 takes them in place, not required,
  and an event written before reads with no gate.
- `seam-contracts`: the declared policy's channel carries its gate; the
  keeper records and answers it, and counts it in what a policy
  declares.
- `publishing`: a publish reads the policy for acceptance and for each
  channel in force, and hands the keeper each channel's gate.
- `conformance-suite`: the keeper's group and the publish group hold
  each channel's gate in the policy recorded.

## Impact

- `schema/v1/Declared.schema.json` and the generated Rust in
  `crates/timber/src/profiles/ledger/drive/events/`.
- `crates/timber-seams`: `PolicyChannel` and `DeclaredPolicy::of` in
  `ledger.rs`, a type for a required claim as recorded, and the
  generators in `arbitrary.rs`.
- `crates/timber-core/src/publish.rs` and its tests in `tests/core`.
- `crates/timber/src/profiles/ledger/drive/keeper.rs` and its tests;
  each maker of `PolicyChannel` in `crates/timber-fakes`,
  `crates/timber-conformance` and `crates/timber/src/commands/publish.rs`.
- `crates/timber-conformance`: the keeper's and the publish groups.
- `site/src/content/docs/guides/integrations/ledgers.mdx`.
- Boom: a decision that records the design, and a new version of the
  narrative `timbers-store-for-each-drive`, whose policy record names
  each channel's gate.
- `timber publish --json` names each channel's gate in its `policy`.
- A store's `Declared` events written before stay as written, and
  each repository's next publish writes its policy once more.
