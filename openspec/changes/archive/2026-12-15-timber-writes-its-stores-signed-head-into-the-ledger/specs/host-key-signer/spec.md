# Spec Delta

## ADDED Requirements

### Requirement: The host key signs a note as the host's own identity alone

The profile SHALL sign a note only as the signer it is bound with, by
an Ed25519 signature over the note's text under the key name of its
first line, its key hash the first four bytes of the SHA-256 of that
name, a newline, the byte 1 and the key's 32 bytes, as C2SP's signed
note gives it; asked as another identity, it SHALL answer absent
naming it.

#### Scenario: A note signed as the host

- **WHEN** the profile bound as `deneb` signs a checkpoint's text as `deneb`
- **THEN** the signed note verifies under the key's public half by a C2SP verifier of the note's first line

#### Scenario: A note asked as another

- **WHEN** the profile bound as `deneb` is asked to sign a note as `gate`
- **THEN** it answers absent naming `gate`, and no key file is read

### Requirement: The host key answers its note key from the key file

note key SHALL answer the public half of the bound key file, read at the
moment of use as sign reads it, refused as sign refuses a key others may
read, a key with a passphrase or a key of another algorithm, and SHALL
keep nothing of the key afterwards (64, core.21).

#### Scenario: A key others may read

- **WHEN** note key is asked of a key file of mode 0644
- **THEN** it is refused naming the file, its mode and `chmod 600`

### Requirement: A note's sign makes no host key

A note key or a note's sign by the given host key SHALL make no key:
where no key file is at the given path, it SHALL answer absent naming
the path, and make no directory and no file.

#### Scenario: A host whose given key was never made

- **WHEN** the given host key is asked to sign a note, and no key file is at its path
- **THEN** it answers absent naming the path, and `timber/host` is not made
