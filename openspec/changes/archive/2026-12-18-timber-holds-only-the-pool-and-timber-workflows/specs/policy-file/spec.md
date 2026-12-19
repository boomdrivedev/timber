## ADDED Requirements

### Requirement: `[workflow] action` names timber's action's commit while timber's release is stuck

The profile SHALL answer `[workflow] action`: the commit of
`boomdrivedev/timber-action`, by its full 40-hex hash, that `timber.yml`
names in place of `v1`; none where the file names no `[workflow]`
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).
A `[workflow]` outside that form SHALL answer unreadable, naming the
file, the revision and `[workflow]`.

#### Scenario: A fix build's commit

- **WHEN** the file holds `[workflow]` with `action = "ac1f56638787cfcb935fb41984584ae95ca201f5"`
- **THEN** the profile answers the commit `ac1f56638787cfcb935fb41984584ae95ca201f5`

#### Scenario: No workflow table

- **WHEN** the file names no `[workflow]`
- **THEN** the profile answers none

#### Scenario: A short hash

- **WHEN** the file holds `[workflow]` with `action = "ac1f566"`
- **THEN** the answer is unreadable, naming the file, the revision, `[workflow]` and `ac1f566`

#### Scenario: A key besides action

- **WHEN** the file holds `[workflow]` with `action` and `release = "v1"`
- **THEN** the answer is unreadable, naming `[workflow]` and `release`
