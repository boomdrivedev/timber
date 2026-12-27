# Spec Delta

## ADDED Requirements

### Requirement: Each signature is told in the one signing name of what it is asked as

verify SHALL tell a merge queue's result in the merge queue's signing
name, `sluice-run`, alone, and every claim of timber's in timber's,
`timber-claim`, alone. It SHALL try no signature in a second name. A
signature in the other name SHALL be refused as made by none of the
signers checked, its words naming the name it was made in and the one asked.

#### Scenario: A result signed by sluice

- **WHEN** a record that a computer signed as sluice signs one is verified as a result, against a signer listing its key
- **THEN** verify names that signer

#### Scenario: A result signed in timber's name

- **WHEN** the same statement is signed by the same key in `timber-claim` and verified as a result
- **THEN** verify is refused, its words naming `timber-claim` and `sluice-run`

#### Scenario: A move signed in the merge queue's name

- **WHEN** a promotion is signed by a listed key in `sluice-run` and verified as a claim of timber's
- **THEN** verify is refused, its words naming both names

#### Scenario: sluice's own example

- **WHEN** the signed run that sluice publishes as its example is verified as a result, against its example key
- **THEN** verify names that key's signer

### Requirement: sign signs in timber's name alone

sign SHALL sign every claim in `timber-claim`, a verdict among them, so
nothing that timber signs verifies as a merge queue's result.

#### Scenario: A verdict that timber signed

- **WHEN** the profile signs a claim of the kind verdict and the envelope is verified as a result against its own key
- **THEN** verify is refused

### Requirement: The profile gives the listing that would name a key

Asked for the listing that would name an envelope's maker, the profile
SHALL answer the public key of the envelope's first SSH signature that is
good over its payload in the signing name asked, as a policy's `ssh` line
lists it. It SHALL answer none where no signature is good, and SHALL read
no file.

#### Scenario: A result by a key no policy lists

- **WHEN** the listing is asked of a result that a computer signed
- **THEN** it is `ssh-ed25519` and the key's body, and a signer of that listing is told as the result's maker

#### Scenario: A changed result

- **WHEN** the result's payload is changed after it was signed
- **THEN** the answer is none

#### Scenario: The other name

- **WHEN** the listing is asked, as a result's, of an envelope signed in `timber-claim`
- **THEN** the answer is none

### Requirement: The profile gives the fingerprint of a listed key

Asked for the fingerprint of an `ssh` listing, the profile SHALL answer the
SHA-256 fingerprint of its key, as `ssh-keygen -l` prints it, and none for a
listing that is no SSH key. A comment after the key SHALL change nothing.

#### Scenario: One key listed two ways

- **WHEN** the fingerprint is asked of a key's listing with a comment and of the same one without
- **THEN** both answers are the same, and are what `ssh-keygen -l` prints of the key

## MODIFIED Requirements

### Requirement: verify tells a claim by the public key the policy lists

verify SHALL answer the first signer given, in order, whose verifier is
an SSH public key that made a valid signature, in the signing name of
what it is asked as, over exactly the envelope's payload and payload type
(80, C.8). It SHALL read no key file and reach nothing. The name the
envelope gives its signer SHALL decide nothing (core.7).

#### Scenario: Verified with no key file on the machine

- **WHEN** an envelope the host signed is verified on a machine with no key file, against signers listing the host's public key
- **THEN** verify names the host's signer, not expired

#### Scenario: The envelope names another signer

- **WHEN** an envelope signed by the host's key is changed to name `gate` as its signer and verified against signers listing `gate` with another key and `host` with the host's key
- **THEN** verify names `host`

#### Scenario: The payload type changed

- **WHEN** an envelope's payload type is changed after signing and it is verified against the host's signer
- **THEN** verify is refused, saying none of the signers checked made it
