## MODIFIED Requirements

### Requirement: A target answers the credentials its installation names

A target SHALL answer, for an installation, the SecretSpec name of
each credential that its settings name, once each, in order by name,
read from its own settings alone and opening no credential; none for a
target that takes none; and unreadable naming the key, as desired is,
where it cannot read its settings (`timber-keeps-no-credential`).

#### Scenario: The GitHub release target's credential

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `credential = "GH_RELEASE"` and `files = []`
- **THEN** it answers `GH_RELEASE`, and no store is read

#### Scenario: An adapter's credentials

- **WHEN** a target over a definition that takes credentials is asked those of an installation naming `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION", AWS_SHARED_CREDENTIALS_FILE = "AWS_STAGING" }`
- **THEN** it answers `AWS_STAGING` and `CF_PRODUCTION`, in that order

#### Scenario: A cache on Attic

- **WHEN** the Nix cache target is asked the credentials of an installation whose table names `attic = "fleet:site"`, `build = "packages"` and `list = "site"`, and no `credentials`
- **THEN** it answers none

#### Scenario: A key the target does not read

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `token = "ghp_abc"` beside `credential` and `files`
- **THEN** it answers unreadable naming `token`, and its words hold no `ghp_abc`

#### Scenario: A cache on Cachix

- **WHEN** the Nix cache target is asked the credentials of an installation whose table names `cachix = "boomdrive"`, `build = "packages"`, `list = "set-x86_64-linux"` and `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`
- **THEN** it answers `CACHIX_BOOMDRIVE`, and no store is read

### Requirement: A target answers which of its settings name outputs

A target SHALL answer, for an installation, each setting it reads whose
value names an output or a list of outputs: its key, whether the table
must give it, and the outputs named, its default's where the table gives
none, in order by key. It SHALL read its own settings alone, run nothing
and open no credential, answer none where no setting names an output, and
answer unreadable naming the key, as desired does, where it cannot read
its settings.

#### Scenario: The files of a GitHub release

- **WHEN** the GitHub release target is asked of an installation whose table names `files = ["app-arm64.tar.gz", "app-x64.tar.gz"]`
- **THEN** it answers `files`, not required, with both outputs, and `gh` is not run

#### Scenario: Dash0's dashboards

- **WHEN** the Dash0 target is asked of an installation whose table names `dashboards = ["overview"]`
- **THEN** it answers `dashboards`, required, with `overview`

#### Scenario: The Nix cache's list

- **WHEN** the Nix cache target is asked of an installation whose table names `list = "set-x86_64-linux"`
- **THEN** it answers `list`, required, with `set-x86_64-linux`

#### Scenario: A clan machine's closure

- **WHEN** the clan target is asked of an installation whose table names `machine = "srv"` and `closure = "srv-closure"`
- **THEN** it answers `closure`, required, with `srv-closure`

#### Scenario: An archive left to its default

- **WHEN** the `cloudflare_workers` target is asked of an installation of `site` whose table names no `archive`
- **THEN** it answers `archive`, not required, with `site.tar.gz`

#### Scenario: An adapter of no output

- **WHEN** the `alchemy` target is asked of an installation
- **THEN** it answers no setting
