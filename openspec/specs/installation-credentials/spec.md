# installation-credentials Specification

## Purpose
How an apply gets each credential that an installation's target names:
by a SecretSpec name, through SecretSpec's Rust library, from the
installation's own store, for the one run, on a host and in a CI job
alike, with a keyed fingerprint of each for the signed report
(`timber-gets-each-credential-through-secretspec`).

## Requirements

### Requirement: A target names a credential by its SecretSpec name

A target's table SHALL name each credential by a SecretSpec name:
letters, digits and underscores, beginning with no digit. The name
`TIMBER_FINGERPRINT_KEY` SHALL be timber's own. A name of another form,
or timber's own, SHALL make desired, current, apply and `credentials`
unreadable naming the installation and the key, with the name's text in
no words, since it may be the credential
(`timber-gets-each-credential-through-secretspec@d5d0a6b47446`).

#### Scenario: A name that SecretSpec takes

- **WHEN** an installation names `credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }`
- **THEN** the target answers the credential `CLOUDFLARE_SITES`

#### Scenario: A name with a hyphen

- **WHEN** an installation names `credentials = { CLOUDFLARE_API_TOKEN = "cloudflare-sites" }`
- **THEN** apply answers unreadable naming the installation and `credentials`, says that a name is letters, digits and underscores, holds no `cloudflare-sites`, and runs no program

#### Scenario: timber's own name

- **WHEN** an installation names `credential = "TIMBER_FINGERPRINT_KEY"`
- **THEN** apply answers unreadable naming the installation and `credential`, and no program is run

### Requirement: SecretSpec reads each credential by a declaration timber builds

timber SHALL read each credential through SecretSpec's Rust library, by
a declaration it builds from the installation's target table: the
project `timber`, the profile `default` and each name the table gives.
It SHALL read no `secretspec.toml`, and no variable of SecretSpec's but
the job's `SECRETSPEC_PROVIDER` SHALL choose a project, a profile, a
scope or a store
(`timber-gets-each-credential-through-secretspec@d5d0a6b47446`).

#### Scenario: No list in the repository

- **WHEN** the installation `live` of `site` names `CLOUDFLARE_SITES`, and the checkout holds a `secretspec.toml` that declares another project
- **THEN** SecretSpec is asked for `CLOUDFLARE_SITES` of the project `timber` and the profile `default`, and nothing of the file is read

#### Scenario: Another profile in the host's variables

- **WHEN** an apply runs on a host with `SECRETSPEC_PROFILE` and `SECRETSPEC_PROVIDER` set
- **THEN** neither changes which store or which profile is read

### Requirement: SecretSpec's keychain store is not in timber

timber SHALL be built with each store of SecretSpec's but its keychain
store, since a key kept on a machine is weir's to keep
(`a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec@d71dea200f4b`).

#### Scenario: SecretSpec's keychain store

- **WHEN** the installation's store is `keyring://`
- **THEN** apply answers unreadable naming the credential with SecretSpec's words, and no keychain is read through SecretSpec

### Requirement: A host reads the store that SecretSpec's own file names

On a host, outside a CI job, the installation's store SHALL be the entry
`<component>-<installation>` of `[defaults.providers]` in SecretSpec's
own file, naming any store SecretSpec reads. A host whose file names no
such entry SHALL answer unreadable naming the credential, the file and
the entry, and no other store SHALL be read in its place.

#### Scenario: The site's store on a host

- **WHEN** `live` of `site` is applied on a host whose `~/.config/secretspec/config.toml` names `site-live = "onepassword+token://boomdrive-site-live"` under `[defaults.providers]`
- **THEN** its credentials are read from the vault `boomdrive-site-live`

#### Scenario: No entry for the installation

- **WHEN** the file names a default provider and no `site-live`
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, the file and `site-live`, the default provider is not read, and nothing is applied

### Requirement: A host's store token comes from weir's store

Where the store that a host's entry names is opened by a token, timber
SHALL read that token from weir's store for the one read of an apply,
under the tool `timber`, timber's configuration folder and a name made
from the entry's. A token that weir's store lacks or cannot give SHALL
answer unreadable naming the credential, weir's store and the entry, and
SecretSpec SHALL not be asked. A token in the host's variables SHALL not
be read in its place.

#### Scenario: The vault's token

- **WHEN** weir's store holds a token for `site-live`, whose store is 1Password, and `live` is applied
- **THEN** SecretSpec reads with that token in `OP_SERVICE_ACCOUNT_TOKEN`

#### Scenario: No token kept

- **WHEN** weir's store holds none for `site-live`, and the host's own `OP_SERVICE_ACCOUNT_TOKEN` is set
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, weir's store and `site-live`, and `op` is not run

#### Scenario: A store that takes no token

- **WHEN** the entry `site-live` names a `dotenv://` file
- **THEN** the credentials are read, and weir's store is not asked

### Requirement: A CI job reads the store its variables name

In a GitHub Actions job, the installation's store SHALL be the one
`SECRETSPEC_PROVIDER` names, and its token the one in the store's own
variable, such as `OP_SERVICE_ACCOUNT_TOKEN`. SecretSpec's own file and
weir's store SHALL not be read. An unset or empty variable of either
SHALL answer unreadable naming the credential and the variable, with
nothing applied.

