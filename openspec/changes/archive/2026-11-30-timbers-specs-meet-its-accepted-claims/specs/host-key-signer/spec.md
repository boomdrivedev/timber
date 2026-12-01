## ADDED Requirements

### Requirement: The profile reads a listing that names an SSH key type

reads SHALL answer that the profile reads a listing whose verifier has a
word naming an SSH key type, one that begins `ssh-`, `ecdsa-` or `sk-`,
whether or not the rest of it parses, and that it does not read any
other listing. It SHALL read no file and reach nothing to answer
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A host key listed

- **WHEN** reads is asked of a listing `ssh-ed25519 AAAA… host@laptop`, and of one with the option `valid-before="20300101000000Z"` before its key type
- **THEN** it answers that the profile reads each

#### Scenario: A listed key with a broken body

- **WHEN** reads is asked of a listing that is `ssh-ed25519` followed by text that is not a key
- **THEN** it answers that the profile reads it, and verify against that signer answers unreadable naming it

#### Scenario: Listings of no SSH key type

- **WHEN** reads is asked of the listings `hello` and `arn:aws:kms:us-east-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab`
- **THEN** it answers that the profile reads neither
