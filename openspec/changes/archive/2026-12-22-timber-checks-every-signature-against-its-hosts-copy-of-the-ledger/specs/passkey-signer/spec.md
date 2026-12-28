# Spec Delta

## ADDED Requirements

### Requirement: The profile reads a person listed under a pinned domain

reads SHALL answer that the profile reads a listing that names a person
by a principal's id under a root that pins a trust domain, and SHALL read
no other listing. It SHALL reach nothing to answer
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A person listed

- **WHEN** reads is asked of `chuck`, listed by `key = "sha256:7c2f…@acme"` under the root `acme`, which pins `sha256:4c1f…`
- **THEN** it answers that the profile reads it, and no ledger is asked

#### Scenario: Listings of other forms

- **WHEN** reads is asked of a host key's line, a KMS key ARN, a GitHub workflow's identity and a signer of every machine
- **THEN** it answers that the profile reads none of them

### Requirement: A person's signature is an sshsig in timber-claim

verify SHALL count a person's signature only where it is an `sshsig` in
the namespace `timber-claim`, by a passkey, a security key or a plain key
that the ledger holds, over the DSSE encoding of the envelope's payload
type and payload, and a passkey's or a security key's carries the
user-present flag (`a-person-signs-each-act-with-the-key-itself`).

#### Scenario: A security key's signature

- **WHEN** `chuck` signs a move's encoding with their security key through `ssh-keygen -Y sign -n timber-claim`
- **THEN** verify names `chuck`, and that a touch made it

#### Scenario: A passkey's signature

- **WHEN** `chuck` signs the same encoding with a passkey, in WebAuthn's form of an `sshsig`
- **THEN** verify names `chuck`, and that a touch made it

#### Scenario: Another namespace

- **WHEN** the same key signs the same encoding in the namespace `boom`
- **THEN** verify is refused, saying none of the signers checked made it

#### Scenario: No touch

- **WHEN** a security key's signature carries no user-present flag
- **THEN** verify is refused, saying the signature carries no presence flag

#### Scenario: The payload changed after signing

- **WHEN** the envelope's payload is changed after `chuck` signed it
- **THEN** verify is refused, saying none of the signers checked made it

### Requirement: verify asks the ledger's keys and no other service

verify SHALL tell a person's signature from the envelope and from the
keys' seam, and SHALL call no certificate authority, log or relying
party. It SHALL ask the keys' seam only of a signature in `timber-claim`
and only for a listing that may claim the envelope's kind; a domain it
cannot read SHALL be unreadable, naming the signer, the root and the
domain.

#### Scenario: A host key's provenance

- **WHEN** the policy lists `chuck` for `promotion`, and a provenance that a host key signed is verified
- **THEN** the profile refuses it, and the keys' seam is asked nothing

#### Scenario: A domain that cannot be read

- **WHEN** a move `chuck` signed is verified on a host whose keys' seam answers `acme`'s domain unreadable
- **THEN** verify is unreadable naming `chuck`, `acme` and the domain

### Requirement: verify names the principal who holds the key

verify SHALL answer the first signer given, in order, whose listing names
the principal for whom the listing's domain holds the key that made the
signature, with that principal's id, the key and whether a touch made it.
Where no listing names that principal, or the domain holds no such key,
verify SHALL be refused, naming the signers checked and the key's
fingerprint.

#### Scenario: Another person of the same account

- **WHEN** an envelope `dana` signed is verified against `chuck` alone, both principals of `acme`'s domain
- **THEN** verify is refused naming `chuck` as checked, its words naming `dana`'s principal and the key's fingerprint

#### Scenario: A key the ledger never held

- **WHEN** an envelope that a security key of no ledger signed is verified against `chuck`
- **THEN** verify is refused naming `chuck` as checked and the key's fingerprint

#### Scenario: The envelope names another signer

- **WHEN** `chuck`'s envelope is changed to name `desk`, a host key's signer, and is verified against both
- **THEN** verify names `chuck`

