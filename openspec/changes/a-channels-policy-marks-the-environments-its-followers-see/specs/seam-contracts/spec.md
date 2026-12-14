## ADDED Requirements

### Requirement: The policy's channels carry the installations each one's followers see

The policy's channels answer SHALL carry, for each channel, the
installations of its component that its followers see, in the order the
policy names them, each once, and none where it names none
(`a-follow-carries-where-the-publisher-runs-each-version`). The policy
SHALL carry them and act on none of them: no move, apply, check,
publish or record of the drive's store reads them.

#### Scenario: Stable's followers see production

- **WHEN** the policy at a revision declares `production`, following `stable`, and `stable` names `production` as an installation its followers see
- **THEN** channels answers `stable` with `production` as the installation its followers see, and `beta` with none

#### Scenario: A move reads none of it

- **WHEN** `stable`'s followers see `production`, and a person's move promotes `beta`'s head to `stable` at a fixed moment
- **THEN** the promotion signed is byte for byte the one signed where `stable` names no installation its followers see

### Requirement: The installations a channel's followers see, written and read back

A channel of the channels answer SHALL be written with `followers_see`,
a list of installation names in the policy's order, where its followers
see any, and with no `followers_see` key where they see none. A channel
written with no `followers_see` key SHALL read as one whose followers
see none, so an answer written before reads as written.

#### Scenario: A channel whose followers see two installations

- **WHEN** `stable`, whose followers see `production` and `staging`, is written and read back
- **THEN** it is written with `"followers_see": ["production", "staging"]` and reads back the same

#### Scenario: A channel written before

- **WHEN** a channel written with no `followers_see` key is read
- **THEN** it reads as a channel whose followers see no installation
