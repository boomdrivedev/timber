# Spec Delta

## ADDED Requirements

### Requirement: Init actions writes the workflow from the policy at a landed head

`timber init actions` SHALL take `--branch` (by default `main`),
`--force` and `--json`, read the policy at the branch's landed head, and
write `.github/workflows/timber.yml` under the checkout's root, making
`.github/workflows` where there is none
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`the-policy-is-read-from-a-landed-revision`).

#### Scenario: No workflow yet

- **WHEN** `timber init actions` runs in a checkout with no `.github` folder, at a landed head of `main`
- **THEN** it writes `.github/workflows/timber.yml`, says it is written, and exits 0

#### Scenario: A head not landed

- **WHEN** the landing answers that `main` has not landed its head
- **THEN** it exits 1 naming the branch and the revision, the policy is not asked, and nothing is written

#### Scenario: A checkout's policy is not read

- **WHEN** the working tree's policy file declares a channel pattern that the file at the landed head does not
- **THEN** the workflow's `push` names the landed head's branches alone

### Requirement: Init actions names what each installation's secret holds

Where it writes the file or leaves it as timber writes it, `timber init
actions` SHALL name each installation applied in CI, by component and
then name, with each credential that its secret `TIMBER_CREDENTIALS`
holds a line `<name>=<value>` of, or that it holds none, and print no
value (`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-keeps-no-credential`).

#### Scenario: The cache's credential named

- **WHEN** the policy's installation `cache-darwin`, run by `ci = "github-actions"`, names a Nix cache target with `credential = "cachix-boomdrive"`
- **THEN** it names `cache-darwin` and `cachix-boomdrive` with `TIMBER_CREDENTIALS`, and its words hold no value of the credential

### Requirement: Init actions leaves a workflow as timber writes it

Where the file's bytes are those timber writes, `timber init actions`
SHALL leave it, say it is as timber writes it, and exit 0, with
`--force` or without.

#### Scenario: Run again on the same policy

- **WHEN** `timber init actions` runs twice at one landed head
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

- **WHEN** the file names `branches: [main]`, and the policy at the landed head now declares `alpha/*` naming `bolt/*`
- **THEN** `timber init actions` leaves it naming that line and exits 1, and `timber init actions --force` writes the file naming `branches: [main, 'bolt/**']`, says it is written, and exits 0

#### Scenario: A file with a step of its own

- **WHEN** the file is as timber writes it but for one step of the repository's own before timber's action
- **THEN** `timber init actions` leaves it naming that step's first line and exits 1, and `timber init actions --force` writes timber's file, whose job holds no step but timber's action

### Requirement: Init actions is bound to the landing, the policy and the targets alone

`timber init actions` SHALL be bound to the landing and the policy as
`timber policy` is, and to every target profile built as apply binds
them, with no store opened, no signer bound to sign and no credential
read; and SHALL write nothing but the workflow (`timber-keeps-no-credential`).

#### Scenario: Nothing but the file

- **WHEN** `timber init actions` runs on a host whose bindings file names a store, a signer and `[credentials]`
- **THEN** it opens no store, signs nothing, reads no credential's file, and writes only `.github/workflows/timber.yml`

### Requirement: Init actions writes nothing where an answer it needs is missing

Where the policy at the head, or a target asked the credentials of an
installation applied in CI, answers refused, unreadable or absent,
`timber init actions` SHALL write nothing, print the answer with the
source's own words, and exit as that answer does.

#### Scenario: A target that cannot read its settings

- **WHEN** an installation applied in CI names `target.github_release` with `token = "ghp_abc"` beside its two keys
- **THEN** it exits 3 naming the installation and `token`, its words hold no `ghp_abc`, and nothing is written

#### Scenario: A target profile not bound

- **WHEN** an installation applied in CI names a target profile that no definition and no code profile gives
- **THEN** it exits 4 naming the profile, and nothing is written

### Requirement: Init actions' answer is readable by a program

With `--json`, `timber init actions` SHALL print one JSON document
naming which of the four answers it is: for an answer, the file's path,
whether it was written or left as timber writes it, and each
installation applied in CI with the credentials its secret holds; for a
refusal, its words, a file left as it is naming its path and the line it
is left for.

#### Scenario: A written file as JSON

- **WHEN** `timber init actions --json` writes the file for a policy whose installation `cache-darwin` applied in CI names `cachix-boomdrive`
- **THEN** it prints one JSON document naming ok, the path `.github/workflows/timber.yml`, that it was written, and `cache-darwin` with `cachix-boomdrive`

#### Scenario: A file left as JSON

- **WHEN** `timber init actions --json` leaves a file that differs at its line 3
- **THEN** it prints one JSON document naming refused, the path, and line 3 with what it holds and what timber writes there, and exits 1
