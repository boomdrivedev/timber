# Spec Delta

## ADDED Requirements

### Requirement: Each command that writes the drive's store binds the host's signer for its head

publish, apply, follow, promote and rebuild SHALL bind the host's
signer, the one `[signing]` names or else the given host key, to sign
their store's head, and the given host key SHALL never be made for a
head (`each-store-writes-its-signed-head-into-the-ledger`).

#### Scenario: A rebuild on a host with no bindings file

- **WHEN** `timber rebuild` re-records a publish on a host with no bindings file whose given host key is there and stands for a machine of the domain
- **THEN** the store's head is signed by the given host key, and no other key is read

## RENAMED Requirements

- FROM: `### Requirement: Promote binds no signer to sign`
- TO: `### Requirement: Promote binds the host's signer to sign its store's head alone`

## MODIFIED Requirements

### Requirement: Promote binds the host's signer to sign its store's head alone

`timber promote`, asked or recording a signed move, SHALL bind the
host's signer, the one `[signing]` names or else the given host key, to
sign its store's head alone, never a claim, and SHALL make no host key,
beside the landing, the policy, the store opened and never made, and the
drive's store; every other signer profile verify-only
(`only-the-gate-accepts-or-promotes`).

#### Scenario: A host with no bindings file records a member's move

- **WHEN** `timber promote --signed` runs on a host with no bindings file, given a move a member signed
- **THEN** it is appended to the chain in the drive's store, no claim is signed, no host key is made, and no layout is made
