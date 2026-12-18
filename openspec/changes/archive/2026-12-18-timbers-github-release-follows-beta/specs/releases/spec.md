## RENAMED Requirements

- FROM: `### Requirement: timber's GitHub release follows stable`
- TO: `### Requirement: timber's GitHub release follows beta`

## MODIFIED Requirements

### Requirement: timber's GitHub release follows beta

`.config/timber.toml` SHALL declare the installation `github` of
`timber`: it follows `beta`, GitHub Actions applies it, and its target
is `github_release`, with the credential `timber-releases` and the two
archives as its assets. So each version that `beta` takes has its
GitHub release: the tag of the landed commit, with the archives that
main's gate built. `stable` SHALL stay as timber gives it.

#### Scenario: The installation

- **WHEN** `root:release` reads `.config/timber.toml`
- **THEN** `github` names `channel = "beta"`, `runs = { ci = "github-actions" }`, and `target.github_release` with `credential = "timber-releases"` and each output as an asset

#### Scenario: A release that follows beta

- **WHEN** `github` names `channel = "beta"`, as the policy file's test `timbers_own_policy_reads` holds it
- **THEN** `root:release` names nothing of `github`'s channel

#### Scenario: A release that follows stable

- **WHEN** `github` names `channel = "stable"`
- **THEN** `root:release` fails, naming `github`, `stable` and `beta`

#### Scenario: An archive left off the release

- **WHEN** `target.github_release` names `assets = ["timber-x86_64-linux.tar.gz"]`
- **THEN** `root:release` fails, naming `timber-aarch64-linux.tar.gz`
