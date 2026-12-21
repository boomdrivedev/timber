# Spec Delta

## ADDED Requirements

### Requirement: A job's publish to the hosted registry is proven on staging, by hand

A test tagged `check-sign-in-hosted-registry` SHALL push a policy and
the workflow `timber init actions` writes, its job trading at staging's
cloud and its step's `registry` input under the hosted registry's host,
to the default branch of a repository registered with a staging drive
whose account keeps the cloud's own registry. It SHALL pass only where
the publish's answer names that registry's store and an index. No gate
task SHALL run it (`no-gate-check-needs-a-persons-sign-in`).

#### Scenario: A push to the hosted registry on staging

- **WHEN** `moon run cli:sign-in-hosted-registry` runs naming a repository registered with a staging drive whose sign-in names `registry.codecorral.dev/acme` and the path `shop`, hosted
- **THEN** the push's run concludes success, the publish's answer names the store `registry registry.codecorral.dev/acme/shop` and a version's index, and a commit that removes the files the test added is pushed

#### Scenario: A publish that lands elsewhere

- **WHEN** the test runs, and the publish's answer names a store other than the one the test is told, or the run fails
- **THEN** it fails naming the store it was told and the store or the failure the run answered, and prints the push's run

### Requirement: The hosted check refuses to run without its settings

The hosted check SHALL read its settings from the host's
`devenv.local.nix`: `TIMBER_TOOLS_HOSTED_REPOSITORY`, the repository;
`TIMBER_TOOLS_HOSTED_REGISTRY`, the drive's registry as the sign-in
names it, `<name>/<path>`; and `TIMBER_TOOLS_HOSTED_TOKEN`, the file of
a token that may push to the repository and run its actions. It SHALL
refuse to run without one, naming each that is missing, and where the
repository sets no `TIMBER_DRIVE`, naming it.

#### Scenario: Run without the hosted settings

- **WHEN** `moon run cli:sign-in-hosted-registry` runs with none of the three settings
- **THEN** it fails naming `TIMBER_TOOLS_HOSTED_REPOSITORY`, `TIMBER_TOOLS_HOSTED_REGISTRY` and `TIMBER_TOOLS_HOSTED_TOKEN`, and nothing reaches GitHub

#### Scenario: A hosted repository with no drive

- **WHEN** the three settings are named, and the repository sets no variable `TIMBER_DRIVE`
- **THEN** it fails naming the repository and `TIMBER_DRIVE`, and pushes nothing
