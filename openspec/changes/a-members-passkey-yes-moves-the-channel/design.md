# Design

## Context

See proposal.md for why. This change stands on the unit ahead of it on
the bolt, `mains-ci-job-signs-moves-by-its-workflow-identity`, and
builds on what that unit adds:

- `Signature.material`, a signature's Sigstore verification material,
  opaque to the core, so a host key's envelope keeps its bytes;
- `profiles/signer/workflow`, which rebuilds a v0.3 Sigstore bundle
  from an envelope and its material and verifies it with sigstore-rust's
  `sigstore-verify` under a trusted root, reaching no service;
- `Made.ran`, the run a signature was made in, and `check.rs`'s checks
  of a move's run and of the version's build record, with `signed`
  returning the `Made` it told;
- a third signer profile bound on every host, and the stand-in Sigstore
  instance under `crates/timber/tests/keyless/`.

Today a person's move is `timber promote` (`timber-core/src/ledger.rs`):
it checks the move, signs it with the host's signer, which the policy
must name among the channel's approvers, and appends it. A channel's
approvers are any signers that may claim a promotion; where it names
none, every such signer is one. `Promotion.asked_by` names the host's
signer. The policy file reads `[signers.<name>]` as one string the
profiles tell apart by its text, and reads no file but its own.

The account's certificate authority and log are boomdrive-cloud's and
are not built. The export the cloud writes is in the form timber's
`verify` reads (`verify-a-drives-export-with-timbers-open-verifier`), so
timber fixes the form of a member's signature, and the cloud's
authority and log write it.

## Goals / Non-Goals

**Goals:**

- A person's move counts only through a member's signature under a root
  the policy names, at every check.
- timber never signs a person's move: it asks the move, and records the
  move a member signed as the member made it.
- The form of a member's signature is fixed here, so the cloud writes
  what timber reads.

**Non-Goals:**

- Making a member's signature: the passkey ceremony, the certificate
  and the log entry. The tests make one with a stand-in.
- The ask as a question in timber's store, and its answer recorded from
  the store.
- A member's standing revoked between their certificate and their
  signature: the account's log decides it before it certifies, and timber
  reads only what the bundle carries.
- A host's `[trust]` naming a member.

## Decisions

### 1. A policy names a root by a file, and each member under it

```toml
[roots.acme]
trusted_root = ".config/timber/roots/acme.json"

[signers.chuck]
passkey = "mbr_7Q2@acme"
kinds = ["promotion"]

[channels.stable]
approvers = ["chuck"]
```

The root is Sigstore's trusted root JSON, naming the account's
certificate authority and its log, each with its validity period. The
policy file profile reads it with `git show <revision>:<path>`, the
revision it reads the policy at, and hands each `passkey` listing as a
`NamedSigner` with `root: Some(Root { name, bytes })`. The profile
checks that the bytes parse as a trusted root naming an authority and a
log, and leaves the rest to the signer profile. `verified_by` stays the
listing's text.

A root that rotates its authority keeps the old one with an end in its
validity period, so a move signed before the rotation keeps counting,
checked against the root as it stood when it was signed (143,
`another-systems-root-counts-only-where-the-policy-names-it`).

Alternatives: the root on the host, as the unit ahead's `[sigstore]` is,
which gives each host its own verdict and is not the policy naming it,
as `a-yes-that-moves-a-channel-is-the-members-signed-ask` asks; the root
inline in the policy file, a page of certificates in TOML; the root as
the signer, any member of the account counting, which lets a member the
policy does not name move production, since no apply can read the
account's roles offline.

### 2. The form of a member's signature

A member's yes is timber's promotion statement, an in-toto statement in
a DSSE envelope, signed with a short-lived P-256 key, carried as a
Sigstore bundle v0.3:

- `verificationMaterial.certificate`: the key's certificate, issued by
  an authority the root names;
- `verificationMaterial.tlogEntries`: the root's log entry for the
  envelope, of Rekor's `dsse` kind, with its inclusion proof and a
  checkpoint signed by a log key the root names;
