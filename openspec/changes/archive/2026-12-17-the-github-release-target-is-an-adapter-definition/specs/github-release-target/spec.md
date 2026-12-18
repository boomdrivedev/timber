## RENAMED Requirements

- FROM: `### Requirement: The GitHub release target is a target profile an installation names by `github_release``
- TO: `### Requirement: The GitHub release target is timber's own definition an installation names by `github_release``

## MODIFIED Requirements

### Requirement: The GitHub release target is timber's own definition an installation names by `github_release`

The GitHub release target SHALL be a definition timber ships, named
`github_release`, read by the one reader of definitions and bound on
every host under that name, for the releases of one repository on
GitHub, pushed to from the host that holds its credential (B.7, C.12).
A host's or a repository's `[adapters.github_release]` SHALL stand over
it whole. timber SHALL name GitHub and `gh` only under
`profiles/target/` (rules core.1, core.2).

#### Scenario: An installation names the GitHub release target

- **WHEN** the installation `github` writes `target.github_release = { credential = "flume-releases", assets = ["flume-x86_64-linux.tar.gz"] }`, and neither the host nor the repository defines `github_release`
- **THEN** apply runs timber's own `github_release` definition with `github`'s settings

#### Scenario: The shipped definition reads

- **WHEN** timber's own `github_release` definition is read
- **THEN** it reads with no refusal, naming the code `github_release`, the settings `assets` and `draft`, and its credential handed by value

## ADDED Requirements

### Requirement: The definition holds the credential, the settings and the variables of every run

timber's own `github_release` SHALL hand its credential by value in
`GH_TOKEN`, named by the installation's `credential`; read `assets`, of
type `outputs` and required, and `draft`, a boolean false where it is
not written; drop the host's `GH_*` and `GITHUB_*`; and set
`GH_CONFIG_DIR` to the operation's own empty folder,
`GH_PROMPT_DISABLED` and `GH_NO_UPDATE_NOTIFIER`, so that an
installation's table reads as it read before
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A table written before

- **WHEN** an installation names `target.github_release = { credential = "timber-releases", assets = ["timber-x86_64-linux.tar.gz", "timber-aarch64-linux.tar.gz"] }`
- **THEN** the table reads, its `draft` false, and each run is given `GH_TOKEN` set to the text of the file `timber-releases` names

#### Scenario: A draft table written before

- **WHEN** an installation names `target.github_release = { credential = "timber-action-releases", assets = [], draft = true }`
- **THEN** the table reads, its `draft` true, naming no asset

### Requirement: Every run of `gh` is one of the definition's runs

Every run that reaches GitHub SHALL be the run the definition names for
its role, filled and run as every run of a definition is. timber's code
for `github_release` SHALL name no program, argument, variable or
credential. It SHALL pick each run and read its answer where one run
does not say enough: a tag peeled to its commit, a release's assets
held, `v<major>` read before it moves, and a tag's version in the store
(`timber-meets-each-system-through-an-adapter`, point 4).

#### Scenario: The draft made by the definition's run

- **WHEN** apply makes a draft of `v0.31.0` in `boomdrivedev/flume` against a stand-in `gh`
- **THEN** the run is `gh release create v0.31.0 --repo github.com/boomdrivedev/flume --verify-tag --draft --title v0.31.0 --notes-file <file>`, the file holding the version's notes

#### Scenario: A host's own run of a read

- **WHEN** the host's `[adapters.github_release]` is timber's own definition with the program of its role `latest` replaced by `/opt/gh/bin/gh`, and current is asked of a table that does not set `draft = true`
- **THEN** `/opt/gh/bin/gh` is run with `api`, `--hostname`, `github.com` and `repos/<owner>/<name>/releases/latest`, and current answers as it answers over `gh`
