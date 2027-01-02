# github-release-target Specification

## Purpose
The target profile bound as `github_release` (B.7, C.12): the GitHub
release of a version's tag made or updated in the checkout's repository,
the version's notes as its text and the outputs the table names as its
assets, with GitHub's own CLI and the host's token; current the release
GitHub marks latest.

## Requirements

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

Any key of the table but the four SHALL make desired, current, apply
and report unreadable, naming the key and the four the table reads,
`credential`, `files`, `draft` and `proof`, with nothing run and the key's value
in no words. No token, path, host or repository SHALL be read from the
table (45, rule core.21).

#### Scenario: A token in the table

- **WHEN** the table names `credential`, `files` and `token = "ghp_abc"`
- **THEN** apply is unreadable naming `token`, `credential`, `files`, `draft` and `proof`, its words hold no `ghp_abc`, and `gh` is not run

### Requirement: The token reaches each run of `gh` alone

Every run SHALL be `gh` as found on `PATH`, handed the token in
`GH_TOKEN` and in no argument, with `GH_PROMPT_DISABLED` set. The token
SHALL be handed to the operation's own runs of `gh` and to no other
program (record 0033, rule core.21).

#### Scenario: The token goes in the run's variable

- **WHEN** the installation's store holds `ghp_abc` for `FLUME_RELEASES`, and apply runs against a stand-in `gh`
- **THEN** every run sees `GH_TOKEN` set to `ghp_abc`, and no argument of any run holds `ghp_abc`

### Requirement: No run of `gh` reads the host's own settings

Every variable whose name begins `GH_` or `GITHUB_` in timber's own
environment SHALL be removed from each run's environment. Each run's
`GH_CONFIG_DIR` SHALL name an empty folder the operation made for it
alone and removes when it ends, so no sign-in, host or repository of the
host's own `gh` is read (record 0033, rule core.21).

#### Scenario: The host's own settings are not read

- **WHEN** timber's environment sets `GITHUB_TOKEN`, `GH_HOST`, `GH_REPO` and `GH_CONFIG_DIR`, and apply runs against a stand-in `gh`
- **THEN** no run sees `GITHUB_TOKEN`, `GH_HOST` or `GH_REPO`, and each sees a `GH_CONFIG_DIR` that is empty and is not the host's

### Requirement: The release is the checkout's repository's

Every run SHALL name the checkout's repository, by its remote's owner
and name, on github.com. apply SHALL refuse a version whose index names
another publishing repository, or none, or no revision, before `gh` runs
(138, rule core.60). An operation whose checkout's repository is unread
SHALL be unreadable with the reason.

#### Scenario: Another repository's index

- **WHEN** the checkout's repository is `boomdrivedev/flume` and the version's index names `boomdrivedev/sluice`
- **THEN** apply is refused naming both, and `gh` is not run

### Requirement: desired is the channel's head

The profile SHALL answer desired with the head the core hands it, once
its table reads, and absent where the core's head is absent (31, 88).

#### Scenario: An empty channel

- **WHEN** desired is asked of an installation whose channel's head the core answers absent
- **THEN** desired is absent, and `gh` is not run

### Requirement: Apply reads the notes and the assets by digest

apply SHALL read the version's index, its notes and each named output's
file artifact by digest in the store that the version's record names,
which the core hands it with the version (`version-stores`), checking
each against its digest, before `gh` runs (42, 134, rules core.4, core.5). An index
naming no notes, notes that are not UTF-8, and a named output with no
file artifact SHALL each be refused naming the version and what it
lacks.

#### Scenario: A version whose index names no notes

- **WHEN** the version's index names no artifact of the ecosystem `notes`
- **THEN** apply is refused naming the version and its notes, and `gh` is not run

#### Scenario: An asset the version does not carry

- **WHEN** the table names `files = ["flume-x86_64-linux.tar.gz"]` and the index names no `file` artifact of that output
- **THEN** apply is refused naming the output and the version, and `gh` is not run

#### Scenario: A version in the store its record names

- **WHEN** the core hands apply `0.31.0` at index `A` with the store `first`, and the target was bound beside the store `second`
- **THEN** the index, the notes and each asset are read in `first`, and `second` is asked nothing

