# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The policy answers the commit of timber's action it names`
- TO: `### Requirement: The policy answers what it declares for timber's workflow`

## MODIFIED Requirements

### Requirement: The policy answers what it declares for timber's workflow

The policy SHALL answer, for the checkout and not for a revision, what
it declares for `.github/workflows/timber.yml`: its channel patterns, its
installations, and the commit of `boomdrivedev/timber-action` that it
names while timber's release is stuck, none where it names none. The
answer SHALL carry no signer, claim or gate
(`the-policy-is-read-from-a-landed-revision`,
`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`).

#### Scenario: A commit named

- **WHEN** the checkout's policy names timber's action's commit `ac1f56638787cfcb935fb41984584ae95ca201f5`
- **THEN** the answer carries that commit

#### Scenario: No commit named

- **WHEN** the checkout's policy names no commit of timber's action
- **THEN** the answer carries none

#### Scenario: A checkout with no policy

- **WHEN** the checkout holds no policy, and the workflow's policy is asked
- **THEN** the answer carries no pattern, no installation and no commit, and is not absent
