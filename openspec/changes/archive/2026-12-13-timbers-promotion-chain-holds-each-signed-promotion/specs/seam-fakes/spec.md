# Spec Delta

## ADDED Requirements

### Requirement: The fake keeper takes another host's append between a move's appends

The fake keeper SHALL let a test script a promotion that it appends to a
channel's chain just before its nth append to that channel, as another
host on the drive appends between two appends of one move, so that the
nth append is refused as not after the head.

#### Scenario: Another host's claim before the second append

- **WHEN** a test scripts a claim appended to `stable`'s chain before the fake keeper's second append to it, and a first promotion is appended with no predecessor and a second naming the first
- **THEN** the first is held, the scripted claim is held after it, and the second is refused naming the scripted claim as the head and the second as the promotion it refused

## MODIFIED Requirements

### Requirement: A fake keeps its seam's contract

A fake's answers SHALL keep what Part B says of its seam, so that a
fake passes the conformance suite as a profile must (93): bytes held by
digest and never altered (73), the same bytes put twice held once (66,
5), a name moved only from where it is expected (70), a chain never
reordered (122).

#### Scenario: The same bytes put twice

- **WHEN** the fake store is given the same bytes twice
- **THEN** the second answer names the same digest and says the bytes were held already, and the store holds them once

#### Scenario: A name moved from where it is not

- **WHEN** the fake store is asked to move a name from a digest it is not at
- **THEN** it refuses naming the digest the name is at, and the name stays

#### Scenario: Attestations travel with their digest

- **WHEN** an attestation is attached to a digest the fake store holds
- **THEN** claims-of that digest answers it as attached, and claims-of a digest the store does not hold answers absent

#### Scenario: The keeper refuses a stale predecessor

- **WHEN** two promotions are appended to one channel naming the same predecessor
- **THEN** the first is held at the head and the second is refused naming the first as the head and the second as the promotion it refused
