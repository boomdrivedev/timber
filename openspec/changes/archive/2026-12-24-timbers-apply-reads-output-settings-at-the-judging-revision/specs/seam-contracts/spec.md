## ADDED Requirements

### Requirement: A target answers which of its settings name outputs

A target SHALL answer, for an installation, each setting it reads whose
value names an output or a list of outputs: its key, whether the table
must give it, and the outputs named, its default's where the table gives
none, in order by key. It SHALL read its own settings alone, run nothing
and open no credential, answer none where no setting names an output, and
answer unreadable naming the key, as desired does, where it cannot read
its settings.

#### Scenario: The files of a GitHub release

- **WHEN** the GitHub release target is asked of an installation whose table names the files `app-arm64.tar.gz` and `app-x64.tar.gz` to attach
- **THEN** it answers that one setting, required, with both outputs, and `gh` is not run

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
