# Spec Delta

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
