# Spec Delta

## ADDED Requirements

### Requirement: A keeping time is written as a number of seconds

The keeping time's machine-readable form SHALL be `seconds`, a whole
number, beside `given`, and SHALL read back as it was written
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: Thirty days given

- **WHEN** a keeping time of thirty days, given, is written in its machine-readable form and read back
- **THEN** its form is `{ "seconds": 2592000, "given": true }`, and it is the same keeping time

## MODIFIED Requirements

### Requirement: A required claim carries its suite and its soak time

A required claim SHALL carry, beside its kind, its check, its
installation and its signers, the suite a test is of and the soak time
of a soak, each none where it names none and left out of its
machine-readable form then, so a claim made before reads and writes as
it did. A soak time SHALL be a length of time of `"1s"` or more, answering
its seconds, and no other text SHALL make one.

#### Scenario: A soak read back

- **WHEN** the policy for `stable` requiring a soak of `staging` for `48h` by `deployer` is written in its machine-readable form and read back
- **THEN** it is the same policy, its claim a report of `staging` with the soak time `48h`, which is 172800 seconds

#### Scenario: A claim made before

- **WHEN** a required verdict naming no suite and no soak time is written in its machine-readable form
- **THEN** its form names neither, as it did before

#### Scenario: A soak time outside its form

- **WHEN** a soak time is made of `"1h30m"`, `"0m"`, `"1.5h"` or `"h"`
- **THEN** none is made, and the answer names the text

### Requirement: The policy answers how long cache entries are kept

The policy seam SHALL answer, for a landed revision, for how long the
repository keeps its cache entries from their push, and whether that is
the givens' time, which is thirty days (145, C.10, rule core.43).

#### Scenario: No time written

- **WHEN** the policy at a revision writes no keeping time
- **THEN** it answers thirty days, given
