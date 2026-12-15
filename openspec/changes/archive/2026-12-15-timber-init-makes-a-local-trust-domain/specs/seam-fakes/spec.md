## ADDED Requirements

### Requirement: The fake ledger of a trust domain keeps its entries in memory

The fake of the trust domain's ledger SHALL hold its entries in memory,
answer them in order with their numbers and a leaf of its own form that
is the same on every read and differs between entries, take an append
only after its head, record every call, and answer unreadable carrying
a test's scripted words.

#### Scenario: Two entries appended

- **WHEN** a test appends two entries to the fake ledger, each after the head it read, and reads the entries twice
- **THEN** both reads answer entries 1 and 2 with the same two leaves, the leaves differ, and each call is recorded

#### Scenario: The ledger made to fail

- **WHEN** a test scripts the fake ledger's entries to answer unreadable
- **THEN** entries answers unreadable carrying the scripted words, and the call is recorded

### Requirement: The fake policy answers the domains a test sets

The fake policy SHALL answer domains with the roots and digests that a
test set for every revision or for one, and an empty list at a revision
given none; the call SHALL be recorded and faultable as policy-for and
channels are (`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A domain set for one revision

- **WHEN** a test sets the domain `sha256:9be0…` under `local` at one revision, and the core asks domains at that revision and at another
- **THEN** the first answer is `local` with `sha256:9be0…`, and the second an empty list, each call recorded

### Requirement: The fakes make a security key in software

The fakes SHALL make, from a seed, a key of each of the two security key
types that signs a message in the namespace it is given as a security
key signs, with or without the user-presence flag as a test chooses,
and a key that gives no signature, each through weir-sign's signer of a
person's act, reaching no device and no tool
(`every-tool-takes-a-passkey-and-both-security-key-types`).

#### Scenario: A key made present and one made absent

- **WHEN** a test signs one message in `timber-key` with a software `sk-ssh-ed25519` key made present, and again with the same key made absent
- **THEN** weir-sign's check takes the first signature and refuses the second for its user-presence flag

#### Scenario: A key that gives no signature

- **WHEN** a test asks the key made to give no signature to sign a message
- **THEN** it answers a refusal carrying the test's words, and signs nothing

## MODIFIED Requirements

### Requirement: One fake per seam

There SHALL be exactly one fake for each of the eight seams and for the
trust domain's ledger, each implementing that seam's interface and no
other (core.2), holding its state in memory, and needing nothing
outside the process: no network, no file outside a test's own, no key
and no tool.

#### Scenario: The core bound to fakes alone

- **WHEN** a test binds every seam to its fake and asks each fake every one of its operations
- **THEN** each answers with no network, no task runner, no merge queue and no key reached
