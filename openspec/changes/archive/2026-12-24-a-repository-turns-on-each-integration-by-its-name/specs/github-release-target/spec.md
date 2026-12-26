## RENAMED Requirements

- FROM: `### Requirement: The table names the credential and the assets`
- TO: `### Requirement: The table names the credential and the files`

## MODIFIED Requirements

### Requirement: The table names the credential and the files

The profile's table SHALL hold `credential`, a SecretSpec name, and MAY
hold `files`, a list of the component's output names, each once, empty
where the table names none (C.10, C.12). Each name
SHALL be letters, digits, `.`, `-` and `_`, neither beginning nor ending
with `.`, since GitHub renames any other. A missing `credential` or a key of
another form SHALL make every operation unreadable naming the
installation and the key, with nothing run.

#### Scenario: An asset GitHub would rename

- **WHEN** the table names `files = ["flume linux"]`
- **THEN** apply is unreadable naming `files` and `flume linux`, and `gh` is not run

#### Scenario: An asset named twice

- **WHEN** the table names `files = ["flume.tar.gz", "flume.tar.gz"]`
- **THEN** apply is unreadable naming `files`, and `gh` is not run

#### Scenario: A release of notes alone

- **WHEN** the table names `files = []`, or no `files`
- **THEN** the table reads, and apply attaches no asset

### Requirement: The table reads no other key

Any key of the table but the three SHALL make desired, current, apply
and report unreadable, naming the key and the three the table reads,
`credential`, `files` and `draft`, with nothing run and the key's value
in no words. No token, path, host or repository SHALL be read from the
table (45, rule core.21).

#### Scenario: A token in the table

- **WHEN** the table names `credential`, `files` and `token = "ghp_abc"`
- **THEN** apply is unreadable naming `token`, `credential`, `files` and `draft`, its words hold no `ghp_abc`, and `gh` is not run

### Requirement: Apply reads the notes and the assets by digest

apply SHALL read the version's index, its notes and each named output's
file artifact by digest in the store that the version's record names,
which the core hands it with the version (`version-stores`), checking
each against its digest, before `gh` runs (42, 134, rules core.4, core.5). An index
naming no notes, notes that are not UTF-8, and a named output with no
file artifact SHALL each be refused naming the version and what it
lacks.

#### Scenario: A version published before notes

- **WHEN** the version's index names no artifact of the ecosystem `notes`
- **THEN** apply is refused naming the version and its notes, and `gh` is not run

#### Scenario: An asset the version does not carry

- **WHEN** the table names `files = ["flume-x86_64-linux.tar.gz"]` and the index names no `file` artifact of that output
- **THEN** apply is refused naming the output and the version, and `gh` is not run

#### Scenario: A version in the store its record names

- **WHEN** the core hands apply `0.31.0` at index `A` with the store `first`, and the target was bound beside the store `second`
- **THEN** the index, the notes and each asset are read in `first`, and `second` is asked nothing

### Requirement: The GitHub release target is timber's own definition an installation names by `github_release`

The GitHub release target SHALL be a definition timber ships, named
`github_release`, read by the one reader of definitions and bound on
every host under that name, for the releases of one repository on
GitHub, pushed to with the installation's credential (B.7, C.12).
A host's or a repository's `[adapters.github_release]` SHALL stand over
it whole. timber SHALL name GitHub and `gh` only under
`profiles/target/` (rules core.1, core.2).

#### Scenario: An installation names the GitHub release target

- **WHEN** the installation `github` writes `target.github_release = { credential = "FLUME_RELEASES", files = ["flume-x86_64-linux.tar.gz"] }`, and neither the host nor the repository defines `github_release`
- **THEN** apply runs timber's own `github_release` definition with `github`'s settings

#### Scenario: The shipped definition reads

- **WHEN** timber's own `github_release` definition is read
- **THEN** it reads with no refusal, naming the code `github_release`, the settings `files` and `draft`, and its credential handed by value

### Requirement: The table's draft holds an Action's release

The table SHALL read a third key, `draft`, which is optional too. It SHALL
be a boolean, and a table that does not write it SHALL read as `draft =
false`. A `draft` of another form SHALL make every operation unreadable
naming the installation and `draft`, with nothing run. A table that
sets `draft = true` holds a GitHub Action's release
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A draft that is no boolean

- **WHEN** the table names `credential`, `files` and `draft = "yes"`
- **THEN** apply is unreadable naming `draft`, and `gh` is not run

#### Scenario: A table that does not write draft

- **WHEN** the table names `credential = "FLUME_RELEASES"` and `files = []` alone, and apply runs
- **THEN** the table reads as `draft = false`, and the release is published and marked latest

### Requirement: The definition holds the credential, the settings and the variables of every run

timber's own `github_release` SHALL hand its credential by value in
`GH_TOKEN`, named by the installation's `credential`; read `files`, of
type `outputs` and empty where it is not written, and `draft`, a boolean false where it is
not written; drop the host's `GH_*` and `GITHUB_*`; and set
`GH_CONFIG_DIR` to the operation's own empty folder,
`GH_PROMPT_DISABLED` and `GH_NO_UPDATE_NOTIFIER`
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A table written before

- **WHEN** an installation names `target.github_release = { credential = "TIMBER_RELEASES", files = ["timber-x86_64-linux.tar.gz", "timber-aarch64-linux.tar.gz"] }`
- **THEN** the table reads, its `draft` false, and each run is given `GH_TOKEN` set to the installation's credential `TIMBER_RELEASES`

#### Scenario: A draft table written before

- **WHEN** an installation names `target.github_release = { credential = "TIMBER_ACTION_RELEASES", files = [], draft = true }`
- **THEN** the table reads, its `draft` true, naming no asset
