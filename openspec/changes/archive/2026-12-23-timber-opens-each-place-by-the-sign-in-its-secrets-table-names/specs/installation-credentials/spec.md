# Spec Delta

## ADDED Requirements

### Requirement: An apply reads each key at the address the policy gives

An apply SHALL read each key at the address of its installation's place, as
`[secrets]` at the landed head gives it and once it is held to the kept one
(`installation-apply`). It SHALL read no other place, and no entry of
SecretSpec's own file SHALL name one, on a host or in a CI job
(`timber-gets-each-credential-through-secretspec@0b5dbea34b20`).

#### Scenario: The site's place

- **WHEN** the policy's store is `onepassword+token://acme-{installation}`, and `live` of `site` names `CLOUDFLARE_SITES`
- **THEN** `CLOUDFLARE_SITES` is read from the vault `acme-site-live`

#### Scenario: An entry in SecretSpec's own file

- **WHEN** a host's own file of SecretSpec's names `site-live = "dotenv:///srv/other.env"` and a default provider, and the policy's store gives another address
- **THEN** each key is read at the policy's address, and neither of the file's is read

### Requirement: SecretSpec is handed the place's sign-in by its own name

Where `sign_in` names what opens the place, timber SHALL hand SecretSpec
each one's value under the name that `sign_in` gives, for the one read. A
sign-in so handed SHALL be used in place of any that the provider would
find by itself. A name that SecretSpec's provider does not take SHALL
answer unreadable with SecretSpec's words
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: One sign-in

- **WHEN** `sign_in` is `["service_account_token"]`, the place is a 1Password vault, and the installation's sign-in is `ops_a`
- **THEN** the provider's program is run with the token `ops_a`

#### Scenario: Another in the variables

- **WHEN** the apply's own variables hold `OP_SERVICE_ACCOUNT_TOKEN=ops_b` beside that sign-in
- **THEN** the provider's program is run with `ops_a`, and never with `ops_b`

#### Scenario: A name the provider does not take

- **WHEN** `sign_in` is `["access_token"]`, and the place is a 1Password vault
- **THEN** apply answers unreadable naming the credential, with SecretSpec's words that name `access_token` and `service_account_token`, and nothing is applied

### Requirement: A job's sign-in comes from its variables

In a GitHub Actions job, timber SHALL take each name of `sign_in` from the
job's variable `TIMBER_SIGN_IN_<NAME>`, the name in capitals, which GitHub
fills from the installation's own secrets. It SHALL ask weir's store
nothing.

#### Scenario: A job's token

- **WHEN** a job applies `live` of `site` with `TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN` set, and `sign_in` is `["service_account_token"]`
- **THEN** SecretSpec opens the place with that value, and weir's store is not asked

### Requirement: A host's sign-in comes from weir's store

On a host, outside a CI job, timber SHALL read each name of `sign_in` from
weir's store, where `timber init` kept it on that host for the repository
and the installation, for the one read of an apply. A variable of the
host's SHALL not be read in its place
(`a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec@aea8219f2ebd`).

#### Scenario: What the setup kept

- **WHEN** `timber init` kept the sign-in `access_token` of `docs/live` on a host, and that host applies `docs/live`
- **THEN** SecretSpec opens the place with the value that was kept

#### Scenario: A variable of the host's

- **WHEN** a host's shell sets `TIMBER_SIGN_IN_ACCESS_TOKEN`, and weir's store holds no `access_token` for `docs/live`
- **THEN** apply answers unreadable, and the variable's value reaches no program that reads a key

### Requirement: A sign-in that is missing is unreadable, and nothing is asked

Where a name of `sign_in` has no value where the apply runs, or one of
whitespace alone, apply SHALL answer unreadable naming the credential, the
installation, the sign-in, where timber looked for it, and `timber init`.
SecretSpec SHALL not be asked, so no session of a person's or of the
machine's is used in its place
(`an-apply-that-cannot-read-its-credential-changes-nothing@3d131708456e`).

#### Scenario: A job with none

- **WHEN** a job applies `live` with `TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN` empty and `OP_SERVICE_ACCOUNT_TOKEN` set
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, `TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN` and `timber init`, the provider's program is not run, and nothing is applied

#### Scenario: One of two on a host

- **WHEN** `sign_in` is `["role_id", "secret_id"]`, and weir's store holds the first alone for `docs/live`
- **THEN** apply answers unreadable naming `secret_id` and weir's store, and SecretSpec is not asked

### Requirement: A place with no sign-in is opened by the provider's own session

