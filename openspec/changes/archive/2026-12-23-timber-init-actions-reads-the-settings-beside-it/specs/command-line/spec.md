# Spec Delta

## ADDED Requirements

### Requirement: Init actions writes the workflow from the checkout's policy

`timber init actions` SHALL take `--branch` (by default `main`), the
branch whose pushes the workflow runs on, `--force` and `--json`. It
SHALL read the policy in the checkout it runs in, committed or not, ask
the landing nothing, and write `.github/workflows/timber.yml` under the
checkout's root, making `.github/workflows` where there is none
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A new repository

- **WHEN** `timber init actions` runs in a repository with no commit, whose working tree holds a `.config/timber.toml` and no `.github` folder
- **THEN** it writes `.github/workflows/timber.yml` from that file, says that it is written from the policy in the checkout, and exits 0

#### Scenario: A policy edited and not landed

- **WHEN** the working tree's policy file declares a channel pattern that the file at the landed head does not
- **THEN** the workflow's `push` names that pattern's branches

#### Scenario: A head not landed

- **WHEN** `main`'s head is a commit that the branch has not landed
- **THEN** it writes the workflow and exits 0, and the landing is asked nothing

#### Scenario: Another branch

- **WHEN** `timber init actions --branch trunk` runs in a repository that holds no branch `trunk`
- **THEN** the workflow's `push` names `branches: [trunk]`

#### Scenario: Every other command reads the landed policy

- **WHEN** the working tree's policy file declares a channel that the file at the landed head does not, and `timber policy` runs
- **THEN** its answer does not name that channel

## MODIFIED Requirements

### Requirement: Init actions leaves a workflow as timber writes it

Where the file's bytes are those timber writes, `timber init actions`
SHALL leave it, say it is as timber writes it, and exit 0, with
`--force` or without.

#### Scenario: Run again on the same policy

- **WHEN** `timber init actions` runs twice in a checkout whose policy does not change
- **THEN** the second run leaves the file's bytes as the first wrote them, says it is as timber writes it, and exits 0

### Requirement: Init actions leaves a workflow that differs, unless forced

Where the file differs from what timber writes, `timber init actions`
SHALL leave it, name the first line that differs, what it holds there
and what timber writes there, and exit 1. With `--force` it SHALL write
timber's file in its place and exit 0.

#### Scenario: A workflow kept by hand

- **WHEN** `.github/workflows/timber.yml` holds a workflow that timber did not write
- **THEN** `timber init actions` leaves it, names its first line that differs, says `--force` writes it, and exits 1

#### Scenario: A rewrite after the policy changes

- **WHEN** the file names `branches: [main]`, and the checkout's policy now declares `alpha/*` naming `bolt/*`
- **THEN** `timber init actions` leaves it naming that line and exits 1, and `timber init actions --force` writes the file naming `branches: [main, 'bolt/**']`, says it is written, and exits 0

#### Scenario: A file with a step of its own

- **WHEN** the file is as timber writes it but for one step of the repository's own before timber's action
- **THEN** `timber init actions` leaves it naming that step's first line and exits 1, and `timber init actions --force` writes timber's file, whose job holds no step but timber's action

### Requirement: Init actions writes nothing where an answer it needs is missing

Where the checkout's policy, or a target asked the credentials of an
installation applied in CI, answers refused, unreadable or absent,
`timber init actions` SHALL write nothing, print the answer with the
source's own words, and exit as that answer does.

#### Scenario: A target that cannot read its settings

- **WHEN** an installation applied in CI names `target.github_release` with `token = "ghp_abc"` beside its two keys
- **THEN** it exits 3 naming the installation and `token`, its words hold no `ghp_abc`, and nothing is written

#### Scenario: A target profile not bound

- **WHEN** an installation applied in CI names a target profile that no definition and no code profile gives
- **THEN** it exits 4 naming the profile, and nothing is written

#### Scenario: A policy file that cannot be read

- **WHEN** the checkout's `.config/timber.toml` is not well formed, and the one at the branch's landed head is
- **THEN** it exits 3 naming `.config/timber.toml` and the checkout, with the parser's words, and nothing is written

## REMOVED Requirements

### Requirement: Init actions writes the workflow from the policy at a landed head

**Reason**: The command reads the policy in its own checkout, so a new repository lands its policy and its workflow in one merge (`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`).

**Migration**: Run `timber init actions` in a checkout that holds the policy to write the workflow from. "Init actions writes the workflow from the checkout's policy" says what it reads.
