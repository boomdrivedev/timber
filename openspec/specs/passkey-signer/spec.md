# passkey-signer Specification

## Purpose
The signer seam (B.4) bound to a member's passkey: a claim a member
signed on their own device with a short-lived key, certified to their
member id on a passkey assertion, told apart offline under the root a
policy names (142, 143).

## Requirements

### Requirement: The profile reads a member listed under a root

reads SHALL answer that the profile reads a listing that the policy
hands with a root, a member listed by `passkey`, whether or not its root
parses, and SHALL read no other listing. It SHALL reach nothing to
answer (`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A member listed

- **WHEN** reads is asked of `chuck`, listed by `passkey = "mbr_7Q2@acme"` with the root `acme`
- **THEN** it answers that the profile reads it, and nothing is reached

#### Scenario: Listings of other forms

- **WHEN** reads is asked of the listings `hello`, `ssh-ed25519 AAAA… host@laptop`, a KMS key ARN and a GitHub workflow's identity, none handed with a root
- **THEN** it answers that the profile reads none of them

### Requirement: A member's signature carries its certificate and the log's entry

A member's signature SHALL carry, as its material, the certificate of
the short-lived key it was made with and the root's log entry that
holds it, in the form Sigstore's bundle writes them. A signature that
carries neither SHALL be refused, saying none of the signers checked
made it, and nothing SHALL be reached (80).

#### Scenario: A host key's envelope

- **WHEN** the profile verifies an envelope carrying only an Ed25519 signature against `chuck`'s listing
- **THEN** it is refused, saying none of the signers checked made it, and nothing is reached

### Requirement: verify reaches no service

verify SHALL tell a member's signature from the envelope, the
certificate and log entry it carries, and the root its listing is
handed with, and SHALL reach no service: no certificate authority, no
log and no relying party (142,
`a-bundle-is-verified-under-a-given-root-with-no-service`).

#### Scenario: Verified with every service gone

- **WHEN** an envelope a member signed under the stand-in root is verified against their listing after the stand-in's authority and log have stopped
- **THEN** verify names the member's signer, and no connection is opened

### Requirement: verify checks the certificate and the log under the root

verify SHALL count a member's signature only where its certificate
chains to a certificate authority the root names, valid at the time the
root's log gives the entry; the entry is included under a log key the
root names and holds this signature; and the signature verifies with
the certificate's key over the envelope's pre-authentication encoding.

#### Scenario: A certificate from another authority

- **WHEN** a member's certificate was issued by an authority the listing's root does not name
- **THEN** verify is refused, saying none of the signers checked made it, with the verifier's words on the chain

#### Scenario: An entry no log of the root holds

- **WHEN** a member's log entry carries an inclusion proof that reaches no checkpoint a log key of the root signed
- **THEN** verify is refused, saying none of the signers checked made it, with the verifier's words on the entry

#### Scenario: The payload changed after signing

- **WHEN** a member's envelope's payload is changed after it was signed and logged
- **THEN** verify is refused, saying none of the signers checked made it

### Requirement: verify checks the passkey assertion over the certificate's key

verify SHALL count a member's signature only where its certificate
holds a passkey assertion of type `webauthn.get` whose challenge is the
SHA-256 of the certificate's own public key, whose authenticator data
names the relying party the certificate names, the user present and
verified, and whose signature verifies with the passkey's public key
the certificate names (142,
`a-member-signs-with-a-short-lived-key-on-their-device`).

#### Scenario: A certificate with no assertion

- **WHEN** a certificate the root's authority issued for a member's key holds no passkey assertion
- **THEN** verify is refused, saying none of the signers checked made it, and saying the certificate holds no passkey assertion

#### Scenario: An assertion over another key

- **WHEN** a certificate holds a passkey assertion whose challenge is the digest of another key than the certificate's
- **THEN** verify is refused, saying the assertion is not over the certificate's key

#### Scenario: An assertion with the user not verified

- **WHEN** a certificate's passkey assertion's authenticator data says the user was present and not verified
- **THEN** verify is refused, saying the user was not verified

### Requirement: verify tells a signature by the member its certificate names

verify SHALL answer the first signer given, in order, whose listing
names the member the certificate names under that listing's root, and
SHALL name that member in its answer. The name the envelope gives its
signer SHALL decide nothing (core.7). Where no listing names that
member under its root, verify SHALL be refused naming the signers
checked and the member the certificate names (9, 80).

#### Scenario: Another member of the same account

- **WHEN** an envelope `mbr_9K4` signed under `acme` is verified against `chuck`, listed by `mbr_7Q2@acme`
- **THEN** verify is refused naming `chuck` as checked, its words naming the member `mbr_9K4`

#### Scenario: The same member under another root

- **WHEN** an envelope `mbr_7Q2` signed under the root `other` is verified against `chuck`, listed by `mbr_7Q2@acme`
- **THEN** verify is refused naming `chuck` as checked, its words naming the root `acme` and the verifier's words on the signature under it

#### Scenario: The envelope names another signer

- **WHEN** a member's envelope is changed to name `desk` as its signer and verified against `desk`, listed by a host key, and `chuck`, listed by the member under `acme`
- **THEN** verify names `chuck` and the member `mbr_7Q2`

### Requirement: A member's signature is never told expired

verify SHALL answer a member's signature not expired: the certificate's
short life is checked against the time the root's log gives the entry,
and a later change of the root neither makes the signature good nor
breaks it (81, 143,
`another-systems-root-counts-only-where-the-policy-names-it`).

#### Scenario: Verified long after the certificate's life

- **WHEN** a member's envelope whose certificate lived five minutes is verified a day later
- **THEN** verify names its signer, not expired

#### Scenario: A root that rotated its authority

- **WHEN** the root's file names the authority that issued a member's certificate with an end after the entry's time and before now, beside a newer authority
- **THEN** verify names the member's signer, not expired

### Requirement: A listing whose root cannot be read is unreadable

verify SHALL answer unreadable, naming the signer and its root, where
the listing is handed with a root that does not parse as a trusted
root or names no certificate authority or no log, and SHALL tell
nothing (58, `a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A root that names no log

- **WHEN** `chuck`'s listing is handed with a root that names a certificate authority and no log
- **THEN** verify answers unreadable naming `chuck` and the root `acme`, saying it names no log

### Requirement: The profile never signs

sign SHALL answer absent for every identity, saying a member signs on
their own device, and SHALL reach nothing: timber holds no key that
signs as a member
(`a-member-signs-with-a-short-lived-key-on-their-device`,
`timber-signs-only-what-its-own-party-observed`).

#### Scenario: Asked to sign as a member

- **WHEN** the profile is asked to sign a promotion as `chuck`
- **THEN** it answers absent naming `chuck`, saying a member signs on their own device, and nothing is reached

### Requirement: The signer group passes over a stand-in root

The profile SHALL pass the conformance suite's signer group in its own
tests in `check-fast`, its signatures made by a stand-in member's
device: a passkey in software, a certificate authority and a log made
with keys of the test's own, under a root naming them (93, core.38).

#### Scenario: The signer group over the stand-in

- **WHEN** the profile's tests run the signer group over a rig whose signing is the stand-in member's device
- **THEN** every scenario passes but `an expired identity` and `a signer that cannot be reached`, each reported not applicable with its reason
