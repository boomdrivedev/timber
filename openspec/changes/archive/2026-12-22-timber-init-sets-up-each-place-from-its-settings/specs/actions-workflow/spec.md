# Spec Delta

## ADDED Requirements

### Requirement: The job is handed the address kept for its installation

The job SHALL set the variable `SECRETSPEC_PROVIDER` from the variable of
that name that GitHub gives the job, on every run, whatever the policy
names, so an apply in it can compare the address with the policy's
(`every-merge-and-each-deploy-runs-one-timber-workflow@95969dc919b8`).

#### Scenario: The job's variable

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job's `env` is `SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}`, and nothing else

## MODIFIED Requirements

### Requirement: The job reads the dispatch's installation's secrets and records no deployment

The job SHALL name the GitHub environment of the dispatch's installation, <!-- boom: allow environment -->
`<component>-<installation>`, its component `repository` where the dispatch
names none, with `deployment: false`. So it reads that installation's
secrets alone, none on a push or a deletion, and GitHub records no
deployment of the job's; `deployments: write` is for timber's own record
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timbers-action-records-each-deploy-on-github`).

#### Scenario: The job's secrets' set

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job's `environment:` names `name: ${{ inputs.environment && format('{0}-{1}', inputs.component || 'repository', inputs.environment) || '' }}` and `deployment: false`, and nothing else <!-- boom: allow environment -->

### Requirement: Two installations applied in CI of one name are refused

Where two installations whose `runs` names `ci = "github-actions"` have
joined names, `<component>-<installation>`, that are equal ignoring case,
the command SHALL refuse naming each and the joined name, and write
nothing: GitHub keeps one of a name in a repository, whatever its case
(`timbers-setup-makes-each-installations-github-environment`). <!-- boom: allow environment -->

#### Scenario: Two installations of one name

- **WHEN** `a` declares the installation `b-c` and `a-b` declares `c`, each run by `ci = "github-actions"`
- **THEN** `timber init actions` is refused naming `b-c` of `a`, `c` of `a-b` and the name `a-b-c`, and the workflow is not written

#### Scenario: One name in two components

- **WHEN** the policy declares `site` and `api`, and each declares the installation `live` run by `ci = "github-actions"`
- **THEN** the workflow is written, since `site-live` and `api-live` differ