- `dsseEnvelope`: the statement and the one signature.

The certificate carries one extension of timber's, the passkey
extension, under the OID `1.3.6.1.4.1.<number>.1`: the first arc under
the private enterprise number IANA assigns Boomdrive, which the user
registers. The OID is one named constant of the profile, `EXTENSION`,
which the stand-in authority shares, so its number is written once and
parses wherever a signature is checked. While IANA assigns Boomdrive's
number, the constant holds `1.3.6.1.4.1.32473.1`, the first arc under
32473, the enterprise number IANA sets aside for documentation and
examples (RFC 5612): it is no party's own, and `const-oid` parses it.
Tests, the bolt and beta releases carry it. No stable release carries
it, since production would then keep signatures under it: the stable
promotion waits for Boomdrive's number, which replaces the constant's
value in one change, and no verifier reads both. Its value is an OCTET
STRING holding UTF-8 JSON:

```json
{
  "member": "mbr_7Q2",
  "rp_id": "<the relying party's id>",
  "credential": { "id": "<base64url>", "public_key": "<base64url COSE_Key>" },
  "assertion": {
    "authenticator_data": "<base64url>",
    "client_data_json": "<base64url>",
    "signature": "<base64url>"
  }
}
```

The assertion's challenge is the SHA-256 of the certificate's own
SubjectPublicKeyInfo, so the passkey was asked over this key. The
authority signs the certificate only after it checks the assertion
against the member's registered passkey
(`a-member-signs-with-a-short-lived-key-on-their-device`); timber checks
it again, under the authority's signature.

Alternatives: the member in the certificate's SAN and the assertion in
the bundle beside it, where nothing the authority signed binds the
passkey to the member; an OID in the `2.25` arc (X.667) minted from a
random UUID, whose one 128-bit arc `const-oid`'s 32-bit arcs do not
parse, so neither `x509-cert` nor `sigstore-verify` reads the
certificate, nor any verifier that holds an arc to 32 or 64 bits; an arc
under another party's enterprise number, which is not timber's to
assign; CBOR for the value, which the cloud's authority, in TypeScript,
writes less readily than JSON.

### 3. The passkey profile tells a member's signature and signs nothing

`profiles/signer/passkey` implements `Signer`:

- **reads** answers true for a listing that carries a root.
- **verify**, for an envelope whose signatures carry no material,
  answers refused unreached. Otherwise, for each listing it reads, in
  order: it rebuilds the v0.3 bundle as the workflow profile does, and
  verifies it with `sigstore-verify` under the listing's root, with no
  identity policy of the crate's: the chain to the root's authority at
  the log's time, the entry's inclusion, and the signature. It then
  reads the passkey extension and checks the client data's type
  (`webauthn.get`), its challenge, the authenticator data's relying
  party hash and its user-present and user-verified flags, and the
  assertion's signature with the credential's key (`coset` for the
  COSE key, `p256` for ES256, the one algorithm it takes), with
  passkey-rs's `passkey-types` for the client and authenticator data.
  The first listing whose member is the extension's is the answer:
  `Made { signer, expired: false, ran: None, member: Some(member) }`.
  A root that does not parse is unreadable naming the signer and the
  root.
- **sign** answers absent for every identity, saying a member signs on
  their own device.

The bundle's rebuilding from an envelope and its material is one
function of the workflow profile's, which this profile calls.

Alternatives: a profile of its own over `x509-cert` and a Merkle proof of
timber's, which duplicates sigstore-rust; the passkey assertion checked
by `webauthn-rs`, which is built around a relying party's ceremony state
and not a recorded assertion.

### 4. A person's move counts only through a member

