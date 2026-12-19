## MODIFIED Requirements

### Requirement: A target answers the credentials its installation names

A target SHALL answer, for an installation, the name of each of the
host's credentials that its settings name, once each, in order by name,
read from its own settings alone and opening no credential; none for a
target that takes none; and unreadable naming the key, as desired is,
where it cannot read its settings (`timber-keeps-no-credential`).

#### Scenario: The GitHub release target's credential

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `credential = "gh-release"` and `assets = []`
- **THEN** it answers `gh-release`, and no file is opened

#### Scenario: An adapter's credentials

- **WHEN** a target over a definition that takes credentials is asked those of an installation naming `credentials = { CLOUDFLARE_API_TOKEN = "cf-production", AWS_SHARED_CREDENTIALS_FILE = "aws-staging" }`
- **THEN** it answers `aws-staging` and `cf-production`, in that order

#### Scenario: A cache on Attic

- **WHEN** the Nix cache target is asked the credentials of an installation whose table names `attic = "fleet:site"`, `build = "packages"` and `list = "site"`, and no `credentials`
- **THEN** it answers none

#### Scenario: A key the target does not read

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `token = "ghp_abc"` beside its two keys
- **THEN** it answers unreadable naming `token`, and its words hold no `ghp_abc`

#### Scenario: A cache on Cachix

- **WHEN** the Nix cache target is asked the credentials of an installation whose table names `cachix = "boomdrive"`, `build = "packages"`, `list = "set-x86_64-linux"` and `credentials = { CACHIX_AUTH_TOKEN = "cachix-boomdrive" }`
- **THEN** it answers `cachix-boomdrive`, and no file is opened
