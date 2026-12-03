## MODIFIED Requirements

### Requirement: The store's conformance scenarios pass against real registries

The suite's store group SHALL pass against zot and against the
reference distribution in the tools layer, run by hand, and against a
real ECR repository in a check of its own outside the gate, tagged
`check-ecr` and run by hand with a live session as the bolt's
acceptance, since it needs a credential a person signs in for (93,
core.38). The ECR check SHALL refuse to run, naming the setting it
lacks, on a host that names no ECR repository, rather than pass without
running.

#### Scenario: zot

- **WHEN** the tools layer runs the store group against a zot started for the test
- **THEN** every scenario of the group passes

#### Scenario: The reference distribution

- **WHEN** the tools layer runs the store group against a reference distribution started for the test
- **THEN** every scenario of the group passes, attestations held through the referrers tag

#### Scenario: ECR, by hand, as the bolt's acceptance

- **WHEN** `moon run ':#check-ecr'` runs on a host whose `devenv.local.nix` names an ECR repository, with a live session for it
- **THEN** every scenario of the group passes against that repository, each run's names apart from every earlier run's

#### Scenario: No ECR repository named

- **WHEN** the ECR check starts on a host that names no ECR repository
- **THEN** it refuses to run naming the setting the host must give