#### Scenario: The site's store in a job

- **WHEN** a job applies `live` with `SECRETSPEC_PROVIDER` `onepassword+token://boomdrive-site-live` and `OP_SERVICE_ACCOUNT_TOKEN` set
- **THEN** `CLOUDFLARE_SITES` is read from that vault with that token

#### Scenario: No store named

- **WHEN** the job's `SECRETSPEC_PROVIDER` is empty
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES` and `SECRETSPEC_PROVIDER`, and nothing is applied

#### Scenario: No token

- **WHEN** `SECRETSPEC_PROVIDER` names a 1Password vault and `OP_SERVICE_ACCOUNT_TOKEN` is empty
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES` and `OP_SERVICE_ACCOUNT_TOKEN`, and `op` is not run

### Requirement: The store's token reaches SecretSpec's read alone

The store's token SHALL reach the one process in which SecretSpec reads,
and the store's own tool that SecretSpec runs. In a job, timber SHALL
take the variable out of its own variables before it runs any program.
The token SHALL be in no argument, no file, no answer and no variable of
any other program (`timber-keeps-no-credential@9f1fbdd83602`).

#### Scenario: The target's tool sees no store token

- **WHEN** a job with `OP_SERVICE_ACCOUNT_TOKEN` set applies an installation through a stand-in tool
- **THEN** the store's tool sees the token, and no run of the target's tool or of git sees `OP_SERVICE_ACCOUNT_TOKEN`

#### Scenario: A host's token

- **WHEN** a host's apply reads the token of `site-live` from weir's store
- **THEN** no run of the target's tool sees it, and no argument of any program holds it

### Requirement: Each read says its reason and its caller

Each read SHALL give SecretSpec the reason
`timber apply <component>/<installation>`, and the caller `timber` with
the operation `apply` and the resource `<component>/<installation>`, so
that SecretSpec's audit log keeps them.

#### Scenario: The audit log's line

- **WHEN** `live` of `site` is applied
- **THEN** SecretSpec's audit log names `CLOUDFLARE_SITES`, the reason `timber apply site/live` and the caller `timber`, and holds no value

### Requirement: A credential that cannot be read is unreadable, naming it and where timber looked

A credential the store does not hold, one of whitespace alone, or one
that SecretSpec cannot read SHALL answer unreadable, never refused or
absent, naming the credential, the installation and the store SecretSpec
read, with SecretSpec's own words where it gave any
(`an-apply-that-cannot-read-its-credential-changes-nothing@3d131708456e`).

#### Scenario: A credential the store lacks

- **WHEN** the vault `boomdrive-site-live` holds no `CLOUDFLARE_SITES`
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, `live` and that vault, and nothing is applied

#### Scenario: An empty credential

- **WHEN** the store gives a newline alone for `CLOUDFLARE_SITES`
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, and nothing is applied

#### Scenario: The store's tool not installed

- **WHEN** the store is 1Password and no `op` is on `PATH`
- **THEN** apply answers unreadable naming `CLOUDFLARE_SITES`, with SecretSpec's words on `op`

### Requirement: A fingerprint is keyed by a secret of the installation's store

A credential's fingerprint SHALL be the HMAC-SHA-256 of its name and its
value, keyed by `TIMBER_FINGERPRINT_KEY` of the installation's store, and
written `hmac-sha256:` and 64 hexadecimal digits. SecretSpec SHALL make
the key, 32 random bytes, where the store lacks it and takes a write. A
store that lacks the key and takes no write SHALL answer unreadable
naming the key and the store. The key SHALL be in no answer
(`each-report-names-a-fingerprint-of-each-credential-it-used@2453ac80da5c`).

#### Scenario: The first use

- **WHEN** a store that takes a write lacks the key, and its installation is applied twice with one credential
- **THEN** the first apply leaves the key in the store, and both name the same fingerprint

#### Scenario: Two installations

- **WHEN** two installations' stores each hold the same value for `CLOUDFLARE_SITES`
- **THEN** their fingerprints of it differ

#### Scenario: A vault whose token reads alone

- **WHEN** a job's token may only read a vault that lacks `TIMBER_FINGERPRINT_KEY`
- **THEN** apply answers unreadable naming `TIMBER_FINGERPRINT_KEY` and the vault, and nothing is applied

### Requirement: A store of the run's own variables needs no kept key

Where the installation's store is SecretSpec's `env`, the variables of
the one run, and they hold no `TIMBER_FINGERPRINT_KEY`, SecretSpec SHALL
make the key for that run alone, since the store keeps nothing after it.
Where they hold one, it SHALL be the key.

#### Scenario: A job's own token

- **WHEN** a job applies `github` with `SECRETSPEC_PROVIDER` `env://`, `TIMBER_RELEASES` set and no `TIMBER_FINGERPRINT_KEY`
- **THEN** the credential is read, and the report names a keyed fingerprint of `TIMBER_RELEASES`

#### Scenario: A key among the variables

- **WHEN** two jobs apply with `env://`, one `TIMBER_FINGERPRINT_KEY` and one value of a credential
- **THEN** both reports name the same fingerprint
