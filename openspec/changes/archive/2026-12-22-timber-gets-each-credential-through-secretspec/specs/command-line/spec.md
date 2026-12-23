## ADDED Requirements

### Requirement: Init actions names what each installation's store holds

Where it writes the file or leaves it as timber writes it, `timber init
actions` SHALL name each installation applied in CI, by component and
then name, with each credential that its store holds, or that it names
none, and each credential that is the job's own token, read with
`SECRETSPEC_PROVIDER` `env://`, and print no value
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-keeps-no-credential`).

#### Scenario: The cache's credential in its store

- **WHEN** the policy's installation `cache-darwin`, run by `ci = "github-actions"`, names a Nix cache target with `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`
- **THEN** it names `cache-darwin`, its store and `CACHIX_BOOMDRIVE`, and its words hold no value of the credential

#### Scenario: A GitHub release's token

- **WHEN** the policy's installation `github`, run by `ci = "github-actions"`, names a GitHub release target with `credential = "GH_RELEASE"`
- **THEN** it says that `GH_RELEASE` is the job's own token and that `github` names `SECRETSPEC_PROVIDER` `env://`

## MODIFIED Requirements

### Requirement: Apply binds the repository's targets

`timber apply` SHALL be bound with the store opened and never made and
every target profile built, the repository's installations picking among
them (92), and SHALL keep no credential (rule core.21).

#### Scenario: The cache target bound

- **WHEN** `timber apply` runs in a repository whose installation names `target.nix_cache`
- **THEN** the Nix cache target is reached, with no credential read, since it names none, and none written by timber

### Requirement: Init actions is bound to the landing, the policy and the targets alone

`timber init actions` SHALL be bound to the landing and the policy as
`timber policy` is, and to every target profile built as apply binds
them, with no store opened, no signer bound to sign and no credential
read; and SHALL write nothing but the workflow (`timber-keeps-no-credential`).

#### Scenario: Nothing but the file

- **WHEN** `timber init actions` runs on a host whose bindings file names a store and a signer
- **THEN** it opens no store, signs nothing, reads no credential and asks SecretSpec nothing, and writes only `.github/workflows/timber.yml`

### Requirement: Init actions' answer is readable by a program

With `--json`, `timber init actions` SHALL print one JSON document
naming which of the four answers it is: for an answer, the file's path,
whether it was written or left as timber writes it, and each
installation applied in CI with the credentials its store holds; for a
refusal, its words, a file left as it is naming its path and the line it
is left for.

#### Scenario: A written file as JSON

- **WHEN** `timber init actions --json` writes the file for a policy whose installation `cache-darwin` applied in CI names `CACHIX_BOOMDRIVE`
- **THEN** it prints one JSON document naming ok, the path `.github/workflows/timber.yml`, that it was written, and `cache-darwin` with `CACHIX_BOOMDRIVE`

#### Scenario: A file left as JSON

- **WHEN** `timber init actions --json` leaves a file that differs at its line 3
- **THEN** it prints one JSON document naming refused, the path, and line 3 with what it holds and what timber writes there, and exits 1

## REMOVED Requirements

### Requirement: Init actions names what each installation's secret holds

**Reason**: No secret holds a credential; each comes from the installation's own store.

**Migration**: "Init actions names what each installation's store holds".
