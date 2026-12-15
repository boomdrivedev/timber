## ADDED Requirements

### Requirement: A listing that carries its key's public half is told by it

Where a listing of a KMS key ARN carries the key's public half, as the
listing of a machine's key that the trust domain's ledger holds does,
verify SHALL check the envelope's signatures with that half on this
machine, and SHALL reach no key service for that listing, whether the
profile is bound to sign, to verify only or to reach no service
(`a-read-of-what-timber-holds-reaches-no-signer-and-no-target`).

#### Scenario: Told with no service

- **WHEN** the profile bound to reach no service verifies an envelope that a P-256 key signed, against a listing of that key's ARN that carries its public half as an `ecdsa-sha2-nistp256` OpenSSH line
- **THEN** verify names that listing's signer, not expired, and no request reaches KMS

#### Scenario: A carried half of another key

- **WHEN** the profile verifies an envelope that a P-256 key signed, against a listing of that key's ARN that carries another key's public half
- **THEN** verify is refused, saying none of the signers checked made it, and no request reaches KMS

#### Scenario: A carried half that is no P-256 key

- **WHEN** the profile verifies against a listing of a key ARN that carries an `ssh-ed25519` line as its public half
- **THEN** the answer is unreadable naming the listing's signer and its key, and no request reaches KMS
