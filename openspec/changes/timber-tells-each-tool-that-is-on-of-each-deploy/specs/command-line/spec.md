# Spec Delta

## ADDED Requirements

### Requirement: Apply names on standard error what a tool never took

`timber apply` SHALL print one line on standard error for each state that a
tool never took, naming the integration, the installation, the version, the
state and the tool's last words, and one line for each tool that it did not
tell, naming why. Standard output, `--json`'s one document among it, and the
exit SHALL be as they are with no integration (`deploy-telling`).

#### Scenario: A tool that is down

- **WHEN** `timber apply production --component site --json` deploys `1.2.0`, and `tracker` answers each try with `503`
- **THEN** standard error names `tracker`, `site/production`, `1.2.0`, `succeeded` and `503`, standard output is one JSON document that names no `tracker`, and the exit is 0

#### Scenario: A deploy that fails, with a tool that is down

- **WHEN** the target fails, and `tracker` takes nothing
- **THEN** standard error names what `tracker` never took, and the exit is the target's answer's

#### Scenario: An installation that GitHub does not show

- **WHEN** `[integrations.github]` names `deployments = true`, and `timber apply` deploys to an installation with no address
- **THEN** standard error says once that GitHub shows no deploy of it since it names no `address`

## MODIFIED Requirements

### Requirement: Apply's answer carries the report and moves no channel

`timber apply`'s answer SHALL carry, beside what the core's apply
answers, the report claim's digest or the answer given in its place, in
the core's one form in the JSON answer (57). It SHALL carry no `after`
member and no `after:` line: apply moves no channel, and a channel an
`after` makes moves only at `timber follow`
(`an-after-channel-moves-only-to-what-every-environment-last-reported`). <!-- boom: allow environment -->

#### Scenario: srv applied with a channel after it

- **WHEN** `timber apply srv --json` converges `srv`, and one channel comes after `srv`
- **THEN** the JSON names the report claim's digest and holds no `after` member, that channel's chain holds no new promotion, and the exit is 0

#### Scenario: The text of an apply

- **WHEN** `timber apply srv` converges `srv`
- **THEN** it prints the report claim's digest, and no `after:` line
