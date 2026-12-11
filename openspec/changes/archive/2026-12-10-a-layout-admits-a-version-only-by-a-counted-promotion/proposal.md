# Proposal

## Why

A layout admits a version by a promotion that its policy requires, and
it counts that promotion by its signer and its asker's kind alone. Each
apply counts a move by more: a `ci` move only where it was made in a
run on the governed branch and each artifact of its version carries its
build record, and a `person` move only where a member signed it. So a
host key that a consumer's file lists for a promotion, or a promoter's
key away from main's workflow, can attach a promotion that a layout
counts and that no apply would count. A build anywhere but main's
workflow never moves a channel, and a move that waits on a person is
signed only by that person (`offering-is-never-trusting@54abecb2a71c`).
A channel move is signed by whoever makes it, and each apply checks the
move (`a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`). A
layout counts a promotion only as each apply counts its move
(`a-given-layout-admits-what-a-counted-move-reached@8c945631f065`).

## What Changes

- **BREAKING** A layout counts a promotion that names `ci` toward a
  required promotion only where the signer seam tells it as made by a
  signer that the required claim names, in a CI job's run on the
  layout's governed branch, and each artifact that the version's index
  names carries a provenance of the promotion's revision by one of
  those signers, made in a run on that branch at that revision. The
  layout's governed branch is the branch that its sync, or its render
  on a miss, runs for.
- **BREAKING** A layout counts a promotion that names `person` only
  where the signer seam tells it as made by a member, in no CI job's
  run. It asks no build record of a person's move.
- **BREAKING** A host key's promotion no longer admits a version to a
  layout, whatever kind it names. A laptop that publishes and moves a
  channel with its own key does not consume what it moved through that
  promotion.
- A promotion that counts for nothing leaves the version refused, naming
  the promotion as the claim found wanting and the signers checked. The
  refusal's words name each such promotion and why, in the words of the
  check of a move: no asker's kind, no member, the run it was made in,
  or the artifact with no build record.
- The check of a move and a layout's admission share one test of the
  member, the run and the build record, so the two never differ.

Out of scope:

- A layout's check of where a move moves from, of its cause's fit to how
  its channel moves, of its signer against the channel's own promoters
  and approvers, and of a bound channel's chain. Each needs the
  publisher's channel policy or chain, which a consumer does not read.
  No change is planned for it: the move's own check makes each of these
  before the promotion is appended.
- A build record for a person's move in a layout. It needs to know
  whether the publisher's channel is bound, which a consumer does not
  read. No change is planned for it.
- A way for a consumer to name the publisher's governed branch where it
  differs from the branch the consumer's sync runs for. It waits on a
  later change that would carry the publisher's branch with the version
  under a claim that the consumer can count. No such change is planned
  yet.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `consumer-layouts`: a promotion admits a version only as each apply
  counts its move, `ci` from a run on the layout's governed branch with
  the version's build record and `person` by a member; the scenarios
  that hold a version by a promotion name one that so counts.
- `move-checks`: a layout's admission counts a promotion through the
  same tests of the member, the run and the build record as each check
  of a move.
- `conformance-suite`: the layouts' group holds a promotion counted as
  its move, and each promotion the group attaches to admit a version so
  counts.

## Impact

- `crates/timber-core`: `check.rs` gives the member test and the build
  record as functions that a layout calls; `render.rs`, whose `judge`
  counts a promotion through them and reads the claims of each artifact
  of the index for a `ci` move's build record, and whose `RenderAsk`
  carries the governed branch; their tests in `tests/core`.
- `crates/timber-conformance`: the layouts' group and the world's helper
  that attaches a promotion.
- `crates/timber`: the unit tests of `commands/sync.rs`,
  `commands/serve/serving_process.rs` and `commands/command_line.rs`
  that admit a version by a promotion; the binary tier's `cli.rs`,
  `serve.rs` and `cargo_served.rs`.
- The site's projections page, `guides/integrations/projections.mdx`,
  which says a laptop consumes what it moved itself.
- A consumer whose layouts held versions by a host key's promotion
  refuses them at its next sync, and they leave its layout.
