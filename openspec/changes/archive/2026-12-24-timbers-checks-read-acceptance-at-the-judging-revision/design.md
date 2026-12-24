# Design

## Context

See proposal.md for the motivation. The change builds on
`timbers-landing-seam-reads-the-revision-that-judged-a-landing`, which
gives the core a `landed::Judging`, the judging revision of a `Landed`,
and lets `policy_at` read at either through the trait `At`.

- The one judgment of a move is `crates/timber-verify/src/check.rs`, which
  `timber_core::check` names again. `check::Judging::read` reads
  `[acceptance]` at the head and tells each artifact's making. `judge_own`
  then asks the claims each version requires and the channel's own, by one
  set of declarations read at the head. The policy's move, a person's move
  and an apply all call it. `check::Judging`, a version read for a check, is
  another type than `landed::Judging`.
- The judgment reads through a view, `checking::Checking`. Its `Versions` is
  `timber_core::check::Gathered` where timber has the repository, and
  `timber_verify::followed`'s records where a follower has the signed
  records alone.
- `timber_core::check::locate` asks the landing about the version's revision
  and drops the answer, which holds the judging revision.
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
`check.rs`. The command `timber check` reads a checkout and judges no move.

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
- What a follower of another drive reads stays as it is
  (`crates/timber-verify/src/followed`): `[acceptance]`, the declarations
  and each signer at the newest policy record. A record names no judging
  revision, and a change of its own mends that.

## Decisions

### 1. A check keeps the landing of the version's revision

`check::Located` carries the `Landed` that `locate` already asks for. The
`Versions` view gains `judging`, the version's judging revision, and
`landed`, a revision a move names once the landing says it is landed. Both
answer none by default, so `followed`, which has no landing to ask, is as it
was. `Gathered` answers both.

`Judging::read` reads `Audience::Acceptance` with `policy_at` at the judging
revision, or at the landed head where the view answers none. An absent
policy requires no claim, as today. Any other answer that is not a yes ends
the check as the seam gave it. `check::Judging` gains `acceptance_at`, the
revision read. Its `policy_at` stays the landed head, which the promotion
records.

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
and an empty list where there is none. The reading of the policy file,
`policy::Parsed` in `timber-verify`, answers its `written` list, and the
binary's profile asks it at the revision.

The policy for a layout already carries the same list. It is not used
here, since an unreadable `[layout]` would then stop every check of a
move, and since the fake answers that audience only where a test sets it.

The fake answers the signers a test sets, and otherwise the union of the
signers in the policies it holds for the revision, so a test that sets
only requirements reads as a policy that lists the signers they name.

### 4. One value says which entry counts a claim

A new module `crates/timber-verify/src/entries.rs` holds `SignerEntries`:
the entries at the landed head, and for each move that counted claims of
the version, the digests it names and the entries at its revision. Its
one question is `of(names, envelope)`: the entries for the signers named,
at the revision of the move that counted that envelope, else at the head,
passing over a name with no entry there.

`names` is a requirement's signers with the revision it was read at. A
requirement carries each signer's entry as that revision gives it, so where
the entry is wanted at that same revision it is the one carried, and the
policy is asked its signers only at a revision that no requirement was read
at. For a version whose acceptance is read at the landed head, the policy
is asked no signers.

