# Registry store

## ADDED Requirements

### Requirement: The lasting envelope type holds DSSE's form alone

An envelope in DSSE's own form and one in the form of before SHALL each
be attached, held and answered byte for byte. One in the form of before
SHALL be held under the media type of before alone, and never under
`application/vnd.timber.envelope.v1+json`, whichever names the store
writes. A layout on disk SHALL hold to the same.

#### Scenario: Both forms beside one version

- **WHEN** an envelope of each form is attached to one version
- **THEN** claims-of answers both, byte for byte, each at the digest of its bytes

#### Scenario: An old envelope copied into a store that writes the lasting names

- **WHEN** an envelope in the form of before is attached under the lasting names
- **THEN** it is held under the media type of before, with its bytes and its digest