### Requirement: Apply releases only the tag GitHub holds at the version's revision

apply SHALL read the version's tag in the repository on GitHub, peeled
to its commit, and SHALL refuse the version, running nothing more, where
GitHub holds no such tag or holds it at another revision than the
index's, naming the tag and each revision (22, rules core.6, core.79).
No run SHALL make, move or delete a version's tag. The one tag that a
run makes or moves is `v<major>`, and only an apply of a table that sets
`draft = true` does that.

#### Scenario: A tag GitHub does not hold

- **WHEN** GitHub answers `gh: Not Found (HTTP 404)` for the tag `v0.31.0`
- **THEN** apply is refused naming `v0.31.0` and the repository, and no release is read or made

#### Scenario: A tag at another revision

- **WHEN** GitHub holds `v0.31.0` at a revision other than the one the index names
- **THEN** apply is refused naming `v0.31.0` and both revisions, no release is read or made, and no tag is made or moved

#### Scenario: A release made only on a tag held

- **WHEN** apply makes, writes or publishes a release against a stand-in `gh`, for a table that sets `draft = true` or does not
- **THEN** each run that makes, writes or publishes it is given `--verify-tag`

### Requirement: Apply writes to no release but its version's

No run SHALL write to the release of another tag than the version's, such as
the prerelease of a fix build, whose tag names no version
(`a-github-release-is-made-only-for-its-versions-tag`).

#### Scenario: A fix build's prerelease

- **WHEN** GitHub holds a prerelease that the owner made of a fix build's tag, and apply of `v0.31.0` runs
- **THEN** no run writes to the release of that tag, and the prerelease keeps its text, its assets and its mark

### Requirement: Apply makes a release the tag lacks as a draft

apply SHALL find the tag's release, published or a draft. Where there is
none, it SHALL make one as a draft, titled by the tag, holding the
version's notes as its text, before any asset is attached. An apply that
stopped after making a draft SHALL leave it for the next apply to
finish, and none SHALL make a second release of one tag.

#### Scenario: A first apply

- **WHEN** the table does not set `draft = true`, GitHub holds the tag `v0.31.0` and no release of it, and apply runs
- **THEN** a draft release of `v0.31.0` is made with the version's notes, then its assets are uploaded, then it is published

#### Scenario: A draft an earlier apply left

- **WHEN** the table does not set `draft = true`, GitHub holds a draft release of `v0.31.0`, and apply runs
- **THEN** no release is made, and that draft is given its assets and published

### Requirement: Apply attaches each asset the release does not hold

apply SHALL upload each named output's bytes under the output's name,
its checksum file, and the version's proof where the table asks for it, where the
release holds no uploaded asset of that name with the bytes' digest, replacing one
of that name, and SHALL upload none it holds so (C.12). No asset SHALL be removed,
so one the version does not name stays as it is.

#### Scenario: Assets held already

- **WHEN** the release of `v0.31.0` holds every named asset and each one's checksum file with its bytes' digest
- **THEN** apply uploads nothing

#### Scenario: An asset of other bytes

- **WHEN** the release holds `flume-x86_64-linux.tar.gz` with another digest than the version's bytes
- **THEN** apply uploads the version's bytes under that name in its place, and removes no other asset

#### Scenario: A checksum file of other bytes

- **WHEN** the release holds `flume-x86_64-linux.tar.gz` with its bytes' digest, and `flume-x86_64-linux.tar.gz.sha256` with another digest than its line's
- **THEN** apply uploads `flume-x86_64-linux.tar.gz.sha256` alone

#### Scenario: A release that holds no checksum file

- **WHEN** the release of `v0.31.0` holds every named asset with its bytes' digest and no checksum file, and apply of `v0.31.0` runs
- **THEN** apply uploads each checksum file and no other asset

#### Scenario: A second apply

- **WHEN** apply of `v0.31.0` converges, and apply of `v0.31.0` runs again
- **THEN** the second apply uploads nothing, and the release's assets, text, title and mark are as the first left them

### Requirement: No run deletes a release or an asset

