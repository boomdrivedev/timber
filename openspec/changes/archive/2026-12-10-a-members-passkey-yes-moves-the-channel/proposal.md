# Proposal

## Why

A move that a person asks for is their own passkey's signature over the
move, and nothing countersigns it: a member's yes is that signature,
which each apply verifies under the account's root that the channel's
policy names (`a-channel-move-is-signed-by-whoever-makes-it`,
`a-yes-that-moves-a-channel-is-the-members-signed-ask`). timber still
signs a person's move with the host's own key, which stands for the
person, and a host's key that signs a person's move breaks
`only-the-gate-accepts-or-promotes`. No policy can name a root, and no
check can tell a member's signature from a key's.

Sources: `a-yes-that-moves-a-channel-is-the-members-signed-ask@9f825e265319`
and `a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`, with
`only-the-gate-accepts-or-promotes@86cfe5e04b04`,
`the-asker-of-a-promotion-is-a-signer-the-gate-verified@a213b8a89617`,
`a-member-signs-with-a-short-lived-key-on-their-device@7b93e3c28df1`,
`a-bundle-is-verified-under-a-given-root-with-no-service@e2b1e1c9e6aa`,
`another-systems-root-counts-only-where-the-policy-names-it@c505f0a12869`,
`timber-signs-only-what-its-own-party-observed@291a3616c2e9` and
`verify-a-drives-export-with-timbers-open-verifier@2fc3105fb1ba`.

## What Changes

- **A policy names a root and the members under it.** `[roots.<name>]`
  names a trusted root, a file the repository holds in Sigstore's
  trusted root form, read at the policy's own revision.
  `[signers.<name>] passkey = "<member id>@<root>"` lists one member
  that the root certifies (143).
- **A signer profile for a member's passkey.** It tells a signature
  made with a member's short-lived key: the key's certificate chains to
  the root's certificate authority, carries a passkey assertion over
  the key and names the member, the root's log holds the signature, and
  the signature verifies over the envelope. It reaches no service
  (142), and never signs: a member signs on their own device.
- **BREAKING: a person's move counts only through a member.** Each
  check refuses a `person` move whose signature is no member's under a
  root the policy names, a host key's and a key service's included. A
  channel's approvers are members; where it names none, every member the
  policy lets claim a promotion may sign. A member is never a promoter.
- **BREAKING: `timber promote` asks, and `--signed` records.**
  `timber promote <version> --to <channel>` checks the move and answers
  the promotion for the member to sign, signing and appending nothing.
  `timber promote --signed <file>` takes the member's signed move,
  checks it as every check does, and appends it to the chain as made,
  then brings the store to the chain. Nothing countersigns it.
- **A person's move names its member by its signature.** Its body names
  no `asked_by`; the member is the one its certificate names, told at
  each check, and status shows the member its signature names.
- **A person's move of a channel bound to no other asks the version's
  build record**, as the policy's move does. A bound channel's version
  was asked it at its bound channel's move.
- **Each apply verifies a person's head** under the root the policy at
  the landed head names, as it stood when the move was signed (143).
- **Every host binds the profile for verify.** No `[signing]` names a
  member.
- **Rules proposed to Boom.** The decisions this change makes, and a
  new version of `a-signers-name-names-one-key-and-never-moves` for a
  member under a root.

This change builds on the unit ahead of it on the bolt,
`mains-ci-job-signs-moves-by-its-workflow-identity`: a signature's
material, the verification of a Sigstore bundle under a trusted root,
the run a signature was made in and the version's build record.

Out of scope, each waiting on a later change:

- Making a member's signed yes: the account's certificate authority and
  log, the card on the drive's page and its signing window, which
  boomdrive-cloud's units build. The tests here sign with a stand-in.
- timber signing a person's move itself with the person's security key,
  through the account's certificate authority: a change of its own,
  which no plan holds yet, waiting on that authority.
- The ask kept as a question in timber's store, and the signed answer
  recorded from the store (`a-persons-decision-is-kept-by-the-tool-that-asks`):
  a change of its own, with the card, which no plan holds yet.
- What runs each environment's apply:
  `each-environments-policy-names-what-runs-its-apply`, on the bolt
  `timber-meets-each-system-through-an-adapter`.

## Capabilities

### New Capabilities

- `passkey-signer`: the signer seam's profile for a member's passkey
  under a root the policy names: the listing it reads, the form of a
  member's signature, verify under the root with no service, never
  signing, never expired, and its tests over a stand-in root.

### Modified Capabilities

- `policy-file`: `[roots]`; a member listed under a root; approvers are
  members, and members are no promoters.
- `seam-contracts`: a listing carries its root; verify names the member;
  a person's move names no `asked_by`; the refusals of a move signed by
  no member, of a signed move that is no person's, and of a channel no
  member may move.
- `move-checks`: a person's move counts only through a member's
  signature, and one of a channel bound to no other asks the version's
  build record.
- `promotion`: a person's move is asked, then recorded signed; a signed
  move whose predecessor is no longer the head is refused.
- `command-line`: `timber promote`'s ask, `--signed`, their binding and
  their answers.
- `environment-apply`: apply verifies a person's head under the root at
  the landed head.
- `host-bindings`: every host binds the profile for verify; no
  `[signing]` names a member.
- `channel-status`: a person's move is shown with the member its
  signature names.
- `seam-fakes`: the fake signer tells a scripted identity as a member.
- `conformance-suite`: promotion over the fakes as an ask and a signed
  record; a person's move signed by no member; the profile's signer
  group.
- `clause-coverage`: 143 is cited and leaves the register.

## Impact

- `timber-seams`: `NamedSigner` gains its root, `Made` its member,
  `Promotion.asked_by` becomes optional; new refusals.
- `timber-core`: `check.rs` counts a person's move only through a
  member and asks an unbound channel's build record; `ledger.rs` splits
  `promote` into the ask and the record of a signed move.
- `timber`: a new signer profile, `profiles/signer/passkey`, on the
  unit ahead's Sigstore verification and passkey-rs's types; the policy
  file's `[roots]` and member listings; `timber promote`'s ask and
  `--signed`; status's asker; the bindings; a stand-in member's device
  for the tests; the binary tier's person's moves.
- `timber-fakes` and `timber-conformance`: the fake signer's members;
  the promotion and apply scenarios; the register.
- `site/`: the signers', ledgers' and self-hosting pages.
