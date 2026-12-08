# Design

## Context

See proposal.md for why. Today `ledger::moved`, which `timber promote`
and `timber follow` both run, refuses a move of a bound channel to a
version its bound channel's chain never held: after the version is
resolved and its landing checked, and before its build record and its
claims, it asks `held_by` (`ledger.rs`), a private function that reads
the bound channel's chain from the ledger and looks for a promotion to
the index. A refusal names `Why::NeverHeld { channel, bound_to }`,
sourced at the ledger. A chain the ledger answers as last read serves,
and a chain it holds none of holds nothing.

Apply (`apply.rs`) reads the head of the environment's channel's chain
and calls `check.rs` on it: `signed` and `ran` for the signer and its
run, `moves_from` against the claim before it, then `Judging::read`,
`built` for a `ci` move, and `judge`. It reads no bound channel's
chain. A refusal at any step is recorded through the keeper as a
refusal of the act `apply`, naming the environment, the channel, the
version and index, and the refusal's words.

How a channel moves comes from the policy seam's one answer,
`DeclaredChannel`, whose `bound_to()` names the channel it is bound to,
of its own component. A given `stable`, a hand-declared channel with
`bound_to`, an environment's own channel made by `policy = "manual"`,
and a channel an `after` makes are all `Moves::Bound`.

## Goals / Non-Goals

**Goals:**

- Each apply checks a bound channel's head as the move's own check did,
  with the same function, the same refusal and the same words.
- A head that a bound channel never held refuses the apply before the
  target is asked anything, and is recorded.

**Non-Goals:**

- Any check of the bound channel's own moves, their signers or their
  claims. The bound channel's chain says what it held, and each of its
  own heads is checked when an environment that follows it applies.
- A change to the moment the move checks the bound channel, or to what a
  bound channel's chain read as last read answers there.
- A new seam, `Why`, event or schema version of timber's store.

## Decisions

### 1. One check of a bound channel's move, in `check.rs`

`held_by` moves from `ledger.rs` to `check.rs`, beside `moves_from`, as
the check of `move-checks`' requirement "A bound channel's move is to a
version its bound channel held". It takes the ledger, the channel as the
policy lists it, and the index the move moves to. It answers `Ok` where
the channel is bound to none, without reading any chain. Otherwise it
reads the bound channel's chain and answers `Ok` where one of its
promotions moved to the index, whether or not the bound channel is still
there. It answers refused `Why::NeverHeld` naming the channel and the
channel it is bound to otherwise, sourced at the ledger as `moves_from`
is. `ledger::moved` and apply both call it, so the move and each apply
cannot differ (`a-channel-move-is-signed-by-whoever-makes-it`, decision
2 of the change that dropped the gate: one judgment, three callers).

Alternatives: a second check of its own in `apply.rs`, which two copies
of one rule could let drift apart; a check that walks the bound
channel's chain as `moves_from` walks its own, signer by signer, which
(37) does not ask and which the bound channel's own applies already
make.

### 2. Apply checks the bound channel after where the head moves from

Apply calls `check::held_by` after `moves_from` and before
`Judging::read`, so the order is: the signer for its kind, the run, where
the head moves from, what the bound channel held, then the version's
landing, its build record for a `ci` move, and its claims
(`each-apply-checks-the-whole-move-it-runs@cca870a90b18` lists them in
this order, proposed). The checks that read only the chain come before
those that read the store. `refusing` already names the version and the
index by then, so the refusal is recorded naming both.

In `ledger::moved` the call stays where `held_by` is now, after the
version is resolved and before its build record. A move that a person
asks for names a version, and the index is known only once the store
resolves it.

Alternative: before `moves_from`, which would name the bound channel
first for a head that both moves from elsewhere and moves to a version
never held. Where the head moves from is a fact of the channel's own
chain, and the refusal that names it says more of what went wrong.

### 3. A bound channel's chain answered as last read serves at apply too

Apply refuses to apply from its own channel's chain where the ledger
answers it as last read, since its head may be behind. The bound
channel's chain is read as the move reads it: as last read, it serves,
since a chain only grows, and a promotion it holds is one the current
chain holds too. Alternative: an answer of unreadable for a last read
that lacks the index. That would make the apply's check differ from the
move's, against
`each-apply-checks-the-whole-move-it-runs@cca870a90b18`'s "as its
maker's check did", and the brief names no change to the move.

### 4. The scenarios append the head directly

A head that the move's own check would refuse cannot be made with
`timber promote`. The tests in `tests/core/apply.rs` and the conformance
scenario append it to the ledger directly, as the tests of a head that
moves from elsewhere do, signed by a signer the channel's policy names
for its kind, so each check before it passes.

### 5. Rules in Boom

This change implements
`each-apply-checks-the-whole-move-it-runs@cca870a90b18`, which is
proposed, for its bound channel's part, and rests on (37),
`a-reconciler-verifies-before-every-apply@3687b81533e0` and
`a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`. Every other
choice here follows the move's own check, so the change proposes no
claim of its own. Code comments name the accepted claims, and
`a-channel-is-its-component-and-its-name` for the bound channel, never
the proposed one.

## Risks / Trade-offs

- [A head made under another binding] Apply reads the policy at the
  governed branch's landed head. A line that binds a channel, or binds it
  to another channel, after it moved refuses each apply of a head the
  new bound channel never held. → The remedy is a move of the channel to
  a version the bound channel held, as for a claim that a later policy
  requires (`move-checks`: "A policy landed after the move binds each
  apply").
- [One more chain read at each apply of a bound channel] → The keeper
  answers a chain from the host's copy of timber's store for the drive,
  so the read reaches no service.
- [A bound chain read as last read that lacks the index] An apply is
  refused where the host's copy of the bound channel's chain is behind
  the move. → The keeper answers both chains from one copy, and its own
  chain read as last read is unreadable before this check is reached;
  the next apply after the copy is read again counts it.

## Migration Plan

Nothing is rewritten. A channel whose head a bound channel never held,
made before this change by a client that skipped the move's check, stops
applying until it moves to a version the bound channel held. Rollback is
the bolt's, since the bolt lands whole.
