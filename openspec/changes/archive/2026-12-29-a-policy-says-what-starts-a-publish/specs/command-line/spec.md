# Spec Delta

## MODIFIED Requirements

### Requirement: Publish and verify take what the statement gives them

`timber publish [revision]` SHALL take the revision, by default the newest
merged commit of the branch, `--branch` (by default `main`) and
`--component` (by default every component the landing touched); `timber verify <version>` SHALL take the version,
`--component` (needed only where more than one is declared), `--branch`
and `--policy <audience>` (by default acceptance). No command SHALL take
a version to publish (21, core.13).

#### Scenario: No version given to a publish

- **WHEN** `timber publish` is given a `--version` argument
- **THEN** it exits 2 naming the argument it cannot read, and the core is not asked

#### Scenario: A revision given

- **WHEN** `timber publish 4f2c9e1` runs, and the policy names no build for a publish
- **THEN** that revision is published, no channel is moved, and the answer has the form that it had
