# Design

## Context

See proposal.md for why. A layout's admission is `render::judge` in
`crates/timber-core/src/render.rs`. For a required promotion, it reads
each attached claim of the promotion's kind as a promotion about the
index (`Promotion::of`) and its kind by `check::kind`, then tells the
envelope with `verify::tell` through the signers the required claim
names, and counts it where a named signer made it. It asks no run, no
member and no build record. A promotion that names no kind is pushed to
`kindless`, whose words go beside the `Why::VersionWanting` refusal.

The one check of a move is `crates/timber-core/src/check.rs`:

- `check::signed` tells a move through the channel's list for its kind
  with `verify::tell_run`. It refuses a `person` move whose `Made` names
  no member with `Why::NotAMember`, inline.
- `check::ran` tests the run against the governed branch: a `ci` move
  made in a run on it, refused `Why::MoveRun` otherwise; a `person` move
  made in no run, refused `Why::PersonInRun` otherwise.
- `Judging::built` asks each artifact of the index, in its order, for a
  provenance of the version's revision that one of the promoters made in
  a run on the branch at that revision, through its private `unbuilt`.
  It refuses the first artifact wanting with `Why::BuildRecord`.

Apply, `timber follow` and `timber promote` reach these through
`ledger.rs` and `apply.rs`.

`render::locate` reads the version's index and keeps only the pinned
artifact. `RenderAsk` carries no branch. `CheckoutAsk` and `MissAsk`
each carry the branch that landed the revision that the sync or the
miss runs for, and `layouts` and `miss` build the `RenderAsk` from them.
The fake signer scripts a run with `in_run` or `forge_run` and a member
with `member`. It tells a member only through a listing that carries
the member's root.

The change rests on the accepted claims
`offering-is-never-trusting@54abecb2a71c`,
`a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943` and
`a-given-layout-admits-what-a-counted-move-reached@8c945631f065`. The
last says what a layout counts: a promotion by the asker's kind that it
names, a `ci` move only where it was made in a run on the governed
branch and each artifact of the version carries its build record, and a
`person` move only where a member signed it.

## Goals / Non-Goals

**Goals:**

- A layout counts a promotion as each apply counts its move, by the
  same functions, so the two never differ in what counts or in the
  words of a refusal.
- A version that a layout admits by no promotion other than such a one
  reads no more of the store than it does today.
- Every test that holds a version by a promotion attaches one that
  counts.

**Non-Goals:**

