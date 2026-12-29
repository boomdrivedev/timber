# Host key signer

## ADDED Requirements

### Requirement: A host key's signature gives its key's fingerprint

The signature SHALL give the key's SHA256 fingerprint as its key id. The
key id SHALL be a hint: verify SHALL decide nothing by it.

#### Scenario: The key that signed

- **WHEN** the profile bound as `host` signs a claim
- **THEN** the signature's key id is the SHA256 fingerprint of the key's public half
