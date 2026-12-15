## ADDED Requirements

### Requirement: The policy's installations carry each one's rules for agents' acts

The policy's installations answer SHALL carry, for each installation,
its rules for an agent's act as the policy answers them: its policy,
`auto` or `manual`; its approvers, teams, or none named; and its access
as written, or none (`an-agents-act-passes-its-installations-rules`).
The policy SHALL carry them and act on none of them: no apply, publish,
check or move reads an installation's rules for agents' acts.

#### Scenario: An installation whose agents' acts wait

- **WHEN** the policy at a revision declares `production` of `control-plane`, following `stable`, its agents' acts `manual`, waiting on `@ops`, with the access `1h`
- **THEN** installations answers `production` of `control-plane`, its agents' acts `manual`, waiting on `@ops`, with the access `1h`

#### Scenario: An installation whose agents' acts go at once

- **WHEN** the policy at a revision declares `staging` of `control-plane`, following `beta`, its agents' acts `auto`
- **THEN** installations answers `staging` of `control-plane`, its agents' acts `auto`, naming no approver and no access

### Requirement: An installation's rules for agents' acts, written and read back

The installations answer's machine-readable form SHALL write an
installation's rules for agents' acts under `agents`, as `policy`,
`approvers`, a list of teams, and `access`, as written, writing no
`access` where it has none. It SHALL read an installation written with
no `agents` as `manual`, naming no approver and no access, and an
`agents` written with no `access` as having none (57).

#### Scenario: Written and read back

- **WHEN** an installations answer holding `production`, its agents' acts `manual`, waiting on `@ops`, with the access `1h`, is written in its machine-readable form and read back
- **THEN** `production` is written with `agents` `{ "policy": "manual", "approvers": ["@ops"], "access": "1h" }`, and reads back the same

#### Scenario: Acts that go at once, written with no access

- **WHEN** an installations answer holding `staging`, its agents' acts `auto`, is written in its machine-readable form
- **THEN** `staging` is written with `agents` `{ "policy": "auto", "approvers": [] }`, and no `access`

#### Scenario: An answer written before the rules

- **WHEN** an installations answer whose installations carry no `agents` is read
- **THEN** each installation reads as its agents' acts `manual`, naming no approver and no access, and writes back with `agents` `{ "policy": "manual", "approvers": [] }`
