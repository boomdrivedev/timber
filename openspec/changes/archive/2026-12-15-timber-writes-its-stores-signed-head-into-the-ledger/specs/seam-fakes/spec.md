# Spec Delta

## ADDED Requirements

### Requirement: The fake drive store answers its tree

The fake drive store SHALL answer tree with a size that counts each
write it held, a publish, a report, a refusal, a policy or an append,
and a root that is a function of that size alone, and absent where it
held none, so the core's write of a head runs over it.

#### Scenario: Two writes

- **WHEN** a test records a publish and a refusal in the fake drive store and asks its tree
- **THEN** it answers the size 2, and asked again after a third write, the size 3 and another root

### Requirement: The fake signer signs a note with a key made in software

The fake signer SHALL answer note key and sign a note with an Ed25519
key made in software that a test sets, so a signed note it answers
verifies under that key's public half; where the test sets none, it
SHALL refuse a note, naming the identity.

#### Scenario: A note the fake signs

- **WHEN** a test sets a software key on the fake signer and asks it to sign a checkpoint's text
- **THEN** the signed note verifies under the key's public half, which note key answers

### Requirement: The fake ledger of a trust domain holds a store's head

The fake ledger of a trust domain SHALL hold a store's head appended
after the head its caller read, as it holds a key event, and answer it
among the entries in order.

#### Scenario: A head after a key event

- **WHEN** a test appends a machine's key event and then a store's head to the fake ledger
- **THEN** entries answers both in order, the head with its checkpoint as appended
