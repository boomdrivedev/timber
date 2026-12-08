# Design

## Context

See proposal.md for why. timber binds two signer profiles,
`profiles/signer/host_key` (C.8) and `profiles/signer/kms` (C.7), both
on every host, the one `[signing]` names signing and the other
verify-only. The signer seam is `sign`, `verify` and `reads`
(`timber-seams/src/signer.rs`); `verify` answers `Made { signer, expired }`.
An attestation is timber's `Envelope`, DSSE-shaped: a payload type, the
payload and `Signature { signer, keyid, sig }`. The store writes its
canonical JSON as a referrer's one layer, and timber's store for the
drive carries a promotion's envelope as bytes (`schema/v1`).

The check of a move is `timber-core/src/check.rs`: `may_sign` before
signing compares the host's signer name with the list the move's kind
names; `signed` tells a signed move's envelope through that list;
`moves_from` checks where it moves from; `judge` judges the version.
`follow.rs` and `after.rs` (the policy's move), `ledger.rs` (a person's
move) and `apply.rs` call them. A move is appended right after it is
signed, and only apply tells a move's envelope.

A policy lists a signer as `[signers.<name>]` with one string key, the
text its profile reads (`ssh = …`, `kms = …`); the policy file does not
interpret the key's name. The statement's C.9 is keyless signing, and
the register holds 142 and 143 as waiting on it.

sigstore-rust's crates at 0.18 sign an in-toto statement as a DSSE
bundle (`sigstore-sign`'s `sign_raw_statement`) with an identity token
the caller gives, through a signing configuration's certificate
authority, log and timestamp authority, and verify a bundle under a
trusted root with no HTTP client (`sigstore-verify`), the public-good
and GitHub roots and signing configurations embedded
(`sigstore-trust-root`).

## Goals / Non-Goals

**Goals:**

- A CI job signs every claim and move with its own workflow identity,
  and no person keeps a key for it.
- Every host tells a workflow identity's signature offline, under a
  trusted root it is given, and learns the run it was made in.
- A move the policy makes counts only where main's workflow made it and
  built the version; a person's move never comes from a CI job.
- No move is appended that no apply would count.

**Non-Goals:**

- A passkey, or a policy naming another system's root (143): the next
  unit.
- Another forge's identities: GitHub Actions' issuer alone.
- The job that runs timber: `boomdrivedev/timber-action`'s.
- Showing a signature's run in `timber verify` or status.

## Decisions

### 1. The profile is sigstore-rust's crates under timber's seam

`profiles/signer/workflow` implements `Signer` with `sigstore-sign`,
`sigstore-verify`, `sigstore-trust-root` and `sigstore-types`, one
release, 0.18, with their default crypto backend.

- **sign** checks the identity asked is the bound signer's, asks the
  job's ID token at that moment (`GET $ACTIONS_ID_TOKEN_REQUEST_URL&audience=sigstore`
  with `$ACTIONS_ID_TOKEN_REQUEST_TOKEN` as its bearer, through `ureq`
  as the other profiles reach HTTP), and calls `sign_raw_statement` on
  the claim's payload with a signing context made from the bound
  instance's signing configuration. The crate makes a key for that one
  signature, gets its certificate and logs the DSSE entry. The bundle's
  DSSE signature becomes the envelope's one `Signature`, and its
  verification material its `material` (decision 2). The async calls
  run on a runtime of the profile's own, as the KMS profile's do.
  Nothing outlives the call.
- **verify** first parses each listing it reads, as the key service
  profile does, so a listing of its form that does not parse is
  unreadable whatever the envelope carries
  (`a-listed-signer-that-cannot-be-read-is-unreadable`). It then
  returns refused unreached for an envelope with no signature carrying
  material. Where no signer checked is listed by a workflow identity, it
  is refused naming the identity each carried certificate names, read
  from the envelope alone. Otherwise, for each listing it reads, in
  order, it rebuilds a v0.3 bundle from the envelope and that
  signature's material, and verifies it under the bound root with
  `VerificationPolicy::new(identity, "https://token.actions.githubusercontent.com")`.
  The first that verifies is the answer, with `expired: false` and the
  run (decision 4).
- **reads** answers true for a listing that begins `https://github.com/`
  and holds `/.github/workflows/`. A read listing that does not parse as
  `https://github.com/<owner>/<repo>/.github/workflows/<file>@<ref>` is
  unreadable at verify, naming the signer.

Alternatives: the older `sigstore` crate, whose bundle verification is
less complete and leans on a network trust root; verification written
over `x509-cert`, `p256` and a Merkle proof of timber's own, which
duplicates what sigstore-rust's conformance suite holds; `cosign` as a
program, which every verifying host would need at a pinned version.

### 2. A signature carries its material, opaque to the core

`Signature` gains `material: Option<serde_json::Value>`, written only
where set: the bundle's `verificationMaterial`, its certificate, its
log entries and any timestamps, as Sigstore writes them. The envelope
stays timber's DSSE shape, so a host key's or a key service's envelope
keeps its bytes and its digest, the store's layer form does not change,
and `schema/v1` carries the envelope as bytes as before.

