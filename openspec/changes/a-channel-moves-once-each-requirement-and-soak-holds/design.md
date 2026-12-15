# Design

## Context

See proposal.md, "Why". The tree at the bolt's head, `ddc214fb`:

- The policy file profile, `crates/timber/src/profiles/policy/file/mod.rs`,
  reads a `require` entry as `Entry { kind, check, signers }` with unknown
  keys refused, for `[acceptance]`, `[layout]`, `[upstream]` and each
  channel's table alike. `claims_of` refuses a `report` by name, since an
  entry has no key for its installation, and builds every claim with no
  installation. `channel_policy` appends, for a channel an `after` makes,
  one required report of each installation it comes after. An
  installation's table holds `channel`, `policy`, `after`, `target`,
  `runs`, `address` and `approvers`; a made channel's own claims come
  only from a line under it.
- The seams' `RequiredClaim` is `{ kind, check, installation, signers,
  asked_of }`. `DeclaredChannel::moves_on_publish()` is an auto channel
  that comes after no installation, and `moves_on_reports()` one an
  `after` makes. A promotion's `Cause` is `Publish { revision, index }` or
  `Reports(Vec<Digest>)`. A test claim is a claim of kind `test` with no
  body type: any test by a named signer counts.
- The core's check, `crates/timber-core/src/check.rs`, judges a version
  through `Asked`, which names no moment. `found` matches a required
  report by its installation among the claims attached to the version,
  and every other kind by its kind, revision and signer alone.
  `signers_for` fits a publish cause to `moves_on_publish()` and a
  reports cause to `moves_on_reports()`.
- `timber follow <version>` (`follow.rs`) moves each channel for which
  `moves_on_publish()` holds; `timber follow` with no version
  (`after.rs`) moves each channel an `after` makes to the index every
  installation it comes after last reported, or answers it `Held`. A
  wanting claim refuses the channel, and the refusal is recorded.
- A report's body names the version, the index, `converged_at`, RFC 3339
  on the target's clock, and `at`, the apply's moment; the newest report
  is ordered by `at` (core.50). A refused apply is recorded as a refusal
  of the act `apply` naming the installation and its refusing source; an
  unreadable one records nothing. A move back is a promotion like any
  other, whose `to` version is older than its `from`.
- The drive store writes each policy as one `v3.Declared` event, each
  required claim as its kind, check, installation and signers. The
  pinned schema set holds versions 1 to 3 of timber's store.

The planner ruled, on the design agent's ruling, that this change writes
nothing new to the drive store: the unit
`timber-writes-each-installations-agents-rules-into-declared`, amended,
moves the writer to `v4.Declared` with each claim's suite and
`soak_time` once a stable set publishes version 4.

## Goals / Non-Goals

**Goals:**

- A channel's policy names a suite passed on an installation and a soak,
  in the file's words of
  `a-soak-names-an-installation-and-a-duration-in-timber-and-weir@c2ed5f85839f`
  and `a-canary-waits-for-the-first-installations-smoke-check-and-soak@1b3a13c5fe48`.
- One reading of a soak in the core, used by every check
  (`a-soak-counts-the-versions-after-it@9e5381c9d3d0`).
- `timber follow` with no version moves each auto channel bound to
  another once every requirement holds, so the cloud's timer and a
  repository's own schedule need run nothing else
  (`stable-moves-once-every-requirement-of-its-policy-holds@bb007d2658f0`,
  `the-cloud-starts-the-timber-job-when-a-channels-soak-is-due@5a85ed02be81`).

**Non-Goals:**

- The drive store's events, tables and pinned schema set: no field, no
  version and no pin moves.
- Signing a test claim, a number of approvals, the card and `timber
  status`'s waits, as proposal.md's "Out of scope" says.

## Decisions

### 1. Two requirement kinds in the one `require`

A suite passed on an installation is a `test` entry with `suite` and
`installation`; a soak is a `report` entry with `installation` and
`soak_time`, the form the accepted decision gives. `Entry` gains the
three keys. `claims_of` answers them in a channel's table and in an
installation's `require`, and refuses each, naming the table and the
key, in `[acceptance]`, `[layout]` and `[upstream]`, whose claims are
judged at a publish, before any installation runs the version. A test
naming an installation, or a soak, in the table in force of an auto
channel bound to no other is refused naming the table, since that
channel takes each publish at once (`moves_on_publish()` and no binding).
The installation each names is one the file declares in the channel's
component, whichever channel it follows. A `report` naming no
`soak_time` stays refused, its words naming `soak_time`.

- Not taken: a kind `soak` of its own. The accepted decision writes a
  soak as a report with `soak_time`, and version 4 of the store does too.
- Not taken: a list `soaks` beside `require`. The policy lists a soak
  among a channel's requirements.

### 2. `check` on a verdict alone

An entry naming `check` on any kind but a verdict is refused naming the
table, the kind and `check`. `found` reads a check for a verdict alone,
so the key was read and ignored, and the store's version 4 holds it on a
verdict alone.

- Not taken: dropping the check silently when the policy is written. The
  file would say what nothing reads.

### 3. A soak time is text in its written form

The seams gain `SoakTime`, text matching `^[1-9][0-9]*[mhd]$`, made only
by its `parse`, read back from JSON through the same check, answering
`seconds()`, a day 24 hours. It is answered as written, `"48h"` and not
`"2d"`, so `timber policy`, the wait's words and a later store event say
what the file says. A `Suite` is a text type of one character or more,
like `Check`. `RequiredClaim` gains `suite: Option<Suite>` and
`soak_time: Option<SoakTime>`, each left out of its JSON where none.

- Not taken: seconds in the seam. The file and the answer would name one
  wait two ways.
- Not taken: humantime's forms, such as `1h30m`. The person chose one
  form for every `soak_time`.

### 4. A test claim's body, in timber's form with in-toto's result words

The seams gain `TestResult { result, suite, installation }`, read from a
test claim's body by `TestResult::of(&Claim)`, none for a body of
another form, like `Link::of`. `result` is `PASSED`, `WARNED` or
`FAILED`, in-toto Test Result's words; a test passed only at `PASSED`.
`found` counts a test toward a required test only where it passed and
names the suite and the installation the requirement names, where it
names them. So a required test with neither now counts only a passed
test, a narrowing no repository feels, since none writes a test claim.

- Not taken: in-toto's Test Result predicate now. Moving a claim's
  predicate is the change of `timbers-claims-move-to-the-catalogued-kinds`,
  and its predicate names no installation; the words of `result` carry
  over.
- Not taken: `WARNED` as passed. A suite that warned is one a person
  reads before stable moves.

### 5. An installation's `require` and `soak_time`

An installation that makes a channel, manual or naming `after`, may name
`require`, entries in a channel's form; its channel requires them first,
then a line under it, then, for one an `after` makes, its installations'
reports. `require` on an installation that makes no channel is refused
naming the table, since the channel it follows names what a move into it
requires. An installation naming `after` may name `soak_time`, and its
channel's report of each installation it comes after then carries that
soak time. `soak_time` with no `after` is refused naming the table.
`Made` carries both, and `channel_policy` writes them.

- Not taken: refusing a `require` on the installation beside a line
  under its channel. Both read as the channel's own claims, in order.
- Not taken: `require` on an installation that follows a channel
  directly. It makes no channel to hold the claims.

### 6. One reading of a soak: `crates/timber-core/src/soak.rs`

`soak::judged(seams, policy at the head, installation, component,
version, soak time, at)` answers `Holds { report }` or
`Wanting { ran }`, or unreadable:

1. The installation's reports, from the drive store, counted through the
   signers the policy lets claim a report, with an apply's moment at or
   before `at`.
2. Its ends at or before `at`: each refusal of the act `apply` naming
   the installation and its component whose source's seam is the target,
   a failed apply; and each promotion of the channel it follows, its own
   where it has one, whose `to` version is older, by semantic version,
   than its `from`, a move back.
3. Its start: the first counted report, by its apply's moment, after the
   last end, naming the version or a later one by semantic version; the
   time is that report's `converged_at`, read with `jiff`. A
   `converged_at` that does not parse makes the soak unreadable naming
   the report.
4. It holds where `at` minus the start is at least the soak time, met by
   that report; otherwise it is wanting, `ran` the seconds since the
   start, or none where no report started it.

A refusal that the check gave, or that a binding or the history gave,
ends no soak: the installation ran nothing wrong. An unreadable apply
records nothing and ends none. timber-core takes `jiff` from the
workspace, as timber-verify does.

- Not taken: a soak of one version's run alone. A repository that lands
  each day never moves stable (`a-soak-counts-the-versions-after-it`).
- Not taken: ordering the reports by `converged_at`. The apply's moment
  orders them (core.50); the target's time only times the soak.

### 7. Each check judges as of a moment

`Asked` gains `at`: the act's moment for the policy's move and for a
person's move at its ask, and the moment the head's promotion names at
an apply and at a person's move recorded. `Judging::judge` hands it to
`found`, which judges a soak through decision 6 once for the version's
index, satisfying the requirement for every artifact, and a test as an
attached claim. The policy's move reads a soak's reports, the chain of
the channel its installation follows and the refusals from the drive
store's source: the reports as `acted_reports` does, the chain as a
move reads its own, and the refusals under the drive store's read
(`DriveStore::read`), as the record of a publish asks it, since the
refusals answer carries no read of its own. Any of them as last read
makes the soak unreadable naming the drive store. Any other check takes
them as last read, as it takes a bound channel's chain.

- Not taken: a read state on the refusals answer. `DriveStore::read`
  already says how a refusal answered meanwhile was read, and the seam
  and every profile stay as they are.

- Not taken: judging at an apply as of the apply. A failed apply after a
  move would refuse every later apply of a version that counted.
- Not taken: trusting the move's counted claims at an apply. The check
  judges the version under the policy at the landed head, as every
  check does.

### 8. How a channel moves, in the channels answer

`DeclaredChannel` gains `soak_time`, the soak time its installation
names for a channel an `after` makes, none otherwise, left out of its
JSON where none. `moves_on_reports()` becomes an `after`'s channel with
no soak time, and `moves_on_requirements()` an auto channel bound to
another that an `after` makes with a soak time, or that comes after no
installation. The core reads which channels move from these alone
(`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).

