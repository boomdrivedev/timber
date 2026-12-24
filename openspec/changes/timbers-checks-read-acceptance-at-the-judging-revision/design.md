# Design

## Context

See proposal.md for the motivation. The change builds on
`timbers-landing-seam-reads-the-revision-that-judged-a-landing`, which
gives the core a `landed::Judging`, the judging revision of a `Landed`,
and lets `policy_at` read at either through the trait `At`.

- `check::Judging::read` finds a version, reads `[acceptance]` at the
  head, and tells each artifact's making. `judge_own` then asks the claims
  each version requires and the channel's own, by one set of declarations
  read at the head. The policy's move, a person's move and an apply all
  call it. `check::Judging`, a version read for a check, is another type
  than `landed::Judging`.
- `check::locate` asks the landing about the version's revision and drops
  the answer, which holds the judging revision.
- A promotion's `policy` names the revision its channel's policy was read
  at and the digest of each claim that satisfied it. So the revision that
  counted a claim is already recorded.
- Each `RequiredClaim` carries its signers' whole entries, resolved at the
  revision the claim was read at. The policy seam has no answer that gives
  an entry by a signer's name at another revision.

The accepted claims that bind this change:

- `each-check-of-a-move-works-out-the-acceptance@815222236eb9` says which
  revision each part is read at.
- `the-policy-is-read-from-a-landed-revision@8dc9c8ac3849` is the accepted
  version of the claim that the work order names at `8d7c35e05ae1`. The
  two say the same of a check and of verify.
- `the-policy-names-the-artifacts-each-claim-is-asked-of@4376f882d3f7`,
  `a-lapsed-signers-signature-is-made-and-expired@80543c133002`,
  `verify-reads-a-key-service-signers-public-half-from-the-policy@9996167e8828`
  and `offering-is-never-trusting`.

"timber check" in the work order means the check of a move, in
`check.rs`. The command `timber check`, which `origin/main` has and this
branch does not, reads a checkout and judges no move.

## Goals / Non-Goals

**Goals:**

- One place works out which entry a claim is counted through, for a new
  move, an apply and verify.
- A claim read at one revision is never asked by another revision's
  declarations.

**Non-Goals:**

- No stored record, claim or promotion changes form.
- The order of a check's steps stays, and so does what it reads of the
  store and the drive store.

## Decisions

### 1. A check keeps the landing of the version's revision

`check::Located` carries the `Landed` that `locate` already asks for, and
`Judging::read` reads `Audience::Acceptance` with
`policy_at(policy, &landed.judging(), ..)`. An absent policy requires no
claim, as today. Any other answer that is not a yes ends the check as the
seam gave it. `check::Judging` gains `acceptance_at`, the revision read.
Its `policy_at` stays the landed head, which the promotion records.

A landing that names no judging revision is judged at its own revision,
which `Landed::judging` already answers. A trailer that cannot be trusted
makes the landing's answer unreadable before the check reads anything.

Reading the judging revision from the drive store's record of the publish
is not taken: the record is the publisher's word, and the landing commit
is the branch's.

### 2. Each claim is asked by its own revision's declarations

`judge_own` works out `Declared` twice: from the declarations at
`acceptance_at` for the claims each version requires, and from those at
`policy_at` for the channel's own. Each is read only where one of its own
claims is a verdict of a check, as today, and one read serves both where
the two revisions are the same. `asks`, `of_a_task` and
`of_another_components_task` take the `Declared` of the claim's own side.
A soak's installation is looked up at the head, since only a channel
requires a soak.

One merged set of declarations is not taken: a task that moved from one
output to another would then ask both.

### 3. The policy seam answers its signers

`Policy::signers(revision) -> SeamResult<Vec<NamedSigner>>` answers every
signer the policy names, as each other answer of the revision carries it,
and an empty list where there is none. The policy file's profile answers
its `written` list.

The policy for a layout already carries the same list. It is not used
here, since an unreadable `[layout]` would then stop every check of a
move, and since the fake answers that audience only where a test sets it.

The fake answers the signers a test sets, and otherwise the union of the
signers in the policies it holds for the revision, so a test that sets
only requirements reads as a policy that lists the signers they name.

### 4. One value says which entry counts a claim

A new module `crates/timber-core/src/entries.rs` holds `SignerEntries`:
the entries at the landed head, and for each move that counted claims of
the version, the digests it names and the entries at its revision. Its
one question is `of(names, envelope)`: the entries for the signers named,
at the revision of the move that counted that envelope, else at the head,
passing over a name with no entry there.

- A new move makes it from the head alone.
- An apply adds the head promotion's `policy`. `Asked.counted` becomes
  `Option<&Satisfied>`: the digests and their revision together, so no
  caller can hand one without the other.
- Verify adds each move that counts (decision 6).

The move's revision is checked with `Landed::check` before anything is
read there. Where it is the head, the head's entries serve.

Every telling of a claim in a check goes through it: `made`, `found`,
`offerers`, and the soak's reports, for which `Soaking` takes the names
and the `SignerEntries` in place of a list of entries. The digest looked
up for a verdict is the carried verdict's own envelope, as
`policy.claims` names it. `counted` still says which expired claims count.

