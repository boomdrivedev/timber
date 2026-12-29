# Spec Delta

## ADDED Requirements

### Requirement: timber check refuses what a release build can't deploy

An installation that names `ci = "codebuild"` SHALL be refused where its adapter
is one that the repository defines, or one that runs in the checkout, and where a
program of the repository is told of its deploys. The refusal SHALL name the
installation and the adapter or the integration, in the words that its apply
gives (`one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project`).

#### Scenario: An infrastructure program

- **WHEN** `live` of `web` names `runs = { ci = "codebuild" }` and `target.alchemy`
- **THEN** it refuses, naming `live` of `web` and `alchemy`, and says that it needs another `runs`

#### Scenario: An adapter that reads no checkout

- **WHEN** `live` names `runs = { ci = "codebuild" }` and a target of timber's own that runs apart from a checkout
- **THEN** nothing is refused for it

### Requirement: timber check asks a build's signer for its public half

A policy that names `codebuild` SHALL be refused where no signer that is a key
service's key with its public half may claim what the build signs: a provenance
for a publish, a report for an installation. The refusal SHALL name the signer's
table or `[signers]`, and `public`: the computer that starts the build has no
right over the key, and could record nothing that it left.

#### Scenario: A half left out

- **WHEN** `[publish]` names `codebuild`, and `[signers.release]` names `kms` and no `public`
- **THEN** it refuses, naming `[signers.release]`, `public` and the command of AWS that prints it

## MODIFIED Requirements

### Requirement: A checkout that needs timber.yml holds it

A checkout with no `.github/workflows/timber.yml` SHALL be refused where its
policy names `github-actions` for its publish or an installation, or where a signer of
its policy is a workflow `timber.yml`
(`every-merge-and-each-deploy-runs-one-timber-workflow`).

#### Scenario: No timber.yml

- **WHEN** the installation `live` of `web` runs in `github-actions`, and the checkout holds no `timber.yml`
- **THEN** it refuses, naming `.github/workflows/timber.yml` and `timber init actions`

#### Scenario: A publish on GitHub

- **WHEN** `[publish]` names `github-actions`, no installation does, and the checkout holds no `timber.yml`
- **THEN** it refuses, naming `[publish]` and `timber init actions`

#### Scenario: A repository that GitHub Actions serves nothing of

- **WHEN** neither the publish nor an installation runs in `github-actions`, no signer is a workflow, and the checkout holds no `timber.yml`
- **THEN** nothing is refused for it