### Requirement: A person's signature is never told expired by a time

verify SHALL answer a person's signature not expired, and SHALL name the
person who made it whether or not the key was revoked since: whether the
act still counts is told by the ledger's order (`act-standing`), and
never by a time.

#### Scenario: A key revoked since

- **WHEN** `chuck` signs a move, and the ledger then takes the revocation of that key
- **THEN** verify names `chuck`, not expired, and the act's standing is asked apart

### Requirement: The signer group passes over software keys

The profile SHALL pass the conformance suite's signer group in its own
tests in `check-fast`, its signatures made by a security key, a passkey
and a plain key in software, held by a fake of the keys' seam (93,
core.38).

#### Scenario: The signer group over software keys

- **WHEN** the profile's tests run the signer group over a rig that signs with a security key in software
- **THEN** every scenario passes but `an expired identity` and `a signer that cannot be reached`, each reported not applicable with its reason

## MODIFIED Requirements

### Requirement: The profile never signs

sign SHALL answer absent for every identity, saying that a person signs
with their own key, and SHALL reach nothing: timber holds no key that
signs as a person (`a-person-signs-each-act-with-the-key-itself`,
`timber-signs-only-what-its-own-party-observed`).

#### Scenario: Asked to sign as a member

- **WHEN** the profile is asked to sign a promotion as `chuck`
- **THEN** it answers absent naming `chuck`, saying a person signs with their own key, and nothing is reached

## REMOVED Requirements

### Requirement: The profile reads a member listed under a root

**Reason**: A person signs each act with the key itself, and no certificate authority signs for a person (`a-person-signs-each-act-with-the-key-itself`).
**Migration**: "The profile reads a person listed under a pinned domain" holds the listing.

### Requirement: A member's signature carries its certificate and the log's entry

**Reason**: A person signs each act with the key itself, and no certificate authority signs for a person (`a-person-signs-each-act-with-the-key-itself`).
**Migration**: "A person's signature is an sshsig in timber-claim" holds the form.

### Requirement: verify reaches no service

**Reason**: A person signs each act with the key itself, and no certificate authority signs for a person (`a-person-signs-each-act-with-the-key-itself`).
**Migration**: "verify asks the ledger's keys and no other service" holds what verify reads.

### Requirement: verify checks the certificate and the log under the root

**Reason**: A person signs each act with the key itself, and no certificate authority signs for a person (`a-person-signs-each-act-with-the-key-itself`).
**Migration**: The ledger's proof of the key takes the certificate's place; see `account-ledger-copy`.

### Requirement: verify checks the passkey assertion over the certificate's key

**Reason**: A person signs each act with the key itself, and no certificate authority signs for a person (`a-person-signs-each-act-with-the-key-itself`).
**Migration**: "A person's signature is an sshsig in timber-claim" holds the presence flag, signed over the act itself.

### Requirement: verify tells a signature by the member its certificate names

**Reason**: A person signs each act with the key itself, and no certificate authority signs for a person (`a-person-signs-each-act-with-the-key-itself`).
**Migration**: "verify names the principal who holds the key" holds it.

### Requirement: A member's signature is never told expired

**Reason**: A person signs each act with the key itself, and no certificate authority signs for a person (`a-person-signs-each-act-with-the-key-itself`).
**Migration**: "A person's signature is never told expired by a time" holds it.

### Requirement: A listing whose root cannot be read is unreadable

**Reason**: A person signs each act with the key itself, and no certificate authority signs for a person (`a-person-signs-each-act-with-the-key-itself`).
**Migration**: `account-ledger-copy` holds a domain that cannot be read.

### Requirement: The signer group passes over a stand-in root

**Reason**: A person signs each act with the key itself, and no certificate authority signs for a person (`a-person-signs-each-act-with-the-key-itself`).
**Migration**: "The signer group passes over software keys" holds it.
