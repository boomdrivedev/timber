# Spec Delta

## MODIFIED Requirements

### Requirement: Apply hands the target the verified version

Only once every claim is judged satisfied SHALL the core make the
verified version, the head's index, the version its promotion names, the
version's tag, its name in the shared history, the component's prefix
followed by the version, and the store that the index's record names
(`version-stores`), and hand it to the target's apply (22, 90, 123).

#### Scenario: The channel's head applied

- **WHEN** the chain of `beta` of `web` has its head at `1.2.0`, every claim its policy requires is held, and the installation runs another version
- **THEN** the target is asked to apply `1.2.0` at its index, after the claims are judged, and the answer names the installation, `beta` of `web`, `1.2.0`, its index and the target's report

#### Scenario: The version's tag handed over

- **WHEN** the component `web` declares the prefix `web-v`, and the target is asked to apply the head `1.2.0`
- **THEN** the verified version it is handed names the tag `web-v1.2.0`

#### Scenario: The version's store handed over

- **WHEN** the head `1.2.0`'s index is recorded in the store `registry localhost:5000/r1`, and the target is asked to apply it
- **THEN** the verified version it is handed names the store `registry localhost:5000/r1`