No run of the target SHALL delete a release or an asset. An asset of other
bytes SHALL be replaced by the upload of its own name alone, with `--clobber`
(`a-github-release-is-made-only-for-its-versions-tag@cd4ca95f54fe`).

#### Scenario: Whatever the release held before

- **WHEN** the release lacks some named assets, holds others with other bytes, and holds `checksums.txt`, which a person added by hand
- **THEN** one upload gives the named assets that it lacks or holds with other bytes, and `checksums.txt` stays, as `an_apply_uploads_each_named_asset_the_release_lacks_and_removes_none` holds

### Requirement: Apply publishes the release last, marked latest

Where the table does not set `draft = true`, apply SHALL last write the
release's text as the version's notes and its title as the tag, and
SHALL publish it, not a prerelease, marked the release GitHub calls
latest, so current reads it (C.12, 134). A release published already
SHALL be written so again.

#### Scenario: A move back

- **WHEN** the table does not set `draft = true`, and apply of `v0.30.0` runs while `v0.31.0`'s release is marked latest
- **THEN** `v0.30.0`'s release is published marked latest, its text is `v0.30.0`'s notes, and no tag is made or moved

### Requirement: current is the version of the release GitHub marks latest

Where the table does not set `draft = true`, current SHALL read the
release GitHub marks latest in the repository and SHALL answer the
index that the record of the installation's component's version of its
tag names, read in the store that the record names (`version-stores`)
(89, rule core.4).

#### Scenario: After a converged apply

- **WHEN** the table does not set `draft = true`, GitHub marks `v0.31.0`'s release latest, and the drive store records the component's version `v0.31.0` at the index `A`
- **THEN** current answers `A`

### Requirement: current is unread where no release names a version

Where the table does not set `draft = true`, current SHALL answer unread
with the reason, never a digest, where GitHub marks no release latest and
lists a published one, naming the repository, and where the latest release's tag names no
version of the component that the drive store records or, where
`version-stores` reads it there, the bound store holds, naming the tag
(119). Where GitHub lists the releases and none is published, current SHALL
answer absent.

#### Scenario: A repository with no release

- **WHEN** the table does not set `draft = true`, and GitHub answers `gh: Not Found (HTTP 404)` for the latest release and lists no release but drafts
- **THEN** current is absent

#### Scenario: A repository that the key may not see

- **WHEN** the table does not set `draft = true`, and GitHub answers `gh: Not Found (HTTP 404)` for the latest release and for the list of releases
- **THEN** current is unread in `gh`'s words, and is not absent

#### Scenario: A release made by hand

- **WHEN** the table does not set `draft = true`, and the latest release's tag is `nightly`, which names no version of the component that the drive store records or the store holds
- **THEN** current is unread naming `nightly`, and is no digest

### Requirement: report is the latest release's version and when GitHub updated it

Where the table does not set `draft = true`, report SHALL answer the
digest current answers, with `converged_at` the latest release's
`updated_at` as GitHub answers it (91). A release with no `updated_at`
SHALL be unread. Where current is unread, report SHALL be unread with
the same reason (119).

#### Scenario: Reported after a converged apply

- **WHEN** the table does not set `draft = true`, apply converges, and GitHub answers the latest release with `updated_at` `2026-11-18T20:22:59Z`
- **THEN** report answers the applied index and `2026-11-18T20:22:59Z`

### Requirement: GitHub's words are the answer

A run of `gh` that exits other than as its operation allows SHALL make
that operation unreadable, naming the command run and carrying `gh`'s
stderr verbatim, never the token, and nothing after it SHALL run (59,
rule core.19).

#### Scenario: A token that may not write

- **WHEN** GitHub answers the draft's making with `HTTP 403: Resource not accessible by personal access token`
- **THEN** apply is unreadable carrying those words, and no asset is uploaded

### Requirement: The profile passes the target group

The GitHub release target SHALL pass the conformance suite's target
group, declaring that it holds a marker, in its own tests against a
scripted GitHub that answers each operation of the profile as `gh`
would, in `check-fast` (93, rule core.33). It SHALL pass it once over a
table that does not set `draft`, whose marker is the latest release,
and once over a table that sets `draft = true`, whose marker is
`v<major>`.

