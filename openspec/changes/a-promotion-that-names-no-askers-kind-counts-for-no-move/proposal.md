# Proposal

## Why

Each check of a move counts a promotion whose body names no asker's
kind through the channel's promoters, as a host's move made before the
kinds were named. A signer on a channel's promoters, such as main's
workflow, can so sign a move that a check counts with no test of its
kind: a move of a channel that waits on a person, made in any run or in
none. A move that waits on a person is signed only by that person, and
a build anywhere but main's workflow never moves a channel
(`offering-is-never-trusting@54abecb2a71c`); a channel move is signed by
whoever makes it, and each apply checks the move
(`a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`). A move
that names no kind names no maker, so no check can tell who made it.

## What Changes

- **BREAKING** Every check of a move counts a promotion only by the
  asker's kind it names, `ci` or `person`. A promotion whose body names
  no kind counts for no move: each check refuses it, naming the claim,
  its signer and that it names no asker's kind. The checks are: each
  apply of the head of a channel's chain, the policy's move
  (`timber follow`), a person's move (`timber promote`), the walk of a
  chain the store holds and the keeper lacks, and a layout's admission
  of a version by a promotion.
- **BREAKING** The walk of an attached chain refuses a move where a
  claim it meets names no asker's kind, and the keeper appends nothing.
- **BREAKING** A layout counts a promotion toward a required promotion
  only where the promotion's body is a promotion's and names an asker's
  kind. The version is otherwise refused as wanting the promotion, its
  words naming each promotion that names no kind.
- A new refusal of the seams, naming the channel, the claim and its
  signer, says that a promotion names no asker's kind.
- A promotion's body that names no kind still reads, with no kind and
  no cause, and writes back the same. A chain that holds one is not
  unreadable, and status reads the channel at the version it moved to.
  Only its count changes: it is no host's move and counts through no
  list.

Out of scope:

- A layout's count of the whole move, its signer for its kind under the
  channel's policy, its cause and its run, waits on the change
  `a-layout-counts-a-promotion-only-as-each-apply-counts-its-move`. This
  change gives the layout the test of the kind alone, through the one
  function that each check of a move calls.
- A person's move that names no one who asked, `asked_by`, belongs to
  the change `a-members-passkey-yes-is-the-channels-move`. This change
  reads the asker's kind alone, and that change leaves the kind as it
  is.
- A way to move a channel whose attached chain holds a claim that names
  no kind, while the keeper holds none of the chain. No change is
  planned for it. Each such move is refused, naming the claim.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `move-checks`: a move's signer counts only through the list its
  named kind gives, and a move that names no kind is refused; a claim
  that names no kind reads and counts for no move.
- `environment-apply`: apply refuses a head that names no asker's kind
  before the target is asked anything.
- `promotion`: the claim that names no asker's kind reads at the
  version it moved to and counts for no move; the walk of an attached
  chain refuses a claim that names no kind.
- `seam-contracts`: a body that names no asker's kind reads with none
  and is no host's move; the refusal of a promotion that names no
  asker's kind, read back.
- `consumer-layouts`: a promotion admits a version only where its body
  names an asker's kind.
- `conformance-suite`: the checks' group refuses a move that names no
  asker; the layouts' group holds a promotion that names no kind to
  admit nothing.

## Impact

- `crates/timber-seams`: `error.rs` gains the refusal and its words;
  the doc comments of `Promotion` and `Why::NotPromoter` lose the
  host's move.
- `crates/timber-core`: `check.rs`, where `signers_for`, `may_sign`,
  `not_on`, `signed` and `ran` read the kind; `apply.rs`, which reads
  the kind the check gave; `ledger.rs`, whose walk counts each claim
  through `check::signed`; `render.rs`, whose `judge` tests a
  promotion's kind; and their tests in `tests/core`.
- `crates/timber-conformance`: the checks' and layouts' groups, and the
  helpers that attach a promotion with no body.
- `crates/timber`: the unit tests in `commands/apply.rs` and
  `commands/sync.rs` that make a promotion that names no kind and check
  it.
- The site's ledgers page, `guides/integrations/ledgers.mdx`, which
  says a move made before the kinds counts through the channel's
  promoters.
- A store that holds a promotion made before the kinds, such as a
  gate's, keeps it as it is. A check of that move refuses it.
