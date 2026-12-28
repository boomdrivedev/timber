# Spec Delta

## ADDED Requirements

### Requirement: A gate counts a person's move only once it counts for good

A gate that moves a channel's name or applies an installation SHALL count
a person's move only once the move counts for good (`act-standing`,
`a-release-moves-only-on-a-yes-that-counts-for-good`). A move that waits
SHALL be refused there, naming the store whose head it waits for, and one
that counts for nothing SHALL be refused naming why. The signed policy that
brought the move's signer SHALL count for good too. A policy's move that a
workflow signed SHALL ask no ledger.

#### Scenario: A move that waits

- **WHEN** the head of `stable`'s chain is `chuck`'s move, which no head in the ledger holds, and an installation on `stable` is applied
- **THEN** the apply is refused naming `chuck`'s move and the store's head it waits for, and the target is asked nothing

#### Scenario: A move whose key was revoked first

- **WHEN** the head of `stable`'s chain is `chuck`'s move, whose key's revocation is in the ledger before any head that holds it
- **THEN** the apply is refused naming `chuck`, the key's fingerprint and the revocation's entry

#### Scenario: The policy's move

- **WHEN** the head of `beta`'s chain is the policy's move `main` signed in a run, on a host with no ledger
- **THEN** the move is counted, and the keys' seam is asked nothing

#### Scenario: A signer whom a waiting change brought

- **WHEN** `timber verify` or `timber status` reads `alice`'s move of `stable`, and the signed policy that added `alice` waits for its store's head
- **THEN** the move does not count there, as an apply does not count it

## MODIFIED Requirements

### Requirement: A person's move counts only through a member's signature

Each check SHALL count a `person` move only where the signer seam tells
its signature as made by a member whose key the ledger of a domain that
the policy pins holds, and SHALL refuse one made by a host key, a key
service's key or a workflow identity, naming its signer and the channel,
whatever list the signer is on (`only-the-gate-accepts-or-promotes`,
`a-yes-that-moves-a-channel-is-the-members-signed-ask`).

#### Scenario: A member's move of stable

- **WHEN** the head of `stable`'s chain is a `person` move that `chuck`, a member under `acme` that may sign a person's move of `stable`, signed and which counts for good, and every other check counts
- **THEN** an apply of an installation on `stable` hands the target the head's version, and names `chuck` and the member `sha256:7c2f…` as who asked

#### Scenario: A person's move a host key signed before

- **WHEN** the head of `stable`'s chain is a `person` move made before this change by `desk`, a signer the policy lists by a host key
- **THEN** an apply of an installation on `stable` is refused naming `desk` and `stable`, saying a person's move is signed by a member, and the target is asked nothing