#### Scenario: The target group over a scripted GitHub

- **WHEN** the GitHub release target's tests run the target group over the scripted GitHub
- **THEN** every scenario of the group that applies to a target holding a marker passes

#### Scenario: The target group over a draft table

- **WHEN** the GitHub release target's tests run the target group over the scripted GitHub, each installation's table setting `draft = true`
- **THEN** every scenario of the group that applies to a target holding a marker passes, and the scripted GitHub holds no published release

### Requirement: Against GitHub, by hand

A test tagged `check-github-release` SHALL run the target group and apply versions to
the repository that `TIMBER_TOOLS_GITHUB_RELEASE` names, with the `gh` the tree pins.
It SHALL check each release's text, assets, proof and mark, and, for a table with
`draft = true`, that each release stays a draft or published as it was, and where
`v<major>` is. It SHALL refuse to run without the setting, naming it. No gate task
SHALL run it, since its token is a file a person makes (rule core.38).

#### Scenario: Run without the setting

- **WHEN** `moon run command:github-release` runs with `TIMBER_TOOLS_GITHUB_RELEASE` unset
- **THEN** it fails naming `TIMBER_TOOLS_GITHUB_RELEASE`, and nothing reaches GitHub

#### Scenario: A draft table against GitHub

- **WHEN** the run applies two versions, and a version a person published, through a table that sets `draft = true`
- **THEN** each draft stays a draft, the published release stays published with the person's text and takes the proof alone, `v<major>` names each applied version's commit after its apply, and the run removes the `v<major>` tag that it set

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
- **THEN** it reads with no refusal, naming the code `github_release`, the settings `files`, `draft` and `proof`, and its credential handed by value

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

### Requirement: A draft table's apply leaves the release as a person left it

Where the table sets `draft = true`, apply SHALL find or make the tag's
release, as a draft, upload its assets as for any table, and write its title as
the tag and its text as the notes. Where a person published it, apply SHALL write
nothing of it but the proof, where the table asks for that. It SHALL NOT publish
the release, mark it latest or a prerelease, or make it a draft again
(`a-timber-action-release-is-listed-by-a-maintainers-publish-of-its-draft`).

#### Scenario: A first apply of a draft table

- **WHEN** the table sets `draft = true`, GitHub holds the tag `v1.4.0` and no release of it, and apply runs
- **THEN** a draft release of `v1.4.0` is made with the version's notes, its assets are uploaded, and the release is still a draft, marked neither latest nor a prerelease

#### Scenario: A release a person published

- **WHEN** the table sets `draft = true` and `proof = true`, a person has published the release of `v1.4.0` with a text of their own, and apply runs
- **THEN** `timber-proof.json` is uploaded and `v1` is set, and the release stays published with that text, its title, its other assets and its mark

### Requirement: A draft table's apply sets v<major> to the version's commit

Where the table sets `draft = true`, apply SHALL then read `v<major>`,
`v` and the version's semantic major number, on GitHub. Where the tag
names another object, or none, apply SHALL set it to the index's
revision in one call naming the object read, or none, so GitHub refuses
it where the tag moved. The refusal SHALL be the answer, with no second
try. No other major's tag SHALL move
(`a-name-moves-only-from-the-digest-it-is-expected-at`).

#### Scenario: No major version tag yet

- **WHEN** the table sets `draft = true`, GitHub holds no tag `v1`, and apply of `v1.4.0` runs
- **THEN** `v1` is made at the revision that `v1.4.0`'s index names

#### Scenario: A move back within a major

- **WHEN** the table sets `draft = true`, GitHub holds `v1` at `v1.5.0`'s commit, and apply of `v1.4.0` runs
- **THEN** `v1` is moved to `v1.4.0`'s commit, and the tags `v1.4.0` and `v1.5.0` stay where they were

#### Scenario: A version of another major

- **WHEN** the table sets `draft = true`, GitHub holds `v1` at `v1.5.0`'s commit, and apply of `v2.0.0` runs
- **THEN** `v2` is made at `v2.0.0`'s commit, and `v1` stays at `v1.5.0`'s commit