The requirement read at the judging revision gives the names, the kind,
the check and the artifacts asked. Only the entry comes from elsewhere,
so a signer the head adds under a name the requirement does not hold
counts for nothing.

The channel's promoters and approvers, and the build record that the
promoters sign, stay read at the head as today. They sign the move and
are no required claim.

### 5. A refusal says when the head dropped the signer

`WhyWanting` gains `Unlisted { signer, revision }`, answered where no
claim came nearer and the head has no entry for a name the requirement
holds. Its words are "the policy at <revision> lists no signer <signer>".
Without it, a person reads that no claim is attached while the store
shows one. `Why::Wanting`'s JSON keeps its form, since the reason is said
in its words alone, as an expired signer's is.

### 6. Verify reads the same way, and believes only a move that counts

`verify` reads the policy at `landed.judging()` for acceptance, a layout
and upstream packages. A publish already reads its layout policy there.
A channel's policy it reads at the landed head, because the accepted
claim reads the channel's own claims there. The channel named alone is
then resolved against the head's list too.

For the entries, verify reads the chain of each channel the head lists
for the component, and takes each promotion to this version's index. A
promotion says which revision counted a claim, and a chain can hold a
forged one, so verify takes it only where its signature counts through
the same functions an apply uses: `check::signed` and `check::ran` for
the policy's move, and `counted::signed` and `check::ran` for a person's.
A promotion refused there is passed over. One that a seam cannot read
ends verify unreadable. The newest move by its moment comes first, then
the head's order of channels.

Verify counts a person's move with the signed policies as `timber policy`
reads them, as last read where the store answers so. It is a read and
moves nothing.

Trying the head's entry first and a move's after is not taken: a key
listed again under one name would then count claims by two keys at once.

`Verified` gains `policy_at`. The absent answer names the same revision.

### 7. `timber policy` shows the acceptance a move is judged by

`in_force` reads acceptance at the head's `landed.judging()` and gives
each claim its signers' entries at the head, by `SignerEntries` from the
head alone. That is what a new move to the head's own version is judged
by, which is what the work order asks for. No accepted claim says which
revision this command shows, so the choice stands here. `InForce` gains
`acceptance_at`.

The text keeps the line `acceptance` where the two revisions are the
same. Otherwise it is `acceptance, read at <revision>, which judged
<head>`. An absent answer names the revision. A claim whose signers the
head no longer lists prints the words the command already has for no
signer. An unreadable `signers` answer is the acceptance part's answer
alone, and the other parts stand.

Showing the head's own `[acceptance]` beside it is not taken: it judges
no version yet, and the file in the tree shows it.

## What differs at origin/main

Read at `5ed68543a`; the branch's merge base with it is `f6535d52a`. The
bolt takes main in before the build, so a builder checks these again,
by name:

- **Unchanged there:** `check.rs`, `in_force.rs`, `landed.rs`,
  `declared.rs`, `promotion.rs` and `follow.rs` of the core.
- **`NamedSigner` has `installations`,** the installations its reports
  count for, and `tell_run` asks `may_report`. `SignerEntries` hands on
  whole entries, so the head's or the move's list applies. Check that
  each new `NamedSigner` in a test names the field, and that the fake's
  union joins it as `merged` does there.
- **`Policy` has `workflow()`.** Check that each implementor of `Policy`
  has both it and `signers`.
- **`apply` reads the whole policy at the head first** (`reading.rs`,
  `Stated::at`), `[acceptance]` among it. Leave it: it refuses a policy
  that a later version will be judged by, and it judges no version. Check
  that the head's promotion still reaches `Asked.counted`.
- **`publish.rs` records the landing's own policy** with its acceptance.
  Leave it at the landing's own revision.
- **`after.rs`'s `newest_of` drops a reporter that may not report** an
  installation. Check that the soak does so through `tell` as well.
- **The command `timber check` exists,** with the spec `policy-check`.
  Leave both.
- **Specs:** main adds requirements to `command-line`,
  `conformance-suite`, `installation-apply`, `seam-contracts` and
  `seam-fakes`, and changes none that this change modifies. Check with
  `moon run root:changes` after the take.
- **The site:** check the text of each page that task 6.1 names again.

## Risks / Trade-offs

- [A landing that tightens `[acceptance]` no longer stops a version
  already landed] → It is what the accepted claim asks. A channel's own
  `require` binds at once, and dropping a signer stops each new move.
- [Until sluice writes the judging revision, a landing that adds a check
  is judged by its own `[acceptance]`] → The version is judged at its own
  revision, as the accepted claim says, and no worse than at the head.
- [A stolen promoter key could name an old revision in a move, so that a
  dropped signer counts again] → The head drops that promoter too, and a
  move by it then counts nowhere.
- [Verify reads a chain for each channel of the component] → It reads
  them from the drive store it already asks for the version's record, and
  checks only the promotions to this index.
- [A version whose signer was renamed in `[signers]` after it landed
  counts for no new move] → The refusal names the missing signer. A
  landing that lists the old name again, or a new version, mends it.

## Migration Plan

Nothing stored changes, and no policy file needs an edit. A version
published before is judged at the judging revision its landing names, or
at its own. A promotion made before names the revision and the claims an
apply needs. Going back to an older timber reads acceptance at the head
again and loses nothing.
