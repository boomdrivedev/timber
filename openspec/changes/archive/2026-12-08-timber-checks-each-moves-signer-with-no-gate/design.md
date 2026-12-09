# Design

## Context

See proposal.md for why. Today one act, the gate's `accept`
(`timber-core/src/gate.rs`), judges an offered version under the policy
for acceptance, signs an acceptance claim on its index, and moves each
channel that follows each publish as its own act. The host's bindings
name what tells the gate (`[gate] publish = {}` or `[gate] job = "…"`),
and `timber publish` and `timber apply` tell it: publish after its offer,
apply after it signs a report, so the gate moves each channel an `after`
makes (`after.rs`). `timber promote` (`ledger.rs`) signs as the host,
which the channel's policy must name among its promoters, and requires
the gate's acceptance through the channel's policy. Apply (`apply.rs`)
judges the head's index under the channel's policy, acceptance among
its claims, and trusts the chain for who signed it.

The policy file answers a given or made channel's policy as the gate's
acceptance, then the line's claims, promoted by the signers that may
claim acceptance; it admits a file's one publisher as its gate; and the
given policy for a layout requires the gate's acceptance.

The keeper is timber's store for the drive. Its `Refused` event's act is
one of `publish`, `accept`, `promote` and `apply` (`schema/v1`). Each
`Promoted` event carries its promotion claim whole.

The signer profiles are a host key and a key service's key. Main's CI
job's workflow identity and a member's passkey are the next two units of
this bolt, so in this change a key that the policy names stands for
each.

## Goals / Non-Goals

**Goals:**

- No act and no claim of a gate. Every check of a move judges the
  version itself.
- The move's own signer is its asker, and its claim says which kind of
  move it is: the policy's, made by main's CI job, or a person's.
- Each apply checks the head's move, its signer, where it moves from and
  the version's claims, before the target is handed anything.
- One judgment of a version, which the policy's move, a person's move and
  each apply call, so the three never differ.

**Non-Goals:**

- Telling a key that stands for main's CI job from one that stands for a
  person: the next units bind each kind to its own identity.
- Checking the forge's signed build record: the next unit.
- Starting `timber follow` on a report, or running an apply on a binding:
  other units and other repositories.
- A schema version of timber's store: no event changes its form.

## Decisions

### 1. No gate: each check works the acceptance out