#### Scenario: A major version tag at the commit already

- **WHEN** the table sets `draft = true`, GitHub holds `v1` at `v1.4.0`'s commit, and apply of `v1.4.0` runs
- **THEN** no run sets `v1`

#### Scenario: A major version tag moved after it was read

- **WHEN** the table sets `draft = true`, apply reads `v1` at one commit, and GitHub refuses the move because `v1` is no longer there
- **THEN** apply is unreadable carrying GitHub's words, and no second move of `v1` is run

#### Scenario: A version that is no semantic version

- **WHEN** the table sets `draft = true`, and apply of the version `nightly` runs
- **THEN** apply is refused naming `nightly`, and `gh` is not run

### Requirement: A draft table's current is the version that its highest major version tag names

Where the table sets `draft = true`, current SHALL read the
repository's major version tags, `v0` or `v` and a number with no
leading zero, and SHALL take the one with the highest number, peeled to
its commit. It
SHALL answer the index of the component's version whose tag GitHub holds
at that commit, where the store names that index at the version and the
index names that revision and that major (89, rule core.4).

#### Scenario: After a converged apply of a draft table

- **WHEN** the table sets `draft = true`, GitHub holds `v1` and `v1.4.0` at one commit, and the store resolves the component's version `v1.4.0` to the index `A`, whose revision is that commit
- **THEN** current answers `A`

#### Scenario: Two majors

- **WHEN** the table sets `draft = true`, GitHub holds `v1` at `v1.5.0`'s commit and `v2` at `v2.0.0`'s commit, and the store holds both versions
- **THEN** current answers the index of `v2.0.0`

### Requirement: A draft table's current is unread where no major version tag names a version

Where the table sets `draft = true`, current SHALL answer unread with
the reason, never a digest, in two cases: no version of that major is
tagged at the highest tag's commit, which names the tag and the commit;
and several versions are tagged there, which names each tag (119). Where GitHub
lists the tags and none is a major version tag, current SHALL answer absent.

#### Scenario: No major version tag

- **WHEN** the table sets `draft = true`, and GitHub holds the tag `v1.4.0` and no major version tag
- **THEN** current is absent

#### Scenario: A major version tag made by hand

- **WHEN** the table sets `draft = true`, and GitHub holds `v1` at a commit at which no version of the component is tagged
- **THEN** current is unread naming `v1` and the commit, and is no digest

### Requirement: A draft table's report is the version that v<major> names and when its release was updated

Where the table sets `draft = true`, report SHALL answer the digest
that current answers. Its `converged_at` SHALL be the `updated_at` that
GitHub answers for the release of that version's tag, a draft or
published. report SHALL be unread where the tag has no release, or the
release has no `updated_at`. Where current is unread, report SHALL be
unread with the same reason (91, 119).

#### Scenario: Reported after a converged apply of a draft table

- **WHEN** the table sets `draft = true`, apply of `v1.4.0` converges, and GitHub answers the draft of `v1.4.0` with `updated_at` `2026-12-17T10:00:00Z`
- **THEN** report answers the applied index and `2026-12-17T10:00:00Z`

#### Scenario: A version with no release

- **WHEN** the table sets `draft = true`, and `v1` names `v1.4.0`'s commit, and GitHub holds no release of `v1.4.0`
- **THEN** report is unread naming `v1.4.0`

### Requirement: The definition holds the credential, the settings and the variables of every run

timber's own `github_release` SHALL hand its credential by value in
`GH_TOKEN`, named by the installation's `credential`; read `files`, of
type `outputs` and empty where it is not written, and `draft` and `proof`, each a
boolean false where it is not written; name no variable of the host's; and
set `GH_CONFIG_DIR` to the operation's own empty folder,
`GH_PROMPT_DISABLED` and `GH_NO_UPDATE_NOTIFIER`
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A table that names no `draft`

- **WHEN** an installation names `target.github_release = { credential = "TIMBER_RELEASES", files = ["timber-x86_64-linux.tar.gz", "timber-aarch64-linux.tar.gz"] }`
- **THEN** the table reads, its `draft` and its `proof` false, and each run is given `GH_TOKEN` set to the installation's credential `TIMBER_RELEASES`

