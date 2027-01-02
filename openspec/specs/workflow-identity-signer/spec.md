# workflow-identity-signer Specification

## Purpose
The signer seam (B.4) bound to a CI job's workflow identity (C.9): a
claim signed in a GitHub Actions job with a short-lived certificate for
the job's ID token, logged in a transparency log, and told apart offline
under a trusted root timber is given, naming the run it was made in.

## Requirements

### Requirement: A workflow identity is listed by its identity

A listing SHALL name one workflow on one ref by its identity,
`https://github.com/<owner>/<repo>/.github/workflows/<file>@<ref>`,
the identity that GitHub Actions' token issuer,
`https://token.actions.githubusercontent.com`, gives a run of it (C.9).
A listing of the profile's form that does not parse SHALL make verify
unreadable naming the signer and the listing, whatever the envelope
carries (`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: main's workflow listed

- **WHEN** a policy lists `main` by `https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main`
- **THEN** a signature counts through `main` only where its certificate names that identity and that issuer

#### Scenario: A listing that names no ref

- **WHEN** a policy lists `main` by `https://github.com/acme/shop/.github/workflows/ci.yml`, and verify is asked of an envelope against it
- **THEN** verify answers unreadable naming `main` and its listing, saying the identity names no ref

#### Scenario: A key's envelope against a listing that names no ref

- **WHEN** an envelope carrying only an Ed25519 signature is verified against `main` listed by `https://github.com/acme/shop/.github/workflows/ci.yml`
- **THEN** verify answers unreadable naming `main` and its listing, saying the identity names no ref, never refused, and nothing is reached

### Requirement: The profile reads a listing that names a GitHub workflow

reads SHALL answer that the profile reads a listing whose verifier
begins `https://github.com/` and holds `/.github/workflows/`, whether or
not the rest of it parses, and SHALL read no other listing. It SHALL
reach no service to answer
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A workflow's identity listed

- **WHEN** reads is asked of the listing `https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main`
- **THEN** it answers that the profile reads it, and nothing is reached

#### Scenario: Listings of other forms

- **WHEN** reads is asked of the listings `hello`, `ssh-ed25519 AAAA… host@laptop` and a KMS key ARN
- **THEN** it answers that the profile reads none of them

### Requirement: sign signs in the job's run with a certificate of its own

sign SHALL take the job's ID token at that moment, make a key for that
signature alone, get a certificate for the token's identity from the
bound instance's certificate authority, sign the envelope's DSSE
pre-authentication encoding with the key, and log the signature in the
instance's log (79, 11, C.9). It SHALL keep the token, the key and the
certificate nowhere once the signature is made (64,
`timber-keeps-no-credential`).

#### Scenario: Signed in a job

- **WHEN** the profile bound to sign as `main` signs a provenance claim in a job whose ID token names main's workflow
- **THEN** the envelope holds the claim and one signature naming `main`, carrying the certificate for the job's identity and the log's entry, and the signature verifies against the certificate's key over the envelope's pre-authentication encoding

#### Scenario: Two signatures in one job

- **WHEN** the profile signs two claims in one job
- **THEN** each signature carries a certificate of its own for a key of its own, and the job's ID token was asked for twice

### Requirement: sign signs as the bound identity alone

sign SHALL sign only as the identity the profile is bound to sign as;
asked to sign as any other identity it SHALL answer absent naming that
identity and reach nothing (79, 11, core.8).

#### Scenario: Asked to sign as another

- **WHEN** the profile bound to sign as `main` is asked to sign as `desk`
- **THEN** the answer is absent from the signer naming `desk`, and nothing is reached

### Requirement: A job that gives no ID token is no identity at hand

Where the process holds no means to ask the job's ID token, as outside
GitHub Actions or in a job without the `id-token: write` permission,
sign SHALL answer absent naming the identity and saying the job gives
no ID token, and SHALL reach nothing (79).

#### Scenario: A job with no ID token permission

- **WHEN** the profile bound to sign as `main` signs in a process whose environment names no ID token request
- **THEN** the answer is absent naming `main` and saying the job gives no ID token, and nothing is reached

#### Scenario: The token taken away after a signature

- **WHEN** a claim is signed, the job's ID token request then taken away, and a claim signed again
- **THEN** the second sign answers absent naming the identity

### Requirement: A service that cannot be reached is unreadable at sign

Where the job's token endpoint, the certificate authority or the log
cannot be reached, or answers with a failure of its own, sign SHALL
answer unreadable naming which and carrying its words, never absent and
never refused, once its last try ends, and nothing SHALL be signed (58,
59). An answer of the job's token endpoint that is not a success SHALL be
told by its status alone, and no word of its body repeated
(`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A token endpoint that refuses

- **WHEN** the job's token endpoint answers 403 with a body that repeats the job's bearer
- **THEN** the answer is unreadable naming the token endpoint and the status 403, and holds nothing of the body

#### Scenario: No log at its address

- **WHEN** the bound instance's log is a loopback port nothing listens on, and the profile signs a claim
- **THEN** the answer is unreadable once its last try ends, naming the log and carrying the client's words for the failed connection, and each try asked a certificate of its own with the one ID token

### Requirement: A signature whose service is unreached or busy is made again

Where the certificate authority, the log or the timestamp authority
cannot be reached within five seconds, does not answer within thirty, or
answers 429, 502, 503 or 504, sign SHALL make the whole signature again,
a key, a certificate and an entry of its own, with the one ID token, on
the family's backoff: five tries at most, the waits from one second,
twice as long after each, thirty seconds in all. Any other answer of a
service SHALL NOT be tried again.

#### Scenario: A log slow to answer

- **WHEN** the bound instance's log takes six seconds to answer the upload, and the profile signs a claim
- **THEN** the claim is signed in one try, and the log was asked once

#### Scenario: A busy log

- **WHEN** the bound instance's log answers 503 to the first upload and 504 to the second, and takes the third, and the profile signs a claim
- **THEN** the claim is signed with the third try's certificate and the log's one entry, and the job's ID token was asked once

#### Scenario: A log busy at every try

- **WHEN** the bound instance's log answers 503 to every upload, and the profile signs a claim
- **THEN** the answer is unreadable naming the log and carrying its 503, once the last try ends

#### Scenario: A log that refuses the entry

- **WHEN** the bound instance's log answers 409 to the upload, and the profile signs a claim
- **THEN** the answer is unreadable naming the log and carrying its 409, and the log was asked once

### Requirement: verify reaches no service

verify SHALL tell a signature from the envelope, its certificate and
the log's entry or the timestamp it carries, and the trusted root the profile is bound
to, and SHALL reach no service, the instance's included (142,
`a-bundle-is-verified-under-a-given-root-with-no-service`).

#### Scenario: Verified with every service gone

- **WHEN** an envelope signed in a job is verified against `main`'s listing after the instance's certificate authority and log have stopped
- **THEN** verify names `main`, and no connection is opened

### Requirement: verify checks the certificate and the log under the root

Under a root that names a log, verify SHALL count a signature only where its certificate chains to a
certificate authority the root names, valid at the time the log or a
timestamp authority the root names gives the signature (143); the
certificate's timestamp from a certificate log the root names holds;
the log's entry is included under a key the root names and describes
this signature; and the signature verifies over the envelope's
pre-authentication encoding.

#### Scenario: A certificate from another authority

- **WHEN** an envelope's certificate was issued by an authority the bound root does not name
- **THEN** verify is refused, saying none of the signers checked made it, with the verifier's words on the chain

#### Scenario: An entry the log does not hold

- **WHEN** an envelope's log entry carries an inclusion proof that does not reach a checkpoint signed by a log the root names
- **THEN** verify is refused, saying none of the signers checked made it, with the verifier's words on the entry

#### Scenario: The payload changed after signing

- **WHEN** an envelope's payload is changed after it was signed and logged
- **THEN** verify is refused, saying none of the signers checked made it

### Requirement: A signature of an instance that keeps no log is told by its timestamp

verify SHALL count a signature with no log entry only under a root that names no
log and no certificate log, where a timestamp authority that the root names
signed the time of that very signature, its certificate chains to an authority
that the root names and was valid then, and the signature verifies over the
envelope's pre-authentication encoding
(`a-workflows-signature-with-no-log-entry-counts-by-its-instances-timestamp@9446ac4b6155`).

#### Scenario: No time, or another's

- **WHEN** such a signature carries no timestamp, one of another signature, one of an authority that the root does not name, or one outside its certificate's life
- **THEN** verify is refused

#### Scenario: A log entry taken away

- **WHEN** a signature of an instance that keeps a log has lost its entry, and carries a timestamp in its place
- **THEN** verify is refused

### Requirement: The public root has GitHub's own instance beside it

GitHub signs for a workflow of a private repository by an instance of its own,
which keeps no log. Beside the public-good root, verify SHALL hold that
instance's root, as the pinned Sigstore crates carry it, and SHALL tell by it
only a signature with no log entry. A root that the host's configuration gives
SHALL stand alone.

#### Scenario: A private repository's workflow

- **WHEN** a run on `main` signed with no log entry, by an instance that keeps no log, with a timestamp of its authority, and its workflow is listed
- **THEN** verify names the signer and the run on `main`, and nothing is reached

### Requirement: verify tells a signature by the identity its certificate names

verify SHALL answer the first signer given, in order, whose listing's
identity the signature's certificate names, issued by GitHub Actions'
token issuer. The name the envelope gives its signer SHALL decide
nothing (core.7). Where no listing names it, verify SHALL be refused
naming the signers checked, its words naming the identity the
certificate names (S5, 9, 80).

#### Scenario: The envelope names another signer

- **WHEN** an envelope signed in main's workflow is changed to name `desk` as its signer, and verified against `desk` listed by a key and `main` listed by main's workflow
- **THEN** verify names `main`

#### Scenario: The same workflow on another branch

- **WHEN** an envelope signed in a run of `ci.yml` on `refs/heads/dev` is verified against `main` listed by `ci.yml@refs/heads/main`
- **THEN** verify is refused naming `main` as checked, its words naming the identity `ci.yml@refs/heads/dev`

#### Scenario: No signer checked is listed by a workflow

- **WHEN** an envelope signed in a run of `ci.yml` on `refs/heads/main` is verified against `desk` listed by a key alone
- **THEN** verify is refused naming `desk` as checked, its words saying no signer checked is listed by a workflow identity and naming the identity `ci.yml@refs/heads/main`, and nothing is reached

### Requirement: verify names the run a signature was made in

verify SHALL answer, beside the signer, the run its certificate names:
the branch the run ran on, where the certificate's source ref is
`refs/heads/<branch>`, or none where it is another ref, and the revision
the run ran at, the certificate's source digest (13,
`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: A run on main

- **WHEN** an envelope signed in a run on `refs/heads/main` at revision `4f2a9c1` is verified
- **THEN** verify names the signer and the run on `main` at `4f2a9c1`

#### Scenario: A run of a tag

- **WHEN** an envelope signed in a run on `refs/tags/v1.0.0` at revision `4f2a9c1` is verified
- **THEN** verify names the signer and a run on no branch at `4f2a9c1`

### Requirement: A workflow identity is never told expired

verify SHALL answer a workflow identity's signature not expired: the
certificate's short life is checked against the time the log or a
timestamp authority gives, and a later change of the root neither makes
the signature good nor breaks it (81, 143).

#### Scenario: Verified long after the certificate's life

- **WHEN** an envelope whose certificate lived ten minutes is verified a day later
- **THEN** verify names its signer, not expired

### Requirement: An envelope of another form is refused unreached

Where every listing of the profile's form among the signers checked
parses, verify SHALL be refused, saying none of the signers checked
made it and reaching nothing, for an envelope whose signatures carry no
certificate, as a host key's or a key service's do (80).
A listing of the profile's form that does not parse makes verify
unreadable first, as a workflow identity's listing requires
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A host key's envelope

- **WHEN** the profile verifies an envelope carrying only an Ed25519 signature against `main`'s listing, which parses
- **THEN** it is refused, saying none of the signers checked made it, and nothing is reached

### Requirement: The profile signs through the instance it is bound to

The profile SHALL sign through the certificate authority and the log
that its bound instance's signing configuration names, and verify under
that instance's trusted root: Sigstore's public-good instance as the
pinned Sigstore crates carry it, unless the host names another (C.9,
118).

#### Scenario: The given instance

- **WHEN** the profile is bound with no instance named
- **THEN** it verifies under Sigstore's public-good trusted root as the pinned crates carry it, and signs through the authority and the log its signing configuration names

#### Scenario: A stand-in instance

- **WHEN** the profile is bound to a stand-in instance's trusted root and signing configuration
- **THEN** it signs through the stand-in's authority and log, and an envelope that a GitHub Actions job signed under the public-good instance is refused under the stand-in's root

### Requirement: The profile can be bound to verify only

The profile SHALL be bindable with no identity to sign as, for a host
that verifies and signs nothing: verify then tells a signature exactly
as a profile bound to sign does, and sign answers absent for every
identity, saying no identity is at hand, and reaches nothing (79, 80).

#### Scenario: Sign on a host that only verifies

- **WHEN** the verify-only profile is asked to sign a claim as any identity
- **THEN** it answers absent, saying no identity is at hand, and nothing is reached

### Requirement: The signer group passes against a stand-in instance and in a job

The profile SHALL pass the conformance suite's signer group in its own
tests twice: in `check-subcutaneous` against an in-process stand-in instance,
its token endpoint, certificate authority, certificate log and log made
with keys of the test's own under a trusted root naming them; and by
hand in a GitHub Actions job against Sigstore's public-good instance
(93, core.38).

#### Scenario: The signer group over the stand-in

- **WHEN** the profile's tests run the signer group over a rig whose instance is the in-process stand-in
- **THEN** every scenario passes but `an expired identity` and `a signer that cannot be reached`, each reported not applicable with its reason

#### Scenario: The signer group in a job

- **WHEN** `moon run command:keyless` runs in a GitHub Actions job with the `id-token: write` permission
- **THEN** the signer group passes against Sigstore's public-good instance, signing as the job's own workflow identity

### Requirement: verify tells a pool's record as it tells a claim

A pool's signed run record is an envelope in DSSE's own form, whose one
signature carries under `material` the `mediaType` and the
`verificationMaterial` of Sigstore's bundle. verify
SHALL tell it as it tells a claim of a workflow's: by the bundle that it
rebuilds from the envelope and that material, under the bound root and by the
listing (142, `a-carried-act-counts-only-by-its-makers-own-signature`).

#### Scenario: A pool's record

- **WHEN** a pool's run record, read by the sluice landing, is verified against `forge` listed by its workflow on `main` under the root of its instance
- **THEN** verify names `forge` and the run on `main` at its revision, and nothing is reached

#### Scenario: Material that names no form, or another

- **WHEN** a signature's `material` is the verification material alone, or its `mediaType` is not `application/vnd.dev.sigstore.bundle.v0.3+json`
- **THEN** verify is refused, saying which form it reads

#### Scenario: A signature beside another payload

- **WHEN** the signature and the material of one record stand beside the payload of another
- **THEN** verify is refused
