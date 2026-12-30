# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: The table reads no other key

Any key of the table but the four SHALL make desired, current, apply
and report unreadable, naming the key and the four the table reads,
`credential`, `files`, `draft` and `proof`, with nothing run and the key's value
in no words. No token, path, host or repository SHALL be read from the
table (45, rule core.21).

#### Scenario: A token in the table

- **WHEN** the table names `credential`, `files` and `token = "ghp_abc"`
- **THEN** apply is unreadable naming `token`, `credential`, `files`, `draft` and `proof`, its words hold no `ghp_abc`, and `gh` is not run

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

### Requirement: The definition holds the credential, the settings and the variables of every run

timber's own `github_release` SHALL hand its credential by value in
`GH_TOKEN`, named by the installation's `credential`; read `files`, of
type `outputs` and empty where it is not written, and `draft` and `proof`, each a
boolean false where it is not written; drop the host's `GH_*` and `GITHUB_*`; and
set `GH_CONFIG_DIR` to the operation's own empty folder,
`GH_PROMPT_DISABLED` and `GH_NO_UPDATE_NOTIFIER`
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A table that names no `draft`

- **WHEN** an installation names `target.github_release = { credential = "TIMBER_RELEASES", files = ["timber-x86_64-linux.tar.gz", "timber-aarch64-linux.tar.gz"] }`
- **THEN** the table reads, its `draft` and its `proof` false, and each run is given `GH_TOKEN` set to the installation's credential `TIMBER_RELEASES`

#### Scenario: A draft that names no file

- **WHEN** an installation names `target.github_release = { credential = "TIMBER_ACTION_RELEASES", files = [], draft = true }`
- **THEN** the table reads, its `draft` true, naming no asset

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
