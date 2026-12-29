# Spec Delta

## ADDED Requirements

### Requirement: The policy answers what starts a publish

The policy SHALL answer, for a landed revision, what starts the repository's
publish as the policy writes it, a CI service, a kind or a scheduler with its
name, and the project and the region of a build in AWS where it names them; or
none of each, never absent. It SHALL carry them and act on neither
(`a-publish-names-what-runs-it-as-an-apply-does`).

#### Scenario: A build in AWS

- **WHEN** the policy at a revision names the CI service `codebuild` for its publish, with the project `acme-pool-release` in `us-west-2`
- **THEN** the policy answers that binding, that project and that region

#### Scenario: Nothing named

- **WHEN** the revision's policy names nothing that starts a publish, or the revision holds no policy
- **THEN** the policy answers none, and is not absent

#### Scenario: Written and read back

- **WHEN** the answer is written in its machine-readable form and read back
- **THEN** it is the same answer, the binding written as one key, as the policy file writes `runs`

### Requirement: A signer's listing may carry its key's public half

A signer as a policy names it SHALL carry the public half of its key where the
policy gives one beside the key's name, and none where it gives none. A listing
with none SHALL write none.

#### Scenario: A half given

- **WHEN** the policy names a key service's key with its public half, and the signers are asked
- **THEN** the signer's listing carries the key's name and that half, and reads back the same

### Requirement: A signed result carries the repository that it names

A signed result as the landing reads it SHALL carry the address of the
repository that the result's own statement names, or none where it names none.

#### Scenario: A pool's result

- **WHEN** the statement's executor names `https://github.com/acme/shop`
- **THEN** the result carries that address

## MODIFIED Requirements

### Requirement: The policy answers what it declares for timber's workflow

The policy SHALL answer, for the checkout and at no revision, what it
declares for `.github/workflows/timber.yml`: what starts a publish, its channel
patterns, installations and tools told of each deploy, the commit of
`boomdrivedev/timber-action` it names while timber's release is stuck, and its
`[secrets]`, or none of each. The answer SHALL carry no signer, claim or gate
(`the-policy-is-read-from-a-landed-revision`,
`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`).

#### Scenario: A commit named

- **WHEN** the checkout's policy names timber's action's commit `ac1f56638787cfcb935fb41984584ae95ca201f5`
- **THEN** the answer carries that commit

#### Scenario: What starts a publish

- **WHEN** the checkout's policy names `[publish] runs = { schedule = "launchd" }`
- **THEN** the answer carries the scheduler `launchd` as what starts a publish

#### Scenario: No commit named

- **WHEN** the checkout's policy names no commit of timber's action
- **THEN** the answer carries none

#### Scenario: A checkout with no policy

- **WHEN** the checkout holds no policy, and the workflow's policy is asked
- **THEN** the answer carries no pattern, no installation, no tool, no commit and no store, and is not absent
