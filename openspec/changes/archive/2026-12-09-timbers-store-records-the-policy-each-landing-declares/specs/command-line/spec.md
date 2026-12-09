## MODIFIED Requirements

### Requirement: Publish's answer names no gate

`timber publish` SHALL print each component's answer, and with `--json`
the core's publish answer value for value, with no `gate` member and no
`gate:` line, since a publish tells nothing of what it offered and moves
no channel. Its exit SHALL be the worst of the components' answers and
the policy's answer (57, 58,
`publish-offers-only-what-the-verdicts-name-and-moves-nothing`).

#### Scenario: A publish where beta follows each publish

- **WHEN** `timber publish --json` offers 0.2.0 in a repository where `beta` follows each publish
- **THEN** the component's entry holds the publish's answer and no `gate` member, `beta`'s chain in the drive's store holds no new promotion, and the exit is 0

#### Scenario: One of two components refused

- **WHEN** `timber publish` offers `lib` and answers `web` refused
- **THEN** `lib`'s lines and `web`'s refusal are printed with no `gate:` line, and the exit code is that of a refusal

#### Scenario: A policy that cannot be read

- **WHEN** `timber publish` offers `lib` while the policy's environments are unreadable
- **THEN** `lib`'s lines are printed with the policy's unreadable answer, and the exit code is that of an unreadable answer

## ADDED Requirements

### Requirement: Publish prints the policy it handed the keeper

`timber publish` SHALL print, after the root's line and before the
components, one line naming the landed revision and how many
environments and channels its policy declares, or the policy's answer
where it handed the keeper none; and with `--json`, the core's answer as
its member `policy` (57).

#### Scenario: The policy's line

- **WHEN** `timber publish` offers `0.2.0` of a revision whose policy declares two environments and three channels
- **THEN** a line before `0.2.0`'s names the revision, two environments and three channels, and `--json` holds the policy as `policy`, value for value