#### Scenario: A draft that names no file

- **WHEN** an installation names `target.github_release = { credential = "TIMBER_ACTION_RELEASES", files = [], draft = true }`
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

### Requirement: The credential is the installation's, handed by value

The table's `credential` SHALL name the job's own token where
`github-actions` runs the installation, and elsewhere a key of the
installation's place (`installation-credentials`). current, apply and
report SHALL be handed the token, SHALL hold it for that operation alone,
and SHALL write it nowhere and put it in no answer's words (64, rule
core.21). desired SHALL be handed none.

#### Scenario: The store lacks the token

- **WHEN** the table names `credential = "FLUME_RELEASES"`, a kind runs the installation, and its place holds no `FLUME_RELEASES`
- **THEN** apply is unreadable naming `FLUME_RELEASES` and the place, and `gh` is not run

#### Scenario: The job's own token

- **WHEN** `github-actions` runs the installation, and the job sets `FLUME_RELEASES` to its own token
- **THEN** each run of `gh` has that token in `GH_TOKEN`, and no `FLUME_RELEASES`

### Requirement: Each named file has its checksum file beside it

For each output that `files` names, apply SHALL attach to the release a
second asset, named for the output with `.sha256` after it, for a table
that sets `draft = true` too. It SHALL do so with no setting, and attach
no checksum file of any other asset
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A checksum file for each file

- **WHEN** the table names `files = ["cli-x86_64-linux.tar.gz", "cli-aarch64-darwin.tar.gz"]`, GitHub holds the version's tag and no release of it, and apply runs
- **THEN** the release holds those two assets, `cli-x86_64-linux.tar.gz.sha256` and `cli-aarch64-darwin.tar.gz.sha256`, and no other

#### Scenario: A draft release's checksum files

- **WHEN** the table sets `draft = true` and names `files = ["cli-x86_64-linux.tar.gz"]`, and apply runs
- **THEN** the draft holds `cli-x86_64-linux.tar.gz` and `cli-x86_64-linux.tar.gz.sha256`

#### Scenario: A release of notes alone has no checksum file

- **WHEN** the table names no `files`, and apply runs
- **THEN** the release holds no asset

### Requirement: A checksum file holds what shasum prints

A checksum file SHALL hold one line, as `shasum -a 256 <file>` prints it:
the SHA-256 of the bytes that apply uploads under the output's name, in 64
lowercase hexadecimal digits, two spaces, the output's name with no
folder, and a newline.

#### Scenario: The line of a file

- **WHEN** the version's bytes of the output `list.txt` are `hello` and a newline, and apply attaches them
- **THEN** `list.txt.sha256` holds `5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03`, two spaces, `list.txt` and a newline, and nothing more

### Requirement: No two assets of a release have one name

A table whose `files` names both an output and that output's name with
`.sha256` after it SHALL make current, apply and report unreadable,
naming the installation, `files` and both names, with no `gh` run. An
output of the version whose name ends so and which `files` does not name
SHALL change nothing.

#### Scenario: A file named as another's checksum file

- **WHEN** the table names `files = ["cli.tar.gz", "cli.tar.gz.sha256"]`, and the version's index names a file of each
- **THEN** apply is unreadable naming `files`, `cli.tar.gz` and `cli.tar.gz.sha256`, and `gh` is not run

#### Scenario: An output that the table does not name

- **WHEN** the version's index names the outputs `cli.tar.gz` and `cli.tar.gz.sha256`, and the table names `files = ["cli.tar.gz"]`
- **THEN** the asset `cli.tar.gz.sha256` holds the line of `cli.tar.gz`'s bytes, and not the output's bytes

### Requirement: The target says that a GitHub job gives its token

The target bound or defined under the name `github_release` SHALL answer that
what runs an installation gives its credentials where that is the CI service
`github-actions`, and for nothing else that runs one. Each other target of
timber's SHALL answer no
(`a-github-release-target-runs-gh-with-a-token-read-at-use@6911c2c07610`).

#### Scenario: A job and a host

