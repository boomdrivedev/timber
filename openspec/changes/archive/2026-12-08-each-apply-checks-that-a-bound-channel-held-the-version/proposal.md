# Proposal

## Why

A version reaches a bound channel only from among the versions its bound
channel's chain held (37), and `timber promote` and `timber follow`
refuse a move that breaks this before they append it. Each apply checks
the head's signer, its run, where it moves from and its version's
claims, but it takes the bound channel's history from the move's maker.
A changed client, or a key that signs outside timber, can append a move
of `stable` to a version `beta` never held, and each apply of an
environment on `stable` runs it. An apply checks every claim it is told
to require before any apply, and trusts no word of the channel's
(`a-reconciler-verifies-before-every-apply@3687b81533e0`). Each apply
checks the move it runs, and no gate countersigns it
(`a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`).

Sources: requirement 37 of timber's statement, in blueprints'
`design/timber/requirements.md`;
`a-reconciler-verifies-before-every-apply@3687b81533e0`; and
`a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`. The
proposed claim `each-apply-checks-the-whole-move-it-runs@cca870a90b18`
words the same check, and binds nothing until it is accepted.

## What Changes

- **Each apply checks that a bound channel held the head's version.**
  Where the environment's channel is bound to another, apply refuses the
  head's move unless the bound channel's chain holds a promotion to the
  index the head moved to, whether or not the bound channel is still at
  it. The refusal names the channel and the channel it is bound to, as
  the move's own check names them. It comes after where the head moves
  from is checked, and before the version is judged; the target is asked
  nothing, and the refusal is recorded as a refusal of the act `apply`.
- **One check of a bound channel's move.** The test that the bound
  channel's chain held the version becomes a check of `move-checks`,
  which a person's move, the policy's move and each apply call, so the
  three never differ. A move back to a version the bound channel held
  counts. A channel an `after` makes is bound like any other, and its
  head is checked the same way.
- **Apply checks more than the head alone.** The sentence of
  `environment-apply` that says apply checks no bound channel's history
  goes.
- **The site says so.** Each page that lists what an apply checks names
  this check.

Out of scope, each waiting on a later change:

- The check of a person's move's passkey under the account's Boomdrive
  root, which `each-apply-checks-the-whole-move-it-runs` also lists:
  `a-members-passkey-yes-is-the-channels-move`, a later unit of this
  bolt.
- The paragraph of the narrative `how-timber-applies-an-environment`
  that lists what an apply refuses: the design's, which proposed
  `each-apply-checks-the-whole-move-it-runs`, once that claim is
  accepted.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `move-checks`: a check of a bound channel's move counts it only where
  the bound channel's chain held the version.
- `environment-apply`: apply checks that a bound channel held the head's
  version, after where the head moves from and before the version's
  claims; it no longer checks the head alone.
- `conformance-suite`: the apply group plays a head whose bound channel
  never held its version, citing 37.

## Impact

- `timber-core`: `held_by` moves from `ledger.rs` to `check.rs` as the
  one check of a bound channel's move, answering the refusal
  `Why::NeverHeld`; `ledger::moved` and `apply.rs` call it.
- `timber-core`'s tests: `tests/core/apply.rs` and `tests/core/check.rs`.
- `timber-conformance`: a scenario of the apply group, below its marker.
- `site/`: `how-it-works.mdx`, `design.mdx`, `roadmap.mdx`,
  `guides/integrations/ledgers.mdx` and
  `guides/integrations/surfaces.mdx`.
- No seam, no profile, no file form and no event of timber's store
  changes.