`Made` gains `member: Option<MemberId>`, written only where set. The
host key, key service and workflow profiles answer `None`. In
`check.rs`, `signed` for a `person` move refuses a `Made` with no
member, `Why::NotAMember { channel, signer }`, after the list check and
beside the unit ahead's refusal of a run, so a host key, a key service
and main's CI job all fail it. The policy file makes an approver that is
no member unreadable, answers a channel's approvers where it names none
as the members that may claim a promotion, and leaves members out of
every promoters list, so a member signs a person's move alone.

A person's move of a channel bound to no other calls the unit ahead's
build-record check, through the channel's promoters, as a `ci` move
does. A bound channel's version was asked it at its bound channel's
move, so its person's move asks none. This answers what the unit ahead
left to this one: `a-channel-move-is-signed-by-whoever-makes-it` says a
version built anywhere but main's workflow moves no channel.

Alternatives: the rule in the policy file alone, which the fakes would
not hold the core to; the build record asked of every person's move,
which asks a bound channel's version twice.

### 5. `timber promote` asks the move, and `--signed` records it

`ledger.rs`'s `promote` becomes two acts over the same reading of the
channel, its chain and its version:

- **ask** (`timber promote <version> --to <channel>`, `--back`,
  `--from`): every check but the signature, as now, and refused with
  `Why::NoMember { channel }` before the version is read where no
  member may sign. Its answer, `Asked`, is the move: the channel, the
  component, `to`, `from`, the predecessor, the policy satisfied and the
  promotion with `asker: person`, no `cause` and no `asked_by`, and the
  statement to sign, its payload type and its payload. It signs,
  appends and attaches nothing.
- **record** (`timber promote --signed <bundle>`): the command reads the
  bundle into an `Envelope`, its signature's `material` the bundle's
  verification material and its `signer` the member the passkey
  extension names, read with no verifying (it decides nothing at any
  check). The core reads the promotion from the envelope, refuses one
  whose asker is not `person` (`Why::NotAPersonsMove`), finds the
  channel at the landed head, reads its chain, and checks the move as
  apply does: `signed` through the approvers with a member,
  `moves_from` with the predecessor the chain's head, `held_by` for a
  bound channel, the build record for an unbound one, and `judge` of the
  index the move names under the policy at the landed head. It then
  brings a walked chain, appends the envelope as made, and mirrors the
  store, as a move does now. A refusal is recorded as the act `promote`.

The ask's statement is the promotion claim's in-toto statement, so the
member's signing side signs it as given. Asked twice with nothing
between, the moves differ only in `at`.

Alternatives: timber signing with the person's security key through the
account's authority, which waits on that authority; a command of its
own, `timber record`, which splits the one act a person asks in two
verbs; timber's envelope JSON as the file `--signed` takes, which the
member's signing side would have to learn when a Sigstore bundle is the
form the cloud already exports.

### 6. A person's move names no `asked_by`

`Promotion.asked_by` becomes `Option<SignerId>`, written only where set,
so a body made before reads and writes as it did. A person's move made
from now names none: the asker is the member its signature's
certificate names, and no field of the body is a name its asker fills
(`the-asker-of-a-promotion-is-a-signer-the-gate-verified`). Status shows
the body's `asked_by` where it names one, and otherwise the signature's
`signer`, the member written when the bundle was read; it reaches no
signer.

Alternative: the signing side writing the member into `asked_by`, which
each check would compare with the certificate, and which the rule names
as what breaks it.

### 7. The bindings

`Bound` gains the passkey profile, verify-only and last, on every host
and for every command that binds signer profiles; binding it reads
nothing. `[signing]` naming `passkey` is unreadable, a case of the
bindings' table of wrong inputs. `timber promote` binds no signer to
sign: its binding's signer is none, and neither `[signing]` nor the
given host key is read for it, so the unit ahead's refusal of a promote
on a workflow-bound host becomes this one's rule for every host.

### 8. The stand-in member and the tests

