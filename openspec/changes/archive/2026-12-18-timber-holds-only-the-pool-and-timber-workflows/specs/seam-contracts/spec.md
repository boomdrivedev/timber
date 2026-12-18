## ADDED Requirements

### Requirement: The policy answers the commit of timber's action it names

The policy SHALL answer, for a landed revision, the commit of
`boomdrivedev/timber-action` that its policy names for
`.github/workflows/timber.yml` while timber's release is stuck, and none,
never absent, where it names none or the revision holds no policy
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).

#### Scenario: A commit named

- **WHEN** the policy at the head names timber's action's commit `ac1f56638787cfcb935fb41984584ae95ca201f5`
- **THEN** the answer is that commit

#### Scenario: No commit named

- **WHEN** the policy at the head names no commit of timber's action
- **THEN** the answer is none
