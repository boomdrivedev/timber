# Design

## Context

See proposal.md for why. The one check of a move is
`timber-core/src/check.rs`. `signers_for` gives the list a move's
signer counts through for its kind: for `Some(Asker::Ci)` the
promoters, with a cause that fits; for `Some(Asker::Person)` the
approvers; and for `None` the promoters, as a host's move made before
the kinds were named. `may_sign` and `not_on` take the same
`Option<Asker>`. `signed` tells the envelope through that list, and
`ran` passes a move that names no kind without asking its run. Three
callers reach `signed` and `ran`: each apply (`apply.rs`, step 4), the
walk of a chain the keeper lacks (`ledger::kept`, which `timber follow`
and `timber promote` call), and a move's own check before it is
appended (`ledger::moved`, whose move always names its kind). Apply
asks for the version's build record where
`head_move.promotion.asker == Some(Asker::Ci)`.

A layout's admission is `render::judge`. It counts any attached claim
of the promotion's kind toward a required promotion by its signer
alone, whatever its body holds, and the layout tests attach promotions
whose body is `null`.

The seam's `Promotion` body holds `asker: Option<Asker>`, skipped where
none, so a body written before the kinds reads and writes back with the
same bytes, and its claim keeps its digest. Status, the carry of a
moved root, name repair and the ledger profile's suite read such
claims, and none of them reads the kind.

The rule rests on the accepted claims
`offering-is-never-trusting@54abecb2a71c` and
`a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`. Boom holds
it in words in two proposed versions, awaiting the person's accept:
`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause@f4c2bf4f7a76`
and `a-moves-kind-names-the-list-its-signer-counts-through@df300824ca72`.

Two other changes of this bolt touch the same code.
`a-members-passkey-yes-is-the-channels-move` makes `asked_by` optional
and leaves the kind as it is. `a-layout-counts-a-promotion-only-as-each-apply-counts-its-move`
makes a layout count a promotion through the whole check of its move,
which calls the function decision 1 adds.

## Goals / Non-Goals

**Goals:**

- One function reads a promotion's kind for every check, and refuses a
  promotion that names none, naming it.
- No list of signers is ever asked for a move that names no kind: the
  types say it.
- A claim that names no kind still reads, with the same bytes, wherever
  a chain or an index is read.

**Non-Goals:**

- A check of the head that a move moves from. `timber follow` and
  `timber promote` read the head for where the channel is, and count
  none of its signer, as before.
- A change to the body's form or to any claim a store holds.

## Decisions

### 1. One function reads the kind, and refuses none before the signature is told

`check::kind(envelope, promotion)` answers the promotion's `Asker`, or
refuses `Why::NoAskersKind` naming the channel and component the
promotion names, the digest of its envelope and the signer the envelope
names (its sole signature's, or none, as `signed` reads `claimed`
today). `signed` calls it first, before it asks `signers_for` or tells
the envelope through the signer seam. A move that names no kind counts
whatever signs it, so telling it would ask the signer seam, a key
service among its profiles, for nothing. The refusal's source is the
policy seam at `BOUND`, as every refusal of a move's signer is.

Not taken: a `None` arm in `signers_for` that refuses. `signers_for`
knows neither the claim nor its envelope, and `may_sign`'s callers
always name a kind. Not taken: `NotPromoter` with no promoters, which
would say the signer was checked against a list when no list was asked.

### 2. The checks take a kind, never an absent one

`signers_for`, `may_sign` and `not_on` take `Asker`, not
`Option<Asker>`. `signed` answers the kind it read beside the `Made` it
told, and `ran` and apply's build-record step take that kind, so no
caller reads `promotion.asker` to decide a check. The `(None, _)` arm of
`ran`, which passed a move that names no kind without asking its run,
goes with the type.

### 3. The body keeps its optional kind

`Promotion.asker` stays `Option<Asker>`, skipped where none. A required
kind would fail to read a body from before, so `Promotion::of` would
answer none for it: the chain would lose a claim that the ledger holds
and that a status, a carry and a repair read. That is unreadable in
place of refused, and timber never gives one in place of another
(`absent-refused-and-unreadable-are-three-answers`). Only the doc
comments change: the body that names no kind is no host's move, and
`Why::NotPromoter` names the policy's move alone.

### 4. The walk and the apply refuse through `signed`

`ledger::kept` already counts each walked link through `signed`, with
words naming the claim and the index it is attached to. A link that
names no kind is now refused there, and nothing is appended. Apply's
step 4 is refused there too, and records the refusal as the act
`apply` through the path that records every refusal of its step 4.
`ledger::moved` builds its own promotion naming its kind, so its check
never meets the refusal.

### 5. A layout counts a promotion only where it names its kind

In `render::judge`, for a required promotion, an attached claim of the
promotion's kind is first read as a promotion (`Promotion::of`: its
body a promotion's, about the index) and its kind read by
`check::kind`, before it is told. A claim whose body is no promotion's,
or whose kind is none, counts toward nothing. Where the required
promotion is then wanting, the `Why::VersionWanting` refusal keeps its
fields, and its words name each promotion that named no kind, in the
words of decision 1's refusal. The layout names the claim found wanting
as every other wanting version does (`a-layout-holds-only-versions-its-policy-satisfies`).

Not taken: counting the whole move in the layout, its signer for its
kind under the channel's policy, its cause and its run. That is the
change `a-layout-counts-a-promotion-only-as-each-apply-counts-its-move`,
which calls `check::kind` through `signed`.

### 6. Test fixtures name the kind the test's check counts

A fixture that makes a promotion that names no kind and then checks it
names a kind: `person` where its signer is among the signers a person's
move counts through and the channel is no channel an `after` makes, so
no run and no build record is asked; `ci`, with a cause that fits and a
signer scripted in a run on the governed branch, otherwise. A fixture
that only reads a chain, for status, a carry, the ledger profile's
suite, the command line's and the served page's status, keeps the kind
out: it shows a chain from before still reads. A layout fixture
attaches a promotion's body about the index naming `ci`, as
`end_to_end/cargo_served.rs` does, in place of a `null` body.

## Risks / Trade-offs

- [A store holds a channel whose attached chain has a claim from
  before the kinds, and the keeper holds none of it] → Every move of
  that channel is refused, naming the claim. No change is planned. The
  proposal names it out of scope.
- [The keeper's chain of a channel has a head from before the kinds] →
  Each apply of an environment on the channel is refused until a move
  names its kind. A person's move or the policy's moves from that head
  and counts on its own, since apply tests the kind of the head alone.
- [A bound channel's chain holds a promotion that names no kind] →
  `check::held_by` reads the bound channel's chain for the versions its
  promotions moved to, as status reads it, so such a promotion still
  holds the version it moved to, and the applied channel's head counts
  through its own kind. Counting it as holding nothing would refuse
  every move of the bound channel to a version its bound channel took
  before the kinds were named.
- [The layout's words name a promotion that a signer the policy does
  not name attached] → The words are beside the refusal, never in its
  reason, and name a claim the store holds. The refusal names the
  signers checked as before.

## Migration Plan

No claim is written again and no store is changed. A channel whose
head names no kind needs a move that names one before an environment on
it applies. A rollback reverts the change's commits.
