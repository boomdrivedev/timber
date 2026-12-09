# Spec Delta

## ADDED Requirements

### Requirement: Clause 143 is cited by the member's scenarios

143 SHALL be cited by the signer group's scenario of a root that
rotated, which the passkey profile's rig plays, and SHALL leave the
register in the commit that adds it (rule core.33).

#### Scenario: The coverage check after this change

- **WHEN** `moon run conformance:coverage` runs
- **THEN** 143 is cited and is not in the register, and the check passes

## MODIFIED Requirements

### Requirement: The clauses the statement added through 143 wait named

Each of 141, 142 and 143 that no scenario cites SHALL be named in the
register in the commit that adopts the statement holding it, with its
unit and its reason: 141 with the unit
`every-claim-takes-the-catalogued-kind-that-carries-it` (rule core.33,
section 12). 142 SHALL be cited from the commit that adds the workflow
identity signer, and 143 from the commit that adds the passkey signer.

#### Scenario: The register after the statement is adopted

- **WHEN** the coverage check runs on a tree that adopts boomdrivedev/blueprints 90cf023 and holds the signer group's scenarios of an attestation verified with no service reached and of a root that rotated
- **THEN** 141 is pending with its unit, 142 and 143 are cited and are not in the register, and the check passes
