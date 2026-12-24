# Spec Delta

## MODIFIED Requirements

### Requirement: Verify's answers over the fakes

The verify group SHALL hold verify to 9, 10, 58, 59, 65, 81, 116 and
117: the policy read at the version's landed revision, an expired
signer told and still counting, a signer beyond its reach not
counting, a changed attestation from no named signer, and a store that
cannot be read answered as unreadable.

#### Scenario: The policy read at the landed revision

- **WHEN** a version is verified after the policy file was edited in the checkout and in a later commit
- **THEN** the policy for the audience is asked once, at the version's revision, after the landing said it is landed, and each asking for the keys that the policy was read without is at that revision

#### Scenario: An expired signer

- **WHEN** a version's provenance signer has expired since it signed
- **THEN** verify says the claim was made by that signer and that it has expired, and the claim counts

#### Scenario: A signer beyond its reach

- **WHEN** a signer the policy names for provenance alone signed a verdict
- **THEN** the verdict is listed, made by that signer, and not counted

#### Scenario: A changed attestation

- **WHEN** an attestation attached to an artifact was changed after signing
- **THEN** verify lists it as made by no named signer, not counted, and it stays attached

#### Scenario: Claims that cannot be read

- **WHEN** the store cannot be read for an artifact's claims
- **THEN** verify answers unreadable with the store's words unchanged, never an empty list
