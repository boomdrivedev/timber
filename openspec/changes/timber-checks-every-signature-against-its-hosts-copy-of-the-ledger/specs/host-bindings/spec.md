# Spec Delta

## ADDED Requirements

### Requirement: Every host binds the profile of a person's key for verify

The binding SHALL bind the profile of a person's key on every host and
for every command that binds a signer profile, verify-only and after the
others, so a person's signature is told on any host whatever it signs
with (80, 92). Binding it SHALL read, make and reach nothing.

#### Scenario: A host key host verifying

- **WHEN** a host whose `[signing]` names a host key is bound for verify
- **THEN** the signers bound end with the profile of a person's key, verify-only, and nothing is read for it

#### Scenario: Status

- **WHEN** a host is bound for status
- **THEN** the profile of a person's key is bound verify-only beside the others, and the binding names no signer

### Requirement: The binding holds the keys of the host's ledgers

The core's one binding SHALL hold the keys' seam, bound to the host's own
domain's ledger and to the copy of each account's ledger that the serving
process keeps. Binding it SHALL open no ledger and start no process; in a
CI job it SHALL hold no account's ledger.

#### Scenario: A binding that opens nothing

- **WHEN** a host attached to an account is bound for apply
- **THEN** no copy of the ledger is opened, no serving process is started, and `ledger_local` is not read

#### Scenario: A CI job's binding

- **WHEN** a GitHub Actions job is bound for publish
- **THEN** the keys' seam holds no account's ledger, and nothing is read for it

## MODIFIED Requirements

### Requirement: Every host binds every signer profile for verify

The binding SHALL bind every signer profile on every host: the one
`[signing]` names first, signing as its signer, and the others
verify-only, the profile of a person's key last, so a claim made by any kind of
signer is told on any host whatever it signs with (80, 92). A host whose
file names no `[signing]` SHALL bind the given host key first, signing
as the host's name, for publish and follow, and every profile
verify-only for every other command.

#### Scenario: A host key host

- **WHEN** a host whose `[signing]` names a host key is bound for verify
- **THEN** the signers bound are the host key, signing as its signer, then the key service signer, the workflow identity signer and the profile of a person's key, each verify-only

#### Scenario: A key service host

- **WHEN** a host whose `[signing]` names a KMS key ARN is bound for publish
- **THEN** the binding's signer is that ARN, and the signers bound are the key service signer bound to that key, then the host key, the workflow identity signer and the profile of a person's key, each verify-only

#### Scenario: A CI job's host

- **WHEN** a host whose `[signing]` names the signer `main` and a workflow identity is bound for follow
- **THEN** the binding's signer is `main`, and the signers bound are the workflow identity signer, signing as `main`, then the host key, the key service signer and the profile of a person's key, each verify-only

#### Scenario: A host that names no signer, publishing

- **WHEN** a host whose file names no `[signing]` is bound for publish
- **THEN** the binding's signer is the host's name, and the signers bound are the given host key, signing as it, then the key service signer, the workflow identity signer and the profile of a person's key, each verify-only, and no key is read or made in binding them

#### Scenario: A host that names no signer, following

- **WHEN** a host whose file names no `[signing]` is bound for follow
- **THEN** the binding's signer is the host's name, and the signers bound are the given host key, signing as it, then the key service signer, the workflow identity signer and the profile of a person's key, each verify-only

#### Scenario: A host that signs nothing

- **WHEN** a host whose file names no `[signing]` is bound for verify
- **THEN** every signer profile is bound verify-only, and nothing is read, made or reached in binding them

#### Scenario: A key service host asking status

- **WHEN** a host whose `[signing]` names a KMS key ARN is bound for status
- **THEN** every signer profile is bound verify-only, the key service profile reaching no service, and the binding names no signer

## REMOVED Requirements

### Requirement: Every host binds the passkey profile for verify

**Reason**: The profile that read a member's certificate leaves.
**Migration**: "Every host binds the profile of a person's key for verify".
