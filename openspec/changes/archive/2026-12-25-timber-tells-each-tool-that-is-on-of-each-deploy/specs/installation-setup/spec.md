# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: An installation's keys are those its target names`
- TO: `### Requirement: An installation's keys are those its target and its tools name`

## MODIFIED Requirements

### Requirement: An installation's keys are those its target and its tools name

An installation's keys SHALL be the credentials that its target names and
the `credential` of each integration that is told of its deploys, less each
that is the job's own token: a `github_release` target's, and that of
timber's `github`, where `github-actions` runs the installation. For an
installation with no key the setup SHALL read no place, ask for nothing,
keep no address and need no `[secrets]`.

#### Scenario: A GitHub release

- **WHEN** the installation `github`, run by `ci = "github-actions"`, names a GitHub release target with a credential, and the policy holds no `[secrets]`
- **THEN** its GitHub environment is made with its mark, no secret and no address, and nothing is refused <!-- boom: allow environment -->

#### Scenario: Two keys

- **WHEN** the installation `production` of `control-plane` names a target with the credentials `WORKOS_API_KEY` and `CLOUDFLARE_API`
- **THEN** its keys are `CLOUDFLARE_API` and `WORKOS_API_KEY`

#### Scenario: A tool's key

- **WHEN** `site/production` names a target with the credential `CF_PRODUCTION`, and `[integrations.tracker]` names `deployments = true` and `credential = "TRACKER"`
- **THEN** its keys are `CF_PRODUCTION` and `TRACKER`

#### Scenario: GitHub's key on a host

- **WHEN** `[integrations.github]` names `deployments = true` and `credential = "DEPLOYS"`, `site/production` is run by a kind, and `site/staging` by `github-actions`
- **THEN** `DEPLOYS` is a key of `site/production`, and none of `site/staging`
