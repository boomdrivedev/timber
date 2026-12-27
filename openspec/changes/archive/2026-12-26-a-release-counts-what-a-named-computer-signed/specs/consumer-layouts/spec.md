# Spec Delta

## ADDED Requirements

### Requirement: A layout holds a version by a result only as a check of a move counts it

Where a layout asks a verdict, it SHALL be met only by a result that a named
signer signed, whose signed statement says that the check passed on the build
it is carried for, in a provenance about the artifact by a signer that the
layout reads provenances through. Where it reads them through no signer, who
made the provenance SHALL decide nothing
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A result that failed

- **WHEN** a version's provenance carries a result of `cli:test` that failed, and the layout asks a verdict of `cli:test`
- **THEN** the layout does not hold the version

#### Scenario: A provenance by no listed signer

- **WHEN** the result passed, and no signer that the layout reads provenances through made the provenance that carries it
- **THEN** the layout does not hold the version