timber signs no acceptance. `[acceptance]`'s `require` keeps its name
and its form, and is the claims each version requires: each check of a
move judges the version against it first, then against the channel's own
claims (`a-channel-is-its-component-and-its-name`, "such a channel asks
first for the claims each version requires"). A version that carries
them all is accepted, as
`a-registry-lifecycle-rule-never-expires-an-accepted-versions-attestations`
words it, and no claim records it.

The channel's own policy no longer holds an acceptance: a given or made
channel answers its line's claims alone, an `after` channel its line's
claims and a report of each environment, a hand-declared channel its
`require` as written. The core asks the claims each version requires
beside each channel's, for every channel, so a hand-declared channel
gets them too.

Alternatives: rename `[acceptance]` to a new table, which no landed file
needs and which leaves the seam's audience and every policy answer to
rename; keep the gate's acceptance as a record of the judgment, which
`timber-signs-under-the-public-catalogue-of-claim-kinds@5acc700ad2ba`
rules out.

### 2. One judgment, three callers

The judgment that `gate.rs` made of a version, and the checks of a move,
are one module of the core, `check.rs`, which `follow`, `promote` and
`apply` call:

- `judge`: the version's name resolved to its index first, the landing
  of its revision checked, the policy read at the branch's landed head,
  each artifact's making told once from its counted provenance, and each
  artifact judged against the claims each version requires and then the
  channel's, asked of artifacts made its way, in the policy's order. The
  first artifact wanting, the first claim wanting and why are the answer.
- `may_sign`: the signer against the list the channel's policy names for
  the move's kind (decision 5).
- `moves_from`: the move's predecessor is the claim before it in the
  chain, or none for the first, and it moves from the index that claim
  moved to, or from nothing.

`gate.rs` goes. Its told index, its one-host acceptance, its refusal as
offered by the gate and its acceptance already attached go with it. A
rebuild by the artifact's own provenance signer still counts for
nothing, and a verdict counts only inside the artifact's provenance.

### 3. The policy's move is `timber follow`

Main's CI job runs `timber follow` as a step of its own after its
publish (`publish-offers-only-what-the-verdicts-name-and-moves-nothing`,
"main's CI job, which runs the publish and then, as a step of its own,
judges the version against the policy and signs the move"):

- `timber follow <version> [--branch] [--component]` moves each channel
  of the version's component that follows each publish: every one for a
  release, and those that take prereleases for a prerelease. Its cause
  is the publish: the version's revision and the index its name
  resolved to.
- `timber follow [--branch] [--component]` with no version moves each
  channel an `after` makes to the index every environment it comes after
  last reported, forward or back, and holds one whose environments
  differ. Its cause is the reports, by their digests. It is
  level-triggered: run again with nothing new, it appends nothing.

Each channel is answered on its own, as the gate's and the after move's
answers were. A move whose signer is not among the channel's promoters
is that channel's refusal, before anything is signed.

Alternatives: `timber publish` moving `beta`, which the claim above
forbids; a flag of `timber promote` that makes the move the policy's,
which would let the asker's word choose the list its signer is checked
against; a command for each cause, which splits one act of main's CI job
in two.

### 4. A person's move is `timber promote`

`timber promote` signs as the host's signer, which stands for the person
until the passkey unit lands. Its claim names its asker's kind,
`person`, and no cause. It is refused for a channel an `after` makes,
before the chain is read, as now.

### 5. The move's kind is its act's, and the policy's lists say who signs it

The promotion claim's body gains `asker`, `ci` or `person`, and, for
`ci`, `cause`: `{ "publish": { "revision", "index" } }` or
`{ "reports": [<digest>…] }`
(`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`).
A body with no `asker` reads as a host's, as the gate's moves were.

Each check tests the signer against the list for the kind:

| kind | counts through | and |
|---|---|---|
| `ci` | the channel's promoters | its cause fits how the channel moves: a publish for a channel that follows each publish, reports for one an `after` makes |
| `person` | the channel's approvers, or where it names none, each signer `[signers]` lets claim a promotion | the channel is not one an `after` makes |
| none (a host's, from before) | the channel's promoters | nothing more |

The promoters of a given channel, or of one an environment's words make,
are the signers `[signers]` lets claim a promotion; a hand-declared
channel's are the signers its `require` names that may claim one, as now
(`a-channels-line-narrows-who-asks-and-never-widens-who-signs`). A line
never widens either list.

Alternatives: the signer's kind told by its verifier, a workflow
identity for `ci` and a passkey under a Boomdrive root for `person`,
which is where the next two units take it and which no key can be now;
a key in each `[signers.<name>]` table naming what the key stands for,
which a later unit would take away again.

### 6. Each apply checks the head's move

Apply reads the head of the environment's channel's chain, then calls
`check.rs` on it before the target is asked anything: `may_sign` for its
kind, `moves_from` against the claim before it, and `judge` of its index
for the channel. The first that fails refuses the apply, naming the
signer and who may sign, the index it should move from and the one it
names, or the claim wanting, and is recorded as a refusal of the act
`apply` (`a-reconciler-verifies-before-every-apply`). Apply checks the
head alone: it is the move the environment is to run. It tests no bound
channel's history, which the move's own check made.

Apply moves no channel and tells nothing after its report: a channel an
`after` makes moves only at `timber follow`, whatever binding the
environments have
(`an-after-channel-moves-only-to-what-every-environment-last-reported`).

### 7. The bindings name no gate

`Binding.gate`, `Teller`, `[gate]` and the flake module's `gate` options
go. A file that writes `[gate]` is unreadable naming the table, in words
that say main's CI job runs `timber follow`, as `[ledger]` is. `timber
follow` is bound as `promote` is: the landing, the policy, the store,
the keeper and the host's signer.

### 8. The policy file names no acceptance

`acceptance` written in a signer's `kinds`, or as the `kind` of a
`require` entry, is unreadable naming the table, in words that say
timber signs no acceptance and that each check works it out from the
version's claims. The admission of a file's one publisher as its gate,
and the refusal of several publishers and no gate, go: nothing is
admitted, and a policy that lets no signer claim a promotion moves no
channel.

### 9. A given layout admits what a counted move reached

The given policy for a layout requires one claim, a promotion, by every
signer `[signers]` lets claim one, and by no signer where it names none,
so the consumer reads it through its host's trusted signers. A promotion
is attached to the index it moved a channel to, so a version is admitted
once a counted move reached it, which a check of every claim the policy
requires came before. Alternative: the consumer's own claims each version
requires, which a consumer seldom writes, and which would admit nothing
or everything where it writes none.

### 10. Refusals keep the schema

A refusal of the policy's move is recorded as a refusal of the act
`promote`, naming the channel, as a refused promotion is. `accept` stays
in the act's enum for events already written, and nothing writes it, so
`schema/v1` does not change and no store needs a new version.

### 11. A move brings the chain the store lacks

The walk of a channel's attached promotion claims before its first
append (`timbers-gate-brings-a-channels-attached-chain-before-its-first-append`)
is made by whichever move appends first, `follow` or `promote`. Each
attached claim counts through the signer its kind names (decision 5),
and the walk is appended only with the move's own promotion, as now.

### 12. Rules proposed to Boom

Tasks propose, with this change as their provenance:

- new versions of `a-promotion-is-asked-only-through-the-gate`,
  `timbers-keeper-appends-a-promotion-in-one-commit-of-its-stores-leader`
  and `a-host-with-no-bindings-file-is-bound-to-the-givens`, which still
  name the gate;
- a claim that supersedes
  `timbers-gate-brings-a-channels-attached-chain-before-its-first-append`
  (decision 11), and one that supersedes `the-host-names-what-tells-its-gate`
  (decisions 3 and 7);
- decisions 1, 5, 8 and 9 as claims of their own.

## Risks / Trade-offs

- [A key stands for both kinds] While a key the policy names signs both
  the policy's moves and a person's, a channel that names no approvers
  lets main's CI job's key sign a move that waits on a person, against
  `a-channels-line-narrows-who-asks-and-never-widens-who-signs`. →
  A channel that names its approvers keeps the two apart, and the next
  two units bind each kind to an identity no key can stand for.
- [A move the gate made] A head with no asker kind counts through the
  channel's promoters, so an apply refuses one whose gate signer the
  policy no longer lets claim a promotion. → The migration keeps the
  gate's signer with `promotion` until each channel moves again.
- [A given consumer's older versions] A version that carries an
  acceptance and no promotion is refused under the given policy for a
  layout. → Each version the gate accepted and a channel took carries
  the gate's promotion, attached beside it.
- [A stolen key through main's workflow] It can move a channel the
  policy moves, such as `beta`, and reach the environments that follow
  it; it never moves a channel that waits on a person once the passkey
  unit lands, as the decision accepts.

## Migration Plan

- A policy file that names `acceptance` drops it from each signer's
  `kinds` and each `require`; the signer that moved channels as the gate
  keeps `promotion`, so its moves stay counted at each apply.
- A host's bindings file drops `[gate]`, and a flake that set
  `services.timber.settings.gate` drops it.
- Main's CI job adds `timber follow <version>` after `timber publish`,
  and runs `timber follow` where an `after` channel is to move.
- Chains, attached claims and old acceptances stay as written; nothing
  is rewritten. Rollback is the bolt's, since the bolt lands whole.