- A check of the move's signer against the channel's own promoters or
  approvers, of its cause's fit, of where it moves from, or of a bound
  channel's chain. A layout reads no channel's policy and no chain
  (`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).
- A change to the seams, to a claim's form, or to the refusal a layout
  answers. `Why::VersionWanting` keeps its fields, and only its words
  grow.

## Decisions

### 1. The layout calls the check's own tests of the member, the run and the build record

`check.rs` gives two functions in place of code that only its own
callers reach:

- `check::member(channel, asker, made)` answers the member test that
  `check::signed` makes inline today. A `person` move whose `Made` names
  no member is refused `Why::NotAMember`, naming the channel and the
  signer. `check::signed` calls it.
- `check::build_record(seams, branch, revision, promoters, artifacts)`
  answers what `Judging::built` and `unbuilt` do today, over a list of
  artifacts, each with its own claims, in the index's order. It refuses
  the first wanting with `Why::BuildRecord`. `Judging::built` calls it
  with its own artifacts.

`render::judge`, for a promotion that names its kind, tells the
envelope with `verify::tell_run` through the required claim's signers.
Where a named signer made it, the judge calls `check::member`, then
`check::ran` with the layout's governed branch, then, for `ci`,
`check::build_record`. The first refusal leaves the promotion counting
for nothing. Its words, the refusal's `Why` as text, join `kindless`'s,
which is renamed `uncounted`, with "; " as today.

Not taken: a second, layout-only copy of the tests in `render.rs`.
It would say the same thing in two places, and the two would drift. A
call to `check::signed` is not taken either: `check::signed` takes a
declared channel and its policy, which a layout does not read.

### 2. A layout's governed branch is the branch that its sync runs for

`RenderAsk` gains `branch`, the branch that landed the revision whose
policy judges the layout: `CheckoutAsk::branch` for a sync, and
`MissAsk::branch` for a render on a miss. Each is `--branch`, `main`
by default, as an apply's governed branch is. A `ci` promotion counts
only where the signer seam tells it as made in a run on that branch,
and the build record is asked on that branch. This is the layout's
reading of "the governed branch" in
`a-given-layout-admits-what-a-counted-move-reached`: the branch whose
landed head holds the policy that judges, as it is for an apply. Boom
holds it as a decision of its own, proposed by task 4.1.

Not taken:

- The publisher's governed branch. A consumer reads no claim that names
  it. A branch that a promotion's body or a run names is the word of
  the one that made the claim, which is what the check tests.
- Any branch, where the promotion's run and the build record's runs
  agree. It would count a listed promoter's move made in a run on
  `dev`, which each apply refuses.

A consumer whose governed branch has another name than its
publisher's counts no `ci` move. It fails closed, and a member's
`person` move still admits a version to it.

### 3. The build record is asked through the required claim's signers, at the promotion's revision

The layout asks each artifact of the version's index for a provenance
of the revision that the promotion's claim names. One of the signers
that the required promotion names must make it in a run on the
governed branch at that revision. Each signer is given the provenance's
kind, as `Judging::built` gives it to the channel's promoters. An
apply asks the same through the channel's promoters at the revision
the version's tag names. A layout reads neither, and the promotion's
claim names the revision that the tag names when the move is made.

`Located` gains `artifacts`, every artifact that the index names, in
its order, which `locate` reads already. `judge` reads the claims of
the artifacts other than the pinned one only when a `ci` promotion
counts by its signer and its run. So a version admitted by a `person`
move, or refused before its build record is asked, reads nothing more.
A store that cannot answer is the outer answer, and a claim list it
does not hold is unreadable, naming the digest, as the pinned
artifact's is.

Not taken:

- The signers that the layout's policy names for a provenance. A
  layout's policy may name none, and the build record is of the
  promoter's runs, as an apply asks it.
- The revision that each artifact's provenance names. It is the
  claim's own word, and it would count a provenance of any revision.

### 4. A person's move asks a member and no run, and no build record

A layout counts a `person` promotion where `check::member` and
`check::ran` count it. It asks no build record, as the claim
`a-given-layout-admits-what-a-counted-move-reached` says. An apply asks
the build record of a person's move only for a channel that is bound to
no other, and a layout does not read whether the publisher's channel is
bound.

A member is told only through a listing that carries the member's
root. So a person's move counts in a layout only through a consumer's
file that lists the member under a root that the file names, never
through the host's trusted signers. A host's trust table names a key
and no root.

### 5. A promotion that counts for nothing is named, one by a signer the claim does not name is not

The words beside `Why::VersionWanting` name each promotion about the
index that counted for nothing for its kind, its member, its run or its
build record, as `check::kind`, `check::member`, `check::ran` and
`check::build_record` word their refusals. A promotion that no named
signer made counts for nothing and goes unnamed, as today. The
refusal names the signers checked, and the store still holds the
promotion.

### 6. Test fixtures attach a promotion that counts

A test that holds a version by a promotion attaches one that counts as
its move, through one helper in each place that tests are written:

- In `tests/core/render.rs`, the conformance world and the unit tests
  of `crates/timber/src/commands`, the helper attaches a `ci`
  promotion, forged as made in a run on `main` at the version's
  revision. It also attaches to each artifact of the index a
  provenance of that revision by the same signer, made in the same
  run.
- A test of a person's move scripts its signer with the fake signer's
  `member` and lists it with its root.
- The binary tier's `cargo_served.rs` signs each promotion as a
  member's `person` move through the keyless stand-in's device, as
  `promote.rs` does. The consumer's file names the stand-in's root and
  the member. `cli.rs` and `serve.rs` use the fakes, forging the run and
  attaching the build record as the unit tests do.

A test about a promotion that counts for nothing keeps the promotion it
has and asserts the new words.

## Risks / Trade-offs

- [A consumer that holds versions by a host key's promotion, such as a
  laptop that moved a channel with its own key, refuses them at its
  next sync, and they leave its layout] → The refusal names the
  promotion and says that its move was made in no run. The projections
  page says what a layout counts. A version moved by main's workflow,
  or by a member's yes, is held again.
- [A consumer's governed branch has another name than its publisher's]
  → No `ci` move counts there, and the words name the run's branch and
  the consumer's. A member's move still counts. Decision 2 names what
  is not taken. The proposal names the later change that would carry
  the publisher's branch.
- [A `ci` move reads the claims of every artifact of the index] → It
  reads them only once the promotion counts by its signer and its run,
  and a store read of the pinned version's own artifacts is all it
  adds. The serving process's miss reads the same version that it
  asks.
- [`check::build_record` is now called with artifacts that a layout
  read, not with a `Judging`] → It takes the claims as given and reads
  none itself, so apply's call and the layout's give it the same input
  for the same version.

## Migration Plan

No claim is written again and no store changes. A layout that held a
version by a promotion that no longer counts drops it at its next sync,
named as refused. A rollback reverts the change's commits.
