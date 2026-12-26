# Spec Delta

## ADDED Requirements

### Requirement: The target says that a GitHub job gives its token

The target bound or defined under the name `github_release` SHALL answer that
what runs an installation gives its credentials where that is the CI service
`github-actions`, and for nothing else that runs one. Each other target of
timber's SHALL answer no
(`a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46`).

#### Scenario: A job and a host

- **WHEN** timber's `github_release` target is asked of the CI service `github-actions`, and then of the kind `timber/apply`
- **THEN** it answers yes, and then no

#### Scenario: A repository's own definition of the name

- **WHEN** a repository's file defines an adapter named `github_release`, and its target is asked of the CI service `github-actions`
- **THEN** it answers yes

#### Scenario: Another adapter in a job

- **WHEN** timber's `cloudflare_workers` target is asked of the CI service `github-actions`
- **THEN** it answers no
