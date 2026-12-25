# Spec Delta

## ADDED Requirements

### Requirement: The policy answers the tools told of each deploy

The policy SHALL answer, for a revision, each integration that is on and is
told of deploys: its name, its adapter, the name of its credential where it
has one, the repository's own definition of the tell where there is one, and
the installations it is told of, each by component and name. The answer
SHALL be ordered by the integration's name
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: Two tools

- **WHEN** the policy at a revision turns on `tracker` for `site/production` and `github` for each installation
- **THEN** the answer is `github` with each installation that is no release, and then `tracker` with `site/production`

#### Scenario: No tool

- **WHEN** the policy at a revision names no `deployments`
- **THEN** the answer is an empty list

### Requirement: The binding tells a tool of a deploy

The binding SHALL hold one maker of tellings, which the core hands a tool, a
deploy and the reading of the tool's key, and which tells that tool one state
at a time. The maker SHALL ask for the key only for a tool that it tells.
The deploy SHALL name the installation, its channel, its address where it
has one, and the verified version. The core SHALL tell a tool in no other
way, and SHALL hand the same maker what a tool never took
(`each-seam-is-reached-through-one-interface`).

#### Scenario: A tool handed a deploy

- **WHEN** an apply deploys to an installation that two tools are told of
- **THEN** each tool's telling is handed the same deploy and its own key alone

#### Scenario: A tool that the maker tells nothing of a deploy

- **WHEN** the maker tells a tool nothing of the deploy, whatever its key
- **THEN** the maker answers why, and the tool's key is not read

## MODIFIED Requirements

### Requirement: The policy answers what it declares for timber's workflow

The policy SHALL answer, for the checkout and not for a revision, what
it declares for `.github/workflows/timber.yml`: its channel patterns, its
installations, the tools told of each deploy, the commit of `boomdrivedev/timber-action` it names while
timber's release is stuck, and its `[secrets]`, each none where it names
none. The answer SHALL carry no signer, claim or gate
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
- **THEN** the answer carries no pattern, no installation, no tool, no commit and no store, and is not absent
