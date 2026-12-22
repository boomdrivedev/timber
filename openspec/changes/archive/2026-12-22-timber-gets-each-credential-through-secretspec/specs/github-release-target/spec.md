## ADDED Requirements

### Requirement: The credential is the installation's, handed by value

The table's `credential` SHALL name a credential of the installation's
store (`installation-credentials`). current, apply and report SHALL be
handed the token, SHALL hold it for that operation alone, and SHALL
write it nowhere and put it in no answer's words (64, rule core.21).
desired SHALL be handed none.

#### Scenario: The store lacks the token

- **WHEN** the table names `credential = "FLUME_RELEASES"` and the installation's store holds no `FLUME_RELEASES`
- **THEN** apply is unreadable naming `FLUME_RELEASES` and the store, and `gh` is not run

## MODIFIED Requirements

### Requirement: The table names the credential and the assets

The profile's table SHALL hold two required keys (C.10, C.12):
`credential`, a SecretSpec name; and `assets`, a list
of the component's output names, each once, possibly empty. Each name
SHALL be letters, digits, `.`, `-` and `_`, neither beginning nor ending
with `.`, since GitHub renames any other. A missing key or one of
another form SHALL make every operation unreadable naming the
installation and the key, with nothing run.

#### Scenario: An asset GitHub would rename

- **WHEN** the table names `assets = ["flume linux"]`
- **THEN** apply is unreadable naming `assets` and `flume linux`, and `gh` is not run

#### Scenario: An asset named twice

- **WHEN** the table names `assets = ["flume.tar.gz", "flume.tar.gz"]`
- **THEN** apply is unreadable naming `assets`, and `gh` is not run

#### Scenario: A release of notes alone

- **WHEN** the table names `assets = []`
- **THEN** the table reads, and apply attaches no asset

### Requirement: The token reaches each run of `gh` alone

Every run SHALL be `gh` as found on `PATH`, handed the token in
`GH_TOKEN` and in no argument, with `GH_PROMPT_DISABLED` set. The token
SHALL be handed to the operation's own runs of `gh` and to no other
program (record 0033, rule core.21).

#### Scenario: The token goes in the run's variable

- **WHEN** the installation's store holds `ghp_abc` for `FLUME_RELEASES`, and apply runs against a stand-in `gh`
- **THEN** every run sees `GH_TOKEN` set to `ghp_abc`, and no argument of any run holds `ghp_abc`

### Requirement: The GitHub release target is timber's own definition an installation names by `github_release`

The GitHub release target SHALL be a definition timber ships, named
`github_release`, read by the one reader of definitions and bound on
every host under that name, for the releases of one repository on
GitHub, pushed to with the installation's credential (B.7, C.12).
A host's or a repository's `[adapters.github_release]` SHALL stand over
it whole. timber SHALL name GitHub and `gh` only under
`profiles/target/` (rules core.1, core.2).

#### Scenario: An installation names the GitHub release target

- **WHEN** the installation `github` writes `target.github_release = { credential = "FLUME_RELEASES", assets = ["flume-x86_64-linux.tar.gz"] }`, and neither the host nor the repository defines `github_release`
- **THEN** apply runs timber's own `github_release` definition with `github`'s settings

#### Scenario: The shipped definition reads

- **WHEN** timber's own `github_release` definition is read
- **THEN** it reads with no refusal, naming the code `github_release`, the settings `assets` and `draft`, and its credential handed by value

### Requirement: The table's draft holds an Action's release

The table SHALL read a third key, `draft`, which is optional. It SHALL
be a boolean, and a table that does not write it SHALL read as `draft =
false`. A `draft` of another form SHALL make every operation unreadable
naming the installation and `draft`, with nothing run. A table that
sets `draft = true` holds a GitHub Action's release
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A draft that is no boolean

- **WHEN** the table names `credential`, `assets` and `draft = "yes"`
- **THEN** apply is unreadable naming `draft`, and `gh` is not run

#### Scenario: A table that does not write draft

- **WHEN** the table names `credential = "FLUME_RELEASES"` and `assets = []` alone, and apply runs
- **THEN** the table reads as `draft = false`, and the release is published and marked latest

### Requirement: The definition holds the credential, the settings and the variables of every run

timber's own `github_release` SHALL hand its credential by value in
`GH_TOKEN`, named by the installation's `credential`; read `assets`, of
type `outputs` and required, and `draft`, a boolean false where it is
not written; drop the host's `GH_*` and `GITHUB_*`; and set
`GH_CONFIG_DIR` to the operation's own empty folder,
`GH_PROMPT_DISABLED` and `GH_NO_UPDATE_NOTIFIER`
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A table written before

- **WHEN** an installation names `target.github_release = { credential = "TIMBER_RELEASES", assets = ["timber-x86_64-linux.tar.gz", "timber-aarch64-linux.tar.gz"] }`
- **THEN** the table reads, its `draft` false, and each run is given `GH_TOKEN` set to the installation's credential `TIMBER_RELEASES`

#### Scenario: A draft table written before

- **WHEN** an installation names `target.github_release = { credential = "TIMBER_ACTION_RELEASES", assets = [], draft = true }`
- **THEN** the table reads, its `draft` true, naming no asset

## REMOVED Requirements

### Requirement: The credential is the host's, read at the moment of use

**Reason**: The credential comes from the installation's store, not a file the host names.

**Migration**: "The credential is the installation's, handed by value".
