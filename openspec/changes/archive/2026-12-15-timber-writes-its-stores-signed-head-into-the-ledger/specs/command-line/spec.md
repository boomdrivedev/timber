# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Promote is bound by the host's ledger and signs nothing`
- TO: `### Requirement: Promote is bound by the drive's store and signs nothing but its store's head`

## MODIFIED Requirements

### Requirement: Promote is bound by the drive's store and signs nothing but its store's head

`timber promote` SHALL be bound by the host's bindings file or the
givens: the landing, the policy, the store opened and never made, the
drive's store, the host's signer to sign its store's head alone, and
every other signer profile verify-only. It SHALL sign no claim, and
SHALL make no host key (118, `only-the-gate-accepts-or-promotes`).

#### Scenario: A promote with a ledger and a signer written

- **WHEN** `timber promote --signed` runs with a move a member signed on a host whose file names a `[signing]` signer
- **THEN** the move is appended to the chain in the drive's store, that signer signs no claim, and the store it is bound to is not made
