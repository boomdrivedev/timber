# Spec Delta

## ADDED Requirements

### Requirement: A policy's public half tells the signature with no read of it

Where a policy's listing of a KMS key ARN carries the key's public half, verify
SHALL check the signature with that half and never ask KMS for it. It SHALL ask
KMS for the key's state alone, and answer a disabled key, and one deleted or
pending deletion, as made and expired
(`verify-reads-a-key-service-signers-public-half-from-the-policy`).

#### Scenario: An enabled key

- **WHEN** the policy carries the half, and KMS answers the key as enabled
- **THEN** verify names the signer, not expired, and no request asks KMS for the half

#### Scenario: A key pending deletion

- **WHEN** the policy carries the half, and KMS answers the key as pending deletion
- **THEN** verify names the signer, expired

#### Scenario: Another key's half

- **WHEN** the policy carries another key's half
- **THEN** verify is refused, saying none of the signers checked made it

### Requirement: A host with no right over the key is told by the policy's half

Where the host has no AWS credentials, where KMS refuses it the key's state, and
where the profile is bound to reach no service, a policy's half SHALL stand for
the key, and the signature SHALL be answered as not expired. A service that does
not answer SHALL be unreadable, as with no half.

#### Scenario: A computer that may only start builds

- **WHEN** KMS answers `AccessDeniedException` to the read of the key's state, and the policy carries the half
- **THEN** verify names the signer, not expired

#### Scenario: Status

- **WHEN** `timber status` reads a report that the key signed, and the policy carries the half
- **THEN** the report is told, and no request reaches KMS

#### Scenario: No answer

- **WHEN** KMS can't be reached, and the host has credentials
- **THEN** verify is unreadable naming the key

## MODIFIED Requirements

### Requirement: verify checks the signature with the key's public half

verify SHALL, for each signer given in order whose verifier is a KMS key
ARN, take that key's public half from the listing, or from KMS where the
listing carries none, and check the envelope's
signatures with it on this machine, and SHALL answer the first signer
whose key made a valid signature over exactly the envelope's payload
and payload type (80, C.7). The name the envelope gives its signer
SHALL decide nothing (core.7).

#### Scenario: Verified on another host

- **WHEN** an envelope one host signed is verified on a host bound to no KMS key, against signers naming the key's ARN
- **THEN** verify names that signer, not expired

#### Scenario: The envelope names another signer

- **WHEN** an envelope signed with the key is changed to name `gate` as its signer and key id, and verified against signers naming `gate` with a second key and `fleet` with the first
- **THEN** verify names `fleet`

#### Scenario: The payload changed

- **WHEN** an envelope's payload is changed after signing and it is verified against the key's signer
- **THEN** verify is refused, saying none of the signers checked made it

### Requirement: A listing that carries its key's public half is told by it

Where the listing is of a machine's key that the trust domain's ledger holds,
and so carries the key's public half, verify SHALL check the envelope's signatures with that half on this
machine, and SHALL reach no key service for that listing, whether the
profile is bound to sign, to verify only or to reach no service
(`a-read-of-what-timber-holds-reaches-no-signer-and-no-target`).

#### Scenario: Told with no service

- **WHEN** the profile bound to reach no service verifies an envelope that a P-256 key signed, against a machine's listing of that key's ARN that carries its public half as an `ecdsa-sha2-nistp256` OpenSSH line
- **THEN** verify names that listing's signer, not expired, and no request reaches KMS

#### Scenario: A carried half of another key

- **WHEN** the profile verifies an envelope that a P-256 key signed, against a listing of that key's ARN that carries another key's public half
- **THEN** verify is refused, saying none of the signers checked made it, and no request reaches KMS

#### Scenario: A carried half that is no P-256 key

- **WHEN** the profile verifies against a listing of a key ARN that carries an `ssh-ed25519` line as its public half
- **THEN** the answer is unreadable naming the listing's signer and its key, and no request reaches KMS