- **WHEN** timber's `github_release` target is asked of the CI service `github-actions`, and then of the kind `timber/apply`
- **THEN** it answers yes, and then no

#### Scenario: A repository's own definition of the name

- **WHEN** a repository's file defines an adapter named `github_release`, and its target is asked of the CI service `github-actions`
- **THEN** it answers yes

#### Scenario: Another adapter in a job

- **WHEN** timber's `cloudflare_workers` target is asked of the CI service `github-actions`
- **THEN** it answers no

### Requirement: The target fills in the job's token for a table with none

The target bound under the name `github_release`, timber's own or a host's,
SHALL be handed `TIMBER_GITHUB_TOKEN` for the `credential` of a table that
names none, where `github-actions` runs the installation. A definition of
the repository's own SHALL be handed its table as written
(`a-github-release-target-runs-gh-with-a-token-read-at-use@6911c2c07610`).

#### Scenario: Timber's own in a job

- **WHEN** `github-actions` runs an installation whose `github_release` table names no `credential`
- **THEN** timber's target is handed the table with `credential = "TIMBER_GITHUB_TOKEN"`

#### Scenario: The repository's own in a job

- **WHEN** the repository defines `github_release` itself, and the same installation names it
- **THEN** its target is handed the table as written, and no credential is read

### Requirement: The table turns the release's proof on

The table SHALL read `proof`, an optional boolean, false where it is not written.
Where it is true, apply SHALL attach one more asset, `timber-proof.json`: a
proof of the version in the form of `version-proof`, for a table that sets
`draft = true` too and wherever the apply runs. Where it is false, apply SHALL
write no such asset and remove none. It SHALL sign nothing for it and attach no
checksum file of it
(`a-github-release-target-runs-gh-with-a-token-read-at-use@6911c2c07610`).

#### Scenario: A project's release

- **WHEN** `acme/shop` names `files = ["shop.tar.gz"]` and `proof = true`, GitHub holds the version's tag and no release of it, and apply runs
- **THEN** the release holds `shop.tar.gz`, `shop.tar.gz.sha256` and `timber-proof.json`, which reads as a proof whose one index is the version's

#### Scenario: A table that does not ask

- **WHEN** the table names no `proof`, the release holds a `timber-proof.json` from before, and apply runs
- **THEN** no `timber-proof.json` is uploaded, and the one that is there stays

#### Scenario: A release of notes alone

- **WHEN** the table names `proof = true` and no `files`, and apply runs
- **THEN** the release holds `timber-proof.json` alone

#### Scenario: A proof that is no boolean

- **WHEN** the table names `proof = "yes"`
- **THEN** apply is unreadable naming `proof`, and `gh` is not run

### Requirement: A release's proof holds every move of its channel

In `timber-proof.json`, `moves` SHALL hold every move that the version was handed
over with (`installation-apply`), whatever the installation runs. So two applies
of one move with the same listed records give the same bytes, and a reader who took any
earlier version finds the move that they took.

#### Scenario: A release after others

- **WHEN** the latest release is of `1.1.0`, the channel moved to `1.0.0`, `1.1.0` and `1.2.0`, and `1.2.0` is applied
- **THEN** `timber-proof.json` holds the three moves, and the file that `TIMBER_PROOF` names is as `version-proof` gives it

### Requirement: A release's proof holds the listed kinds of record alone

Of the claims of the version's proof, `timber-proof.json` SHALL hold each build
record, with the results that it carries, each second build's result, and each
test's result that names no installation, in the proof's order, and no other, one
of a kind that timber does not know among them. A move SHALL stand in `moves`
alone. The file that `TIMBER_PROOF` names SHALL stay as `version-proof` gives it
(`a-github-release-target-runs-gh-with-a-token-read-at-use@6911c2c07610`).

#### Scenario: Another installation's report

- **WHEN** the installation `production-eu` reported the version with a fingerprint of the credential `CLOUD_KEY`, and the release's apply runs
- **THEN** no record of `timber-proof.json` holds `production-eu`, `CLOUD_KEY` or that fingerprint, and the version's build records are all there

#### Scenario: A test on an installation