Where `sign_in` is empty, timber SHALL hand SecretSpec no sign-in and look
for none. The provider SHALL open the place as it does by itself, by the
session, the role or the variables that the host or the job has, which
timber SHALL leave as they are.

#### Scenario: A role of the machine's

- **WHEN** the policy holds `store = "awssm://eu-west-1"` and `sign_in = []`, and a host applies with `AWS_PROFILE` set
- **THEN** the process in which SecretSpec reads has that `AWS_PROFILE`, and weir's store is asked for no sign-in

#### Scenario: A file

- **WHEN** the policy holds `store = "dotenv:///srv/keys/{installation}"` and `sign_in = []`
- **THEN** each key is read from the installation's file

### Requirement: timber names no provider and no provider's variable

No code of timber SHALL name a provider of a repository's keys, or a
variable that a provider reads. An address of another provider SHALL need
no change of timber
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: Two providers

- **WHEN** a repository's `[secrets]` moves from a 1Password vault with `sign_in = ["service_account_token"]` to a Vault mount with `sign_in = ["role_id", "secret_id"]`, and `timber init` ran after
- **THEN** the same timber hands SecretSpec the two sign-ins by those names, and reads each key from the mount

### Requirement: The sign-in reaches SecretSpec's read alone

A sign-in SHALL reach the one process in which SecretSpec reads, and the
provider's own program that SecretSpec runs. In a job, timber SHALL take
every variable `TIMBER_SIGN_IN_*` out of its own before it runs any
program. A sign-in SHALL be in no argument, no file, no answer and no
variable of any other program (`timber-keeps-no-credential@9f1fbdd83602`).

#### Scenario: The target's tool sees no sign-in

- **WHEN** a job with `TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN` set applies an installation through a stand-in tool
- **THEN** the provider's program sees the token, and no run of the target's tool or of git holds its value or its variable

#### Scenario: A host's sign-in

- **WHEN** a host's apply reads the sign-in of `docs/live` from weir's store
- **THEN** no run of the target's tool sees it, and no argument of any program holds it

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

## MODIFIED Requirements

### Requirement: SecretSpec reads each credential by a declaration timber builds

timber SHALL read each key through SecretSpec's Rust library, by a
declaration it builds from the policy: the project `timber`, the profile
`default`, each name that the installation's target table gives, and the
address and the sign-in of its place. It SHALL read no `secretspec.toml`,
and no variable of SecretSpec's SHALL choose a project, a profile, a scope
or a store
(`timber-gets-each-credential-through-secretspec@0b5dbea34b20`).

#### Scenario: No list in the repository

- **WHEN** the installation `live` of `site` names `CLOUDFLARE_SITES`, and the checkout holds a `secretspec.toml` that declares another project
- **THEN** SecretSpec is asked for `CLOUDFLARE_SITES` of the project `timber` and the profile `default`, and nothing of the file is read

#### Scenario: Another profile in the host's variables

- **WHEN** an apply runs on a host with `SECRETSPEC_PROFILE` and `SECRETSPEC_PROVIDER` set
- **THEN** neither changes which store or which profile is read

## REMOVED Requirements

### Requirement: A host reads the store that SecretSpec's own file names

**Reason**: `[secrets]` of the policy names each installation's place once, for a host and a CI job alike.
**Migration**: Write `[secrets]` in `.config/timber.toml`, land it, run `timber init` on the host, and delete the entry from SecretSpec's own file.

### Requirement: A host's store token comes from weir's store

**Reason**: The place's sign-in, kept by `timber init` under SecretSpec's own name for it, takes the token's place.
**Migration**: Run `timber init` on the host, which asks for each sign-in and keeps it in weir's store.

### Requirement: A CI job reads the store its variables name

**Reason**: The policy names the place, the job's `SECRETSPEC_PROVIDER` is the address that the policy's is held to, and the sign-in comes in timber's own variable and not in the provider's.
**Migration**: Run `timber init`, then `timber init actions --force`, land the workflow, and delete the secret `OP_SERVICE_ACCOUNT_TOKEN`.

### Requirement: The store's token reaches SecretSpec's read alone

**Reason**: The requirement on the sign-in, above, holds the same for each sign-in of any provider.
**Migration**: None.

### Requirement: A store of the run's own variables needs no kept key

**Reason**: Its one use was a GitHub release in a job, whose credential is now the job's own token and has no fingerprint.
**Migration**: Remove `SECRETSPEC_PROVIDER` `env://` from GitHub's settings of an installation that makes a release.
