## ADDED Requirements

### Requirement: A target is handed the credentials it answered

current, apply and report SHALL each be handed the credentials that the
target answered for the installation, by name, and SHALL reach a
credential in no other way. A target SHALL hand each to its tool's runs
of that operation alone, and SHALL keep none after it. desired and
`credentials` SHALL be handed none (`timber-keeps-no-credential`).

#### Scenario: A credential handed to an apply

- **WHEN** the core asks an apply of an installation whose target answered `CF_PRODUCTION`
- **THEN** the target is handed the value of `CF_PRODUCTION` and no other credential, and its debug form holds no value

## MODIFIED Requirements

### Requirement: A target answers the credentials its installation names

A target SHALL answer, for an installation, the SecretSpec name of
each credential that its settings name, once each, in order by name,
read from its own settings alone and opening no credential; none for a
target that takes none; and unreadable naming the key, as desired is,
where it cannot read its settings (`timber-keeps-no-credential`).

#### Scenario: The GitHub release target's credential

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `credential = "GH_RELEASE"` and `assets = []`
- **THEN** it answers `GH_RELEASE`, and no store is read

#### Scenario: An adapter's credentials

- **WHEN** a target over a definition that takes credentials is asked those of an installation naming `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION", AWS_SHARED_CREDENTIALS_FILE = "AWS_STAGING" }`
- **THEN** it answers `AWS_STAGING` and `CF_PRODUCTION`, in that order

#### Scenario: A cache on Attic

- **WHEN** the Nix cache target is asked the credentials of an installation whose table names `attic = "fleet:site"`, `build = "packages"` and `list = "site"`, and no `credentials`
- **THEN** it answers none

#### Scenario: A key the target does not read

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `token = "ghp_abc"` beside its two keys
- **THEN** it answers unreadable naming `token`, and its words hold no `ghp_abc`

#### Scenario: A cache on Cachix

- **WHEN** the Nix cache target is asked the credentials of an installation whose table names `cachix = "boomdrive"`, `build = "packages"`, `list = "set-x86_64-linux"` and `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`
- **THEN** it answers `CACHIX_BOOMDRIVE`, and no store is read
