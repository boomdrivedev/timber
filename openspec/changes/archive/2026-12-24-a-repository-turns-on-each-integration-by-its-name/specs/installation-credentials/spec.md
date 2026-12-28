## MODIFIED Requirements

### Requirement: A GitHub release's credential in a job is the job's own token

The credential of a `github_release` target that `github-actions` runs
SHALL be the job's own token, read from the job's variable of the
credential's name and not through SecretSpec, with no fingerprint. With
none there, or outside a job, apply SHALL answer unreadable naming the
credential and that GitHub gives it to a job
(`a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46`).

#### Scenario: A release in a job

- **WHEN** a job applies `github` with `TIMBER_RELEASES` set to the job's token, and the policy holds no `[secrets]`
- **THEN** the release is made with that token, and SecretSpec is asked nothing

#### Scenario: The same installation by hand

- **WHEN** a person applies `github`, run by `ci = "github-actions"`, on their own machine
- **THEN** apply answers unreadable naming `TIMBER_RELEASES` and that it is the job's own token, and nothing is applied

#### Scenario: A release table with no credential, by hand

- **WHEN** a person applies `cli/github`, run by `ci = "github-actions"`, on their own machine, and its table names no `credential`
- **THEN** apply answers unreadable naming `TIMBER_GITHUB_TOKEN` and that it is the job's own token, and nothing is applied

## ADDED Requirements

### Requirement: A release in a job that names no credential takes the job's token by timber's name

Where `github-actions` runs a `github_release` target whose table names no
`credential`, and the repository defines no `github_release` of its own,
its credential SHALL be `TIMBER_GITHUB_TOKEN`, the job's own token. Where
anything else runs it, the table SHALL name its `credential`, and one
missing SHALL be unreadable naming the installation and `credential`
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys`).

#### Scenario: A release table with no credential in a job

- **WHEN** a job with `TIMBER_GITHUB_TOKEN` set to its own token applies `cli/github`, whose table names no `credential`, and the policy holds no `[secrets]`
- **THEN** the release is made, each run of `gh` has the token in `GH_TOKEN` and no `TIMBER_GITHUB_TOKEN`, and SecretSpec is asked nothing

#### Scenario: A release table with no credential on a host

- **WHEN** `[integrations.github.releases.cli]` names `runs = { kind = "timber/apply" }` and no `credential`
- **THEN** `timber check` is refused naming `cli/github` and `credential`

#### Scenario: A credential that the table names

- **WHEN** `github-actions` runs `cli/github`, whose table names `credential = "CLI_RELEASES"`
- **THEN** its credential is `CLI_RELEASES`, set by the job to its own token