- Not taken: the core reading the channel's required claims to tell how
  it moves. The channels answer says how each channel moves.

### 9. The move on requirements, in `after.rs`'s `follow`

`timber follow` with no version also takes each channel for which
`moves_on_requirements()` holds, each after the channel it is bound to
where that one moves in the same run:

1. For an `after`'s channel, where every installation it comes after
   last reported one index older than the channel's head, it moves back
   to it, as today, its cause the reports.
2. Otherwise its candidates are the versions its bound channel's chain
   moved to, newer by semantic version than the one it is at, each once,
   newest first. Each is checked as every move is: its signer through
   `signers_for` with the cause of requirements, `held_by`, and judged
   as of the act's moment. The first counted is moved, its promotion
   naming as its cause the bound channel's promotion to it, then each
   claim that met a requirement of the channel's own, in the policy's
   order, a soak's by the report that started it.
3. Where none counts, the channel waits on the newest candidate. Where
   there is none, it is there already, or unanswered where it is empty.

A move on reports, of an `after`'s channel whether its installation
names a soak time or not, judges each soak the channel requires as a
report of its installation where it moves back, to a version older
than the one it moves from (`check::back`, the reading of a move back
that a soak's end reads too), and as a soak where it moves forward
(`check::for_cause`). The policy's move and an apply's check of the
move read it alike, so a channel an `after` makes with no soak time
whose `require` names a soak waits on it moving forward, as decision 10
says, and follows its installations back at once.

- Not taken: refusing a soak in the `require` of a channel an `after`
  makes with no soak time. A canary may soak on an installation other
  than those it comes after, and decision 10 already answers its wait.

`Cause` gains `Requirements(Vec<Digest>)`, `{ "requirements": [...] }`.
`signers_for` fits it to a channel for which `moves_on_requirements()`
holds, and `Why::CauseUnfit` words it as "the requirements" and their
digests. A promotion's envelope is carried whole, base64, by the
`Promoted` event, and the cloud reads no cause from it, so the store
needs no new version.

- Not taken: judging only the bound channel's head. On a repository that
  lands each day, its head's soak never holds.
- Not taken: `Cause::Reports` for these moves. The bound channel's
  promotion and a test are no reports.

### 10. A channel that waits

The seams gain `Waits { version, index, wanting, ran }`, `wanting` the
required claim, `ran` a soak's seconds or none, with words such as
"waits for 1.4.3: soak of staging for 48h, which ran 20h". The core's
`After` gains `Waits(Waits)`. On the move on requirements every wanting
claim waits. On a publish and on reports a version wanting a test naming
an installation, or a soak, waits, and one wanting any other claim is
refused and recorded as today. A wait signs, appends and records
nothing, and `render::worst` reads it as 0.

A soak found wanting where the check refuses, at an apply or at a
person's move, names what a wait names: `Why::Wanting` gains `suite`,
`soak_time` and `ran`, each left out of its JSON where none, and its
words name a test's suite on its installation and a soak's soak time
and time run. A refusal is recorded by its words alone, so the drive
store's events do not change (decision 11).

- Not taken: refusing and recording each run. The cloud's timer and a
  repository's schedule run `timber follow` each time a soak may be due,
  and the store would hold the same refusal each run.
- Not taken: waiting for every wanting claim on a publish. A publish is
  judged once, and its refusal is what the page and S5 read.

### 11. The drive store records each policy as it does

`DeclaredPolicy::of` maps each `RequiredClaim` to its `PolicyClaim`
without a suite or a soak time, so `v3.Declared` holds a soak as a
report of its installation and a test with its installation, and a
policy that differs only in a suite or a soak time is not written again
(`declares_the_same`). This is the planner's ruling; the amended
`timber-writes-each-installations-agents-rules-into-declared` writes
both at version 4.

### 12. The words

`timber policy` words a test `test of <suite> on <installation>`, a
report of an `after`'s installation `report of <installation>`, and a
soak `soak of <installation> for <soak time>`, each by its signers, the
built artifacts' suffix as today. `timber follow` prints a wait as
`<channel> waits for <version> (<index>): <requirement>`, and for a soak
`, which ran <time>` or `, which no report started`. The self-hosting
guide's "The channels" and "The policy's move", and the targets guide's
"An installation after another", say the same.

### 13. Boom receives the decision

This change proposes one decision,
`timber-follow-moves-each-auto-channel-bound-to-another-once-every-requirement-holds`,
binding timber: decisions 4, 6, 9 and 10 with the paths not taken,
citing `stable-moves-once-every-requirement-of-its-policy-holds`,
`a-soak-counts-the-versions-after-it`,
`a-soak-names-an-installation-and-a-duration-in-timber-and-weir` and
`a-canary-waits-for-the-first-installations-smoke-check-and-soak`.

### Claims relied on

Beside those named above: `a-channel-move-is-signed-by-whoever-makes-it`,
`a-channel-moves-only-from-the-version-it-is-at`,
`the-core-starts-nothing-after-an-offer-or-a-landing`,
`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`,
`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`,
`a-claim-counts-only-through-a-signer-the-policy-names`,
`timbers-fakes-read-a-fixed-moment-and-the-suite-paces-its-waits` and
`a-rule-over-every-input-is-one-property-test`.

## Risks / Trade-offs

- [A target's clock skews a soak's start] → The soak reads its start
  from the target, as `a-soak-counts-the-versions-after-it` says; a
  start after the moment judged reads as none run, never as negative.
- [A timber or a page built before this change reads a promotion whose
  cause is `requirements`] → It reads no promotion of that body. Each
  host runs the version that writes it before a repository names a
  requirement that moves on it, as a host took the reports cause.
- [Many candidates judged each run] → Only versions newer than the
  channel's head that its bound channel held, newest first, stopping at
  the first counted.
- [The cloud reads a soak as a plain report until the store's version 4]
  → It times no soak until then, and the repository's own schedule runs
  `timber follow`, as the decision on the cloud's timer allows.
- [A soak's report is about a later version's index] → The cause and
  the counted claims name it by its digest, and it stays attached to its
  own index.

## Migration Plan

No file of the family writes a suite, an installation on a test, a soak,
`check` on a kind other than a verdict, or an installation's `require`
or `soak_time`, so nothing reads unreadable. No event, table or pin
changes. After this lands, the person accepts the decision in Boom.
