# Proposal

## New names

Each is a word that timber's code or its answers already use for the same
thing.

- `signers`: the policy's answer that lists the signers a revision's
  policy names.
- `acceptance_at`: the revision whose claims for each version an answer
  shows or a check used.
- `Unlisted`: a claim that does not count because the policy no longer
  lists its signer.
- `SignerEntries`: the signers' entries that one check or one verify
  counts claims through.
- `OtherPolicy`: a version whose provenance names another policy file than
  the one its required claims are read from.

## Why

A version is published under the policy of the revision whose gate judged
its landing, its judging revision, but each check of a move still reads
`[acceptance]` at the branch's head, and `timber verify` reads it at the
version's own revision. So a landing that adds a required check refuses
every version that landed before it, which no gate asked for that check.
The accepted claim `each-check-of-a-move-works-out-the-acceptance@815222236eb9`
says where each part is read instead.

## What Changes

- **Acceptance at the judging revision.** Each check of a move, for the
  policy's move, a person's move and an apply, reads the claims each
  version requires at the version's judging revision, which its landing
  names, or at its own revision where the landing names none. The
  channel's own claims stay read at the branch's landed head.
- **Declarations read with the claim.** The declarations that say which
  artifact a verdict is asked of are read at the same revision as the
  claim: the judging revision for a claim each version requires, the
  landed head for a channel's own.
- **Signers of a new move.** A new move counts each claim through its
  signer's entry at the landed head. A signer that the head no longer
  lists counts for no new move, and the refusal says so.
- **Signers of a move already made.** An apply counts a claim that the
  move counted through its signer's entry at the revision the move names
  as its policy's, and every other claim through the entry at the landed
  head.
- **The policy a provenance names.** Where a provenance that counts names
  the policy file its version was published under, each check of a move
  holds it against the file it reads `[acceptance]` from, and refuses the
  version where the two differ. Nothing writes that name yet.
- **Verify.** `timber verify` reads the policy for acceptance, for a
  layout and for upstream packages at the judging revision, and a
  channel's at the landed head. It counts each claim as an apply does,
  through the moves of the version that count, and its answer names the
  revision it read the policy at.
- **Policy.** `timber policy` shows acceptance as it judges a move to the
  version of the branch's landed head: read at that landing's judging
  revision, which it names, with its signers' entries at the landed head.
- **The policy seam lists its signers.** The policy answers the signers
  its file names at a revision, and the fake policy answers them too.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `move-checks`: where a check reads the claims each version requires,
  the declarations each claim is asked by, each signer's entry, and the
  policy file a provenance names.
- `attestation-verification`: where verify reads each audience's policy
  and each signer's entry.
- `installation-apply`: an apply judges the claims each version requires
  as the judging revision states them.
- `command-line`: what `timber policy` and `timber verify` print of the
  revision read.
- `seam-contracts`: the policy's answer of its signers.
- `policy-file`: the policy file's answer of its signers.
- `seam-fakes`: the fake policy's answer of its signers.
- `conformance-suite`: the check, verify and policy groups.

## Out of scope

- The settings that an apply reads by an output's name wait on
  `timbers-apply-reads-output-settings-at-the-judging-revision`.
- `timber check`, the command that reads a checkout's policy before a
  merge, judges no move and stays as it is.
- sluice writes the judging revision into each landing commit in a change
  of its own. Until a landing names one, its version is judged at its own
  revision.
- What a follower of another drive reads stays: the newest policy record.
  A change of its own mends that.
- Writing the policy's digest into a provenance is
  `timber-signs-each-claim-under-a-type-that-stays`'s.
- The policy that a publish records in the drive store stays the
  landing's own revision's.

## Impact

- `crates/timber-verify`: `check.rs`, `checking.rs`, `soak.rs`,
  `provenance.rs`, the policy file's reading, and a new module for the
  signers' entries.
- `crates/timber-core`: `check.rs`, `verify.rs`, `in_force.rs`, and the
  callers in `apply.rs`, `promotion.rs`, `follow.rs` and `after.rs`.
- `crates/timber-seams`, `crates/timber-fakes` and the policy file
  profile in `crates/timber`: one new read of the policy seam.
- `crates/timber/src/commands`: the text and JSON of `timber policy` and
  `timber verify`. The JSON gains keys and loses none.
- `crates/timber-conformance`: the `check`, `verify` and `policy` groups.
- `site`: the self-hosting guide, how it works, and the signers and
  ledgers guides, where they say which revision is read.
- No stored record changes form: a promotion already names the revision
  of its policy and the claims that satisfied it.
