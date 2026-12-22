# Spec Delta

## ADDED Requirements

### Requirement: A trusted root's signer may name installations

A `[signers.<id>]` table of an export's trusted root MAY name
`installations`, read as the policy file's is and never as the signer's
verifier. It SHALL narrow no step of the export, and a list that is empty,
that is on a signer that may not report, or that names any installation
SHALL be read, since a trusted root declares none. An `installations` that
is no list of text SHALL be unreadable naming the table and the key.

#### Scenario: A signers table copied from the policy

- **WHEN** the trusted root gives a signer with `kinds = ["report"]` and `installations = ["control-plane.staging"]`, and the export holds a report of `production` which that signer made
- **THEN** the trusted root is read, and the report's step is judged as with no list

#### Scenario: A list of another form

- **WHEN** the trusted root gives a signer with `installations = "staging"`
- **THEN** `verify` answers unreadable, naming the file, the signer's table and `installations`, and checks nothing
