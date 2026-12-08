# Spec Delta

## ADDED Requirements

### Requirement: Every host binds the passkey profile for verify

The binding SHALL bind the passkey profile on every host and for every
command that binds a signer profile, verify-only and after the others,
so a member's signature is told on any host whatever it signs with (80,
92). Binding it SHALL read, make and reach nothing: a member's root
comes with the policy's listing.

#### Scenario: A host key host verifying

- **WHEN** a host whose `[signing]` names a host key is bound for verify
- **THEN** the signers bound end with the passkey profile, verify-only, and nothing is read for it

#### Scenario: Status

- **WHEN** a host is bound for status
- **THEN** the passkey profile is bound verify-only beside the others, and the binding names no signer

### Requirement: No `[signing]` names a member

A `[signing]` table that names `passkey` SHALL be unreadable naming the
file and `[signing]`, saying a member signs on their own device and no
host signs as one, and nothing SHALL be read or written
(`a-member-signs-with-a-short-lived-key-on-their-device`).

#### Scenario: A host told to sign as a member

- **WHEN** the file's `[signing]` names `passkey = "mbr_7Q2@acme"`
- **THEN** publish, promote and follow answer unreadable naming the file and `[signing]`, and nothing is read or written

### Requirement: Promote binds no signer to sign

`timber promote`, asked or recording a signed move, SHALL bind no
signer to sign: every signer profile verify-only, `[signing]` and the
given host key neither read nor made for it, beside the landing, the
policy, the store opened and never made, and the keeper of the drive's
store (`only-the-gate-accepts-or-promotes`).

#### Scenario: A host with no bindings file records a member's move

- **WHEN** `timber promote --signed` runs on a host with no bindings file, given a move a member signed
- **THEN** it is appended to the chain in the drive's store, no host key is read or made, and no layout is made

## RENAMED Requirements

- FROM: `### Requirement: `timber follow` binds as promote does`
- TO: `### Requirement: `timber follow` binds the host's signer to sign each move`

## MODIFIED Requirements

### Requirement: `timber follow` binds the host's signer to sign each move

`timber follow` SHALL be bound by the landing and the policy as the file
names them or as given, the store opened and never made, the keeper of
the drive's store, and the host's signer to sign each move, the one
`[signing]` names or else the given host key, every other signer
profile verify-only (118, C.8,
a-channel-move-is-signed-by-whoever-makes-it). Where the binding holds
no signer, follow SHALL answer absent naming `[signing]` before
anything is read.

#### Scenario: A host with no bindings file follows a publish

- **WHEN** `timber follow <version>` runs on a host with no bindings file, `beta` following each publish and the policy letting the host's name claim a promotion
- **THEN** `beta`'s move is signed by the given host key as the host's name and appended to its chain in the drive's store, and no layout is made

#### Scenario: A key service signs the moves

- **WHEN** the file's `[signing]` names `kms` with a key ARN, and `timber follow` moves a channel
- **THEN** the promotion is signed as that ARN through the key service signer, and the host key is bound verify-only

#### Scenario: No signer bound

- **WHEN** `timber follow` runs with a binding that holds no signer
- **THEN** it answers absent naming `[signing]`, and nothing is read, signed or appended