- A new move makes it from the head alone.
- An apply adds the head promotion's `policy`. `Asked.counted` and
  `Reading.counted` become `Option<&Satisfied>`: the digests and their
  revision together, so no caller can hand one without the other. Where the
  view has no landing to ask, as a follower's has none, the digests count
  through the head's entries.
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
claim reads the channel's own claims there. So `timber verify --policy
channel:<name>` answers by the channel's claims at the merged head. The
channel named alone is then resolved against the head's list too.

For the entries, verify reads the chain of each channel the head lists
for the component, and takes each promotion to this version's index. A
promotion says which revision counted a claim, and a chain can hold a
forged one, so verify takes it only where its signature counts through
the same functions an apply uses: `check::signed` and `check::ran` for
the policy's move, and `counted::signed` and `check::ran` for a person's.
A promotion refused there is passed over. One that a seam cannot read
ends verify unreadable. The newest move by its moment comes first, then
the head's order of channels.

Verify reads the chains, and the signed policies that count a person's
move, as `timber policy` reads them: as last read where the store answers
so. It is a read and moves nothing.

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

### 8. A version is held to the policy its provenance names

A provenance will name the policy its publish was judged by, as a second
entry of SLSA's `buildDefinition.resolvedDependencies`, beside `source`:

```json
{ "name": "policy", "digest": { "sha256": "<the policy file's digest>" } }
```

It names the policy file at the judging revision, or at the version's own
where the landing names none, which is the file `[acceptance]` is read
from. `timber-signs-each-claim-under-a-type-that-stays` writes it, later.
Nothing writes it yet, so a version published until then passes.

`provenance::policies` reads each entry named `policy` out of a provenance's
body, `body.buildDefinition.resolvedDependencies`, where that change puts
SLSA's predicate. Before it asks any claim, `judge_own` tells each
provenance of the version's revision that names a policy through the signers
of each provenance required. Where one counts, its digest is held against
the policy file's at `acceptance_at`, which `Policy::signed_over` answers.
Where the two differ, the version is refused: `WhyWanting::OtherPolicy`,
with the signer and both digests in its words. An entry that names no
SHA-256 digest is refused the same way, since it cannot be held to
anything. The policy is asked its digest only where a provenance names one.

- Such a version is refused and never waited on, on any channel. A later
  report or a longer soak mends nothing.
- A second provenance that names no policy does not save it. The ruling
  refuses the version, not the one claim.
- `timber verify` tells who made each claim and judges no version, so it
  does not hold the two together.
- A follower's check reads no judging revision, so it does not hold them
  together either.

## The code this change meets

Read at `735f202b4`, the bolt's head.

- **The judgment, `landed`, `soak` and `told` are in `timber-verify`,** and
  so is the reading of the policy file (`policy::Parsed`). `timber-core`
  names each again. `in_force.rs`, `verify.rs`, `apply.rs`, `promotion.rs`,
  `follow.rs` and `after.rs` are the core's.
- **`NamedSigner` has `installations`,** the installations its reports
  count for, and `tell_run` asks `may_report`. `SignerEntries` hands on
  whole entries, so the head's or the move's list applies, and a soak's
  report is told through `tell` as well.
- **`Policy` has `workflow()`,** and seven implementors: the fake,
  `PolicyFile`, `Parsed`, and `Judged`, `TimbersOwn`, `OneUnreadable` and
  `Watched` in tests.
- **`Policy` has no `older()` here.** The change
  `timber-refuses-a-key-that-it-does-not-know` gives it on another bolt:
  the same policy, which leaves out and names a key that timber does not
  know, where a plain read refuses the file. Whichever of the two bolts
  lands second makes each read of this change at a revision that is not the
  landed head take `older()`, and its answers carry `unknown_keys`. Those
  reads are `[acceptance]`, the declarations and the policy's digest at the
  judging revision, the signers at a move's revision, and verify's and
  `timber policy`'s of the same.
- **`apply` reads the whole policy at the head first** (`reading.rs`,
  `Stated::at`), `[acceptance]` among it. It stays: it refuses a policy
  that a later version will be judged by, and it judges no version.
- **`apply` reads the settings that name outputs at the judging revision**
  (`output_settings.rs`). `Gathered::judging` answers that revision once for
  the version, and the check of the move reads acceptance at the same answer.
  That module reads an installation's settings and nothing of `[acceptance]`
  or `[signers]`, so each has one reader.
- **`publish.rs` records the landing's own policy** with its acceptance, at
  the landing's own revision. It stays.
- **`after.rs`'s `newest_of` drops a reporter that may not report** an
  installation, by the head's list. It stays.
- **The command `timber check`,** with the spec `policy-check`, stays.
- **A crate's lint is its type check too:** no project has a task
  `typecheck`.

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
- [A follower reads `[acceptance]` at the newest policy record, so it can
  answer otherwise than the publisher's check] → It did before, for the
  same reason, and a change of its own mends it.
- [A version whose signer was renamed in `[signers]` after it landed
  counts for no new move] → The refusal names the missing signer. A
  landing that lists the old name again, or a new version, mends it.

## Migration Plan

Nothing stored changes, and no policy file needs an edit. A version
published before is judged at the judging revision its landing names, or
at its own. A promotion made before names the revision and the claims an
apply needs. Going back to an older timber reads acceptance at the head
again and loses nothing.
