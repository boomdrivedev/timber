# Spec Delta

## ADDED Requirements

### Requirement: The fake keys answer what a test sets

The fake of the keys' seam SHALL answer, for each domain a test sets,
each key's principal, registration and revocation, and each act's
standing as the test scripts it by the act's envelope or its place, or by
the heads that the test sets. It
SHALL answer an act it is told nothing of as counting for good where its
key is held and not revoked. It SHALL record each call and let a test
script each answer unreadable.

#### Scenario: An act scripted to wait

- **WHEN** a test scripts the act of `chuck`'s move to wait, and the core asks how it stands
- **THEN** the fake answers waiting, and its calls name the domain, the key and the place

#### Scenario: An act told nothing of

- **WHEN** a test sets `chuck`'s key as held, and the core asks how an act of it stands
- **THEN** the fake answers that it counts for good

#### Scenario: A domain no test set

- **WHEN** holder is asked in a domain that no test set
- **THEN** the fake answers unreadable naming the domain, and unheld says that the host holds no ledger of it

### Requirement: The fake drive store places each envelope it holds

The fake drive store SHALL give each event it holds its number, from 1 in
the order recorded, and SHALL answer the place of an envelope by it. It
SHALL let a test script an envelope as held with no place yet.

#### Scenario: Two records placed

- **WHEN** a test appends a promotion and then records a signed policy, and asks the place of each
- **THEN** the numbers are 1 and 2

## MODIFIED Requirements

### Requirement: The fake signer tells a scripted identity as a member

The fake signer SHALL let a test script an identity as a member under a
root, by their principal's id and key, and SHALL tell each signature that
identity made as made by that member, and every other identity's with no
member, so the core's checks of a person's move are played over the fakes
(`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: A member scripted

- **WHEN** a test scripts `chuck` as the principal `sha256:7c2f…` under `acme`, and the fake signer verifies an envelope `chuck` signed
- **THEN** it names `chuck`, not expired, made by the member `sha256:7c2f…` with the key scripted

#### Scenario: A key's identity

- **WHEN** a test scripts `desk` with no member, and the fake signer verifies an envelope `desk` signed
- **THEN** it names `desk` and no member