Alternatives: the whole Sigstore bundle as the attestation, which
changes the referrer's form and every reader of it; the material as a
second referrer, two artifacts for one claim that must travel together
(`an-attestation-is-kept-only-beside-its-digest`).

### 3. A policy lists the identity, and the profile fixes the issuer

`[signers.main] workflow = "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main"`.
It is one string, as every listing is, so `NamedSigner.verified_by` and
the policy file's reading do not change. The identity names the ref, so
the same workflow on another branch is another identity. The issuer is
GitHub Actions' token issuer, which the profile fixes for a listing of
its form.

Alternative: `keyless = { issuer, identity }`, the research page's
proposed words, which breaks the one-string listing and the seam's type
for a choice of issuer that only a second forge needs.

### 4. verify names the run, and the core compares branches

`Made` gains `ran: Option<Ran>`, `Ran { branch: Option<Branch>, revision: Revision }`,
skipped where none. The profile reads the certificate's Fulcio
extensions: Source Repository Ref (`1.3.6.1.4.1.57264.1.14`), cut to a
branch where it is `refs/heads/<branch>` and none otherwise, and Source
Repository Digest (`1.3.6.1.4.1.57264.1.13`), the revision. The host
key and key service profiles answer `ran: None`. The core compares a
`Branch` and a `Revision`, and names no forge
(`the-core-names-no-outside-system`).

Alternatives: the core matching the listing's `@refs/heads/<branch>`
suffix, which makes the core read a listing's form; the run as the
job's environment says it, `GITHUB_REF` and `GITHUB_SHA`, which is the
job's word and not the forge's signed one.

### 5. The checks of a move's run, the build record and a person's move

`check.rs` gains, and `signed` returns the `Made` it told:

| move | signer's list | its own run | build record |
|---|---|---|---|
| `ci` | promoters, cause fitting (as now) | on the governed branch | each artifact, from a promoter, on the branch, at the version's revision |
| `person` | approvers, or the promotion signers (as now) | none | not asked |
| no asker (before) | promoters (as now) | not asked | not asked |

The build record is told from each artifact's attached claims of kind
provenance naming the version's revision, through the channel's
promoters given the kind `provenance` they may claim, in index order.
The first artifact with none whose `ran` is `Some { branch: governed,
revision: version's }` refuses the move, naming the artifact, the
branch, the revision and why: no promoter's provenance, made in no run,
on another branch, or at another revision. It is checked after the
index is read and its landing checked, and before `judge` weighs the
policy's claims, so a version built elsewhere is refused as such.

The build record counts through any promoter, not the move's own signer
alone: a repository may publish in one workflow and move in another,
both on main and both trusted by the policy to move the channel. The
decision's words are that the build record "names the workflow on the
repository's main branch".

Three refusals join `Why`, each naming what the spec says:
`MoveRun { signer, branch, ran }`, `BuildRecord { artifact, branch, revision, why }`
and `PersonInRun { signer, ran }`.

Alternatives: the move's signer alone as the builder, which ties a
repository's publish and its follow to one workflow file; the build
record as a claim the author requires in `[acceptance]`, which leaves a
policy that forgets it moving channels to laptop builds.

### 6. Each move is told before it is appended

`ledger::moved`, which `follow` on a publish, `after::follow` and
`promote` all reach, signs the move and then calls `check::signed` on
its own envelope, and for `ci` the run check, before it asks the ledger
to append. A refusal there is recorded as a refusal of the act
`promote`, and nothing is appended, attached or moved. A move's own run
is only known from its certificate, after it is signed, and a host can
name in `[signing]` a signer whose listing its key or identity does not
match.

The cost is one verify per move: offline for a workflow identity and a
host key, and a call to KMS for a key-service signer whose listing
carries no public half.

Alternatives: a fourth seam operation asking the bound profile whether
it signs as a listing, which every profile, timber's or another's,
would answer; trusting the name, which appends a move that every apply
refuses until the next move.

### 7. The host binds the workflow identity, and names its instance

- `[signing]` names `signer` and `workflow = "github-actions"`, as a
  host key names `signer` and `key`. The host's signer is that name. The
  profile signs as it, and verify tells by the certificate, so the name
  decides nothing (core.7); decision 6 catches a name the job does not
  hold.
- `[sigstore]` names `root` and `signing`, the paths of a trusted root
  and a signing configuration in Sigstore's JSON. With none, the binding
  takes the public-good instance that `sigstore-trust-root` embeds at the
  pinned release. Every host binds the workflow identity profile, verify
  under the root reading no file but those `[sigstore]` names.
- `Bound` gains a third profile. The one `[signing]` names is bound
  first, and the others follow verify-only, host key, key service, then
  workflow identity.
- Promote's binding answers refused naming `[signing]` where it names a
  workflow, before anything is read: a CI job never signs a person's
  move.
- Sync's binding trusts no own signer for a workflow-bound host, whose
  identity is learned only at a signature; `[trust.<name>] workflow = …`
  names it.
- The flake module declares `signing.workflow` and
  `sigstore.{root,signing}`, as every key the reader takes.

