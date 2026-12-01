## ADDED Requirements

### Requirement: The profile reads a listing that is a KMS key ARN

reads SHALL answer that the profile reads a listing whose verifier
begins `arn:` and names `:kms:`, whether or not the rest of it parses
as a key ARN, and that it does not read any other listing, as
`the-key-service-signer-takes-a-p-256-key-by-its-arn` gives any other
text to another profile. It SHALL reach no key service to answer
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A key ARN listed

- **WHEN** reads is asked of the listing `arn:aws:kms:us-east-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab`
- **THEN** it answers that the profile reads it, and no request reaches KMS

#### Scenario: A broken key ARN

- **WHEN** reads is asked of the listing `arn:aws:kms:us-east-1:key`
- **THEN** it answers that the profile reads it, and verify against that signer answers unreadable naming it

#### Scenario: Listings that are no KMS key ARN

- **WHEN** reads is asked of the listings `hello` and `ssh-ed25519 AAAA… host@laptop`
- **THEN** it answers that the profile reads neither
