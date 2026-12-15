# Spec Delta

## ADDED Requirements

### Requirement: The drive store answers its tree

The drive store SHALL answer tree with its store's name, its drive, the
number of events in its log and the root of the tree over their leaves
in the family's one form, read from the store as its source holds it,
and absent where its log holds no event
(`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`).

#### Scenario: A store of two events

- **WHEN** tree is asked of the store of `local` after a publish and a refusal were recorded in it
- **THEN** it answers the store `timber`, the drive `local`, the size 2 and the root over the two events' leaves

#### Scenario: An empty store

- **WHEN** tree is asked of a store whose log holds no event
- **THEN** it answers absent, naming the store

### Requirement: The signer answers the key it signs a note with

A signer SHALL answer note key, given an identity, with the public half
in OpenSSH's form of the key that signs a note as that identity, read
at the moment of use, reading no secret into its answer and making no
key, and absent naming the identity where no such key is at hand.

#### Scenario: A host key's note key

- **WHEN** the host key bound as `deneb` is asked its note key as `deneb`
- **THEN** it answers the `ssh-ed25519` public half of its key file, and signs nothing

### Requirement: The signer signs a note

A signer SHALL sign a note, given an identity and a note's text, by
answering the text as a C2SP signed note with one Ed25519 signature
under the key name that is the text's first line; a signer whose key is
no Ed25519 key SHALL refuse, naming the key's kind, and sign nothing.

#### Scenario: A note signed

- **WHEN** the host key bound as `deneb` signs the text of a checkpoint whose origin is `boomdrive.dev/timber/d1`
- **THEN** the answer is that text and one signature line under `boomdrive.dev/timber/d1` that verifies under the key's public half

#### Scenario: A key service's key

- **WHEN** the key service signer is asked to sign a note
- **THEN** it refuses naming the key as `ecdsa-sha2-nistp256`, and reaches no key service

### Requirement: A store's head is an event of the trust domain's ledger

The seams SHALL define a store's head as an event of the trust domain's
ledger, beside the key events: its store, its drive, its host, its size,
its root, its checkpoint as written and the moment it was written,
readable by a program and read back as the same value (57,
`each-account-has-one-ledger-of-its-keys-and-its-stores-heads`).

#### Scenario: A head read back

- **WHEN** an entry holding the head of `timber_local` at size 12, with its checkpoint, is written in its machine-readable form and read back
- **THEN** it is the same entry, its checkpoint byte for byte