Alternatives: the workflow identity as the given signer wherever the
job's environment offers an ID token, which would log a repository's
identity in a public log for any job that grants `id-token: write` to
another step; a command-line flag, against
`the-host-binds-its-seams-in-one-file`; the signer named by its
identity URI, as a KMS key is named by its ARN, which names a policy's
table by a URL.

### 8. The suite and its stand-in instance

- The signer group's "signed and verified" expects the run the rig names
  (`SignerRig::ran`). A new scenario, "verified with no service reached"
  (`SignerRig::offline`), cites 80 and 142. The host key and fake rigs
  play it, the KMS rigs name it not applicable (their verify asks KMS
  for the public half), and the workflow rig plays it with the stand-in
  stopped. The workflow rig names "an expired identity" and "a signer
  that cannot be reached" not applicable, with their reasons: an
  identity with no standing that lapses, and a verify that reaches no
  service.
- The fake signer scripts an identity as signing in a run on a branch,
  writing the run into the signature's material at sign and reading it
  back at verify. The core tests' world and the suite's world script
  main's CI job's signer (`host`, `ci`, `deployer`, as each group names
  it) in a run on the world's branch, so the groups that move by
  `timber follow` keep their stories, and the new scenarios script
  otherwise.
- `crates/timber/tests/keyless/` holds an in-process stand-in instance
  on a loopback port: the job's token endpoint, a certificate authority
  that issues for the token's claims with the run's extensions and an
  embedded certificate timestamp, and a log, each with keys made when
  the test starts, and the trusted root and signing configuration that
  name them. Nothing of it is committed
  (`no-credential-in-the-repository`). The profile's seam tests
  (`tests/profiles/workflow_signer.rs`) and the binary tier
  (`end_to_end/follow.rs`, through `[sigstore]` and the token's
  environment) use it.
- The register drops 142, and 143 waits on
  `a-members-passkey-yes-is-the-channels-move`. `KEYLESS` goes, and the
  clause-coverage test of 141 to 143 reads the new entries.

### 9. The live check runs in a job a person dispatches

`cli:keyless`, tagged `check-keyless`, runs `end_to_end`'s
`live::keyless_instance::`, the signer group against the public-good
instance with the job's own token, and fails naming
`ACTIONS_ID_TOKEN_REQUEST_URL` where it is not set
(`no-gate-check-needs-a-persons-sign-in`). `.github/workflows/keyless.yml`
runs it on `workflow_dispatch` alone, with `id-token: write` and
`contents: read`. Each run logs timber's own public repository's
workflow identity in Sigstore's public log.

### 10. Rules proposed to Boom

Tasks propose, with this change's design as their provenance:

- a new version of `a-signers-name-names-one-key-and-never-moves`: a
  signer's name names one key, or one workflow on one ref by its
  identity, and never moves;
- decisions 1, 3 and 7 as one decision, how timber signs in a CI job by
  its workflow identity;
- decision 5's build record and a move's own run as an invariant,
  resting on `a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943`
  and `offering-is-never-trusting@54abecb2a71c`;
- decision 6 as a decision of its own.

## Risks / Trade-offs

- [A private repository in a public log] Each signature logs the
  repository's owner, name, workflow, ref and revision in Sigstore's
  public log, for good. → The given is the public-good instance only
  for a host that writes `[signing] workflow`; `[sigstore]` names a
  private instance; the signers' page says so before the binding.
- [An instance that is down] Publish and follow in main's CI job answer
  unreadable while the certificate authority or the log is down. → The
  job fails and is run again; `timber follow` is level-triggered and
  appends nothing it made already.
- [A certificate per claim] A publish of many artifacts asks as many
  certificates and log entries. → Within the public-good instance's
  limits for one repository's landings; one certificate for a command's
  signatures is a later change, and the scenario of a token taken away
  after a signature would change with it.
- [A root that ages] A new log shard or authority after the pinned
  crates' release fails new signatures' verify. → A timber release
  takes the crates' new root, or `[sigstore]` names a fresh one;
  signatures made earlier keep verifying under the root's validity
  periods.
- [A C build in the flake] The crates' default backend, `aws-lc-rs`,
  builds C. → The flake's package builds it, which a task checks; a
  provider over timber's own `p256` and `sha2` is the fallback, as
  `sigstore-crypto` allows one.
- [A hand-declared channel moved by a person] A channel that moves by
  promotion alone and is bound to none still takes a version a person's
  key signs for, wherever it was built. → The passkey unit decides
  whether a person's move asks the build record.

## Migration Plan

- A repository whose CI job moved channels with a key lists main's
  workflow under `[signers]` with `kinds = ["provenance", "promotion"]`,
  among each channel's promoters as the key was, and its job writes
  `[signing] signer = "<name>"` and `workflow = "github-actions"`,
  grants `id-token: write`, and runs `timber publish` and then
  `timber follow` in main's workflow.
- A chain whose head is a `ci` move a key signed refuses each apply
  until the next policy's move, which names it as its predecessor. Such
  heads exist only on this bolt, which lands whole. A head that names no
  asker counts as before.
- Envelopes, chains and the store's schema keep their form; nothing is
  rewritten. Rollback is the bolt's.