- **WHEN** a test beside the version names the suite `e2e` and no installation, and another names the installation `production-eu`
- **THEN** `timber-proof.json` holds the first one and not the second

#### Scenario: Another channel's move

- **WHEN** `stable` moved to the version too, and the release follows `beta`
- **THEN** `timber-proof.json` holds the moves of `beta` alone

### Requirement: Each later apply writes the release's proof again

Where the table sets `proof = true` and a release that is not immutable holds no
uploaded `timber-proof.json` with the bytes that this apply gives it, each apply SHALL
upload it in the place of any other, though the version runs already. For one that runs
already, apply SHALL write nothing else.

#### Scenario: A way back

- **WHEN** the channel moved to `1.0.0`, to `1.1.0` and back to `1.0.0`, each applied, and a reader who last took the move to `1.1.0` gives it with `--from` and the proof in the release of `1.0.0`
- **THEN** that proof holds the move given and ends with the third move

#### Scenario: A release made before

- **WHEN** the release of the version that runs holds every named asset and each one's checksum file, and its table names `proof = true` since
- **THEN** the next apply uploads `timber-proof.json` alone, and the release's text, title and mark stay

#### Scenario: The same move applied again

- **WHEN** apply converged and its report stands beside the version, and apply of the same move runs again
- **THEN** no asset is uploaded

#### Scenario: An upload that stopped half way

- **WHEN** an apply stopped after one of two files was uploaded, with GitHub holding `timber-proof.json` in a state other than `uploaded`, and apply runs again
- **THEN** it uploads each asset that the draft lacks and the proof again, and publishes the release

### Requirement: An immutable release keeps the proof that it has

Where GitHub says that the release is immutable and it lacks the bytes that this
apply gives the proof, apply SHALL upload no proof, SHALL end as it would have
otherwise, and SHALL say in its answer that the release's proof ends before the
channel's last move or lacks a newer record, or that the release has none.

#### Scenario: A way back to an immutable release

- **WHEN** the channel moved to `1.0.0`, to `1.1.0` and back to `1.0.0`, the release of `1.0.0` is immutable, and the third move is applied
- **THEN** the release of `1.0.0` is marked latest with the file that it had, apply ends well naming the release and that its proof ends before the last move, and that file is refused for a reader who last took the move to `1.1.0`

#### Scenario: The same move applied to an immutable release

- **WHEN** the release of `1.0.0` was made with its proof and is immutable, and apply of the same move runs again
- **THEN** apply ends well and says nothing of the proof

#### Scenario: An immutable release with no proof

- **WHEN** the version that runs has an immutable release with no `timber-proof.json`, and its table names `proof = true` since
- **THEN** apply ends well and says that the release has none

### Requirement: No release is made without a proof that can be read

Where a part of the version's proof cannot be read, or a table with
`proof = true` is handed a version with no moves, apply SHALL be unreadable naming
the proof and carrying the source's words, with nothing asked of GitHub.

#### Scenario: A store that gives no records

- **WHEN** the version's store answers `503` for the records beside `shop.tar.gz`
- **THEN** apply is unreadable naming the proof of the version and `503`, and `gh` is not run

### Requirement: No file of the table takes the proof's name

A table whose `files` names `timber-proof.json` SHALL make current, apply and
report unreadable, naming the installation, `files` and that name, with no `gh`
run, whatever its `proof` says.

#### Scenario: An output of that name

- **WHEN** the table names `files = ["shop.tar.gz", "timber-proof.json"]`
- **THEN** apply is unreadable naming `files` and `timber-proof.json`, and `gh` is not run

### Requirement: The shipped definition asks what an apply needs of a release

timber's own `github_release` SHALL ask GitHub, for the release of a tag, whether
it is a draft and whether it is immutable, beside its assets. An answer that does
not say whether it is a draft SHALL be unreadable, and one that does not say
whether it is immutable SHALL be read as a release that is not.

#### Scenario: A host's own run

- **WHEN** a host's own definition asks for `tagName,isDraft,isPrerelease,assets` alone, and the release is immutable
- **THEN** apply uploads what the release lacks, and GitHub's refusal is the answer
