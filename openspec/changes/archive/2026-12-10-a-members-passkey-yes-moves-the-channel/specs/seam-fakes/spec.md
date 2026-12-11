# Spec Delta

## ADDED Requirements

### Requirement: The fake signer tells a scripted identity as a member

The fake signer SHALL let a test script an identity as a member under a
root, by its member id, and SHALL tell each signature that identity
made as made by that member, and every other identity's with no member,
so the core's checks of a person's move are played over the fakes
(`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: A member scripted

- **WHEN** a test scripts `chuck` as the member `mbr_7Q2` under `acme`, and the fake signer verifies an envelope `chuck` signed
- **THEN** it names `chuck`, not expired, made by the member `mbr_7Q2`

#### Scenario: A key's identity

- **WHEN** a test scripts `desk` with no member, and the fake signer verifies an envelope `desk` signed
- **THEN** it names `desk` and no member