- The unit ahead's stand-in instance gains a member's device: a passkey
  in software (passkey-rs's `passkey-authenticator`), the stand-in
  authority issuing a certificate with the passkey extension on the
  device's assertion, and the stand-in log holding the envelope, under a
  trusted root naming them. It makes the v0.3 bundle of a statement it
  is given. Nothing of it is committed
  (`no-credential-in-the-repository`).
- `tests/profiles/passkey_signer.rs` runs the signer group over a rig
  whose signing is the stand-in device and whose verify is the profile,
  `an expired identity` and `a signer that cannot be reached` not
  applicable, each with its reason; and the profile's own cases of a
  wrong certificate, a wrong assertion, another member, another root and
  a root that rotated.
- The fake signer scripts an identity as a member, answering
  `member: Some(..)` for it. The core's and the suite's worlds script
  `chuck` as a member and approver of `stable`, so a person's move is
  asked, signed by the fake as `chuck`, and recorded.
- The binary tier's person's moves (`cli.rs`, `laptop.rs`) commit a
  stand-in root under `.config/timber/roots/` in the scratch repository,
  run `timber promote` to ask, sign the answered statement with the
  stand-in device in the test, and run `timber promote --signed`.
- The register drops 143, which the profile's scenario of a root that
  rotated cites.

### 9. Reconciling with the unit ahead

The unit ahead's change adds requirements this one replaces: a person's
move a host key signed counts (its scenario "A person's key"), promote
refused on a workflow-bound host, and 143 pending on this unit. Once the
bolt holds that unit, a task adds to this change's deltas the
modifications that replace them, and validates the change again, so
both archive to specs that agree.

### 10. Rules proposed to Boom

Tasks propose, with this change's design as their provenance:

- decision 1 and decision 2, the form of a member's listing and of a
  member's signature, as one decision binding timber and
  boomdrive-cloud;
- decision 4's rule, a person's move counts only through a member's
  signature and an unbound channel's asks the build record, as an
  invariant resting on `only-the-gate-accepts-or-promotes@86cfe5e04b04`;
- decisions 5 and 6 as one decision, how a person's move is asked and
  recorded;
- a new version of `a-signers-name-names-one-key-and-never-moves`, or of
  the version the unit ahead proposed: a signer's name names one key,
  one workflow on one ref, or one member under one root, and never
  moves.

## Risks / Trade-offs

- [IANA has not yet assigned Boomdrive's number] The passkey extension's
  OID stands under the documentation number 32473 meanwhile. → The
  number is written once, in `EXTENSION`; no stable release carries the
  stand-in, and the stable promotion waits for Boomdrive's number, which
  replaces the constant's value in one change with no reading of both.
- [No member can sign yet] Until the account's authority and log exist,
  no channel that waits on a person moves, since a host key no longer
  stands for the person. → Any authority and log in this form under a
  root the policy names serve, as the stand-in does; the bolt lands
  whole, and the cloud's units build the account's.
- [The cloud writes another form] → The form is fixed here and proposed
  as a decision binding both, and the cloud's export is in the form
  timber's `verify` reads.
- [An ask goes stale] A move landing between the ask and the record
  refuses the record. → The refusal names the new head, and the member
  signs a move asked again; nothing is retried.
- [A policy landed between ask and record] The record judges at the
  landed head, not at the revision the member saw. → The refusal names
  the claim found wanting; the body keeps the revision the member saw.
- [One more crate family] passkey-rs's types and `coset` join the build.
  → Both are pure Rust; the profile takes ES256 alone, the algorithm
  every platform passkey offers.
- [The unit ahead changes its names] → The code stage takes the bolt
  first, and this design names that unit's requirements, not its code.

## Migration Plan

- A policy whose approvers are keys commits the account's trusted root
  under `.config/timber/roots/`, names it under `[roots]`, lists each
  person by `passkey = "<member id>@<root>"`, and names those members as
  approvers.
- A chain whose head is a person's move a key signed refuses each apply
  until a member's move is recorded after it. Such heads exist only on
  this bolt, which lands whole. A head that names no asker's kind
  counts for no move, as before this change.
- Envelopes, chains and the store's schema keep their form; nothing is
  rewritten. Rollback is the bolt's.
