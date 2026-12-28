# Spec Delta

## ADDED Requirements

### Requirement: The keys of the host's ledgers are a seam of their own

Beside the trust domain's ledger, the keys SHALL be one interface that
reads and never writes, by which the core learns who holds a key and how
an act stands in a pinned domain, whichever ledger of the host holds that
domain. It SHALL hold `unheld`, `holder` and `standing` and no other
operation, and SHALL name no event of any ledger (core.2).

#### Scenario: The keys' operations

- **WHEN** a reader lists the operations of the keys' interface
- **THEN** it has unheld, holder and standing, and no other, and its code imports nothing of any profile

### Requirement: holder answers who holds a key

holder SHALL answer, given a domain's digest and a public key, the
principal's id that the key was registered for, whether that principal is
an owner, a member, a machine or a host, the entry that registered it and the entry that revoked it, where one did; or that the domain never
held it. A domain that the host holds no ledger of SHALL be unreadable,
naming the domain, and never answered as holding no key.

#### Scenario: A key revoked

- **WHEN** holder is asked for a key registered for the member `sha256:7c2f…` at entry 12 and revoked at entry 35
- **THEN** it answers that principal, that it is a member, 12 and 35

#### Scenario: A machine's key

- **WHEN** holder is asked for a key that an owner registered for the machine `desk`
- **THEN** it answers that machine's id, and that it is a machine

#### Scenario: A key never held

- **WHEN** holder is asked for a key that no entry registered
- **THEN** it answers that the domain never held it, and not absent

#### Scenario: A domain with no ledger here

- **WHEN** holder is asked in a domain that no ledger of the host begins with
- **THEN** it is unreadable naming the domain

### Requirement: standing answers how an act stands

standing SHALL answer, given a domain, a key, a principal, an act's place
and what tells the store's own heads, one of four: for good, with the entry of the head that holds the
act; waiting; revoked, with the revocation's entry; or never held. Given
no place, it SHALL answer by the last head alone, waiting where the key
stands. A head that is not of the store's own tree SHALL hold no act. Each
answer SHALL be readable by a program and read back as the
same value (57).

#### Scenario: An act no head holds

- **WHEN** standing is asked for an act numbered 41 while the newest head of its store in the ledger is at size 40, and its key stands
- **THEN** it answers waiting

#### Scenario: Each answer read back

- **WHEN** each of the four answers is written in its machine-readable form and read back
- **THEN** it is the same answer, with its entry where it names one

### Requirement: The drive store answers where it holds an act

The drive store SHALL answer, given the digest of an envelope, the place
of the event that holds it: its store, its drive, its host and its number
in the store's log; that it holds the envelope with no place yet, while
its event waits for the store's object; or absent. Where it holds the
envelope twice, it SHALL answer the first.

#### Scenario: A move that synced

- **WHEN** the place is asked of a promotion held as event 41 of a store whose object took it
- **THEN** the answer is the store, its drive, the host and 41

#### Scenario: A move that waits

- **WHEN** the place is asked of a promotion whose event the store's object has not taken
- **THEN** the answer is that it is held with no place yet

#### Scenario: An envelope it lacks

- **WHEN** the place is asked of a digest no event of the store holds
- **THEN** the answer is absent

### Requirement: The refusals of an act that does not count for good

A refusal SHALL name, for a person's act that counts for nothing, the
signer, the key's fingerprint and the revocation's entry, or that the
ledger never held the key; and for one that waits, the signer, the act's
digest and the store whose head it waits for (58).

#### Scenario: Each refusal read back

- **WHEN** each of the three refusals is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

## MODIFIED Requirements

### Requirement: A member's listing carries its root

A signer the policy names SHALL carry, where it lists a member, the
member's principal's id, the name of the root they are listed under and
the digest of the trust domain that the root pins, so that no profile
reads a file for it. A listing with no root SHALL be written and read in
the form it had before
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A member's listing read back

- **WHEN** a signer listing a member under `acme`, carrying the domain `acme` pins, is written in its machine-readable form and read back
- **THEN** it is the same signer, carrying the same principal's id, root and domain

#### Scenario: A host key's listing written as before

- **WHEN** a signer listed by a host key is written in its machine-readable form
- **THEN** its bytes are those it had before this change

### Requirement: verify names the member a signature was made by

verify SHALL answer, beside the signer and whether it expired, the member
a signature was made by where its signer profile tells one: the id of the
principal who holds the key, the key, and whether a touch made the
signature. A signature by a host's key, a key service's or a workflow
identity SHALL be answered with no member
(`a-yes-that-moves-a-channel-is-the-members-signed-ask`).

#### Scenario: A member read back

- **WHEN** verify's answer naming `chuck`, not expired, made by the principal `sha256:7c2f…` with a security key's touch, is written in its machine-readable form and read back
- **THEN** it is the same answer

#### Scenario: A key's signature

- **WHEN** verify tells a signature made with a host key
- **THEN** its answer names the signer and no member
