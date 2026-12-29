# Spec Delta

## ADDED Requirements

### Requirement: A release that carries files carries the version's proof

Where `files` names an output, apply SHALL attach one more asset,
`timber-proof.json`: the version's proof in the form of `version-proof`, for a
table that sets `draft = true` too, and wherever the apply runs. It SHALL do so
with no setting, SHALL sign nothing for it, and SHALL attach no checksum file of
it.

#### Scenario: A project's release

- **WHEN** `acme/shop` names `files = ["shop.tar.gz"]`, GitHub holds the version's tag and no release of it, and apply runs
- **THEN** the release holds `shop.tar.gz`, `shop.tar.gz.sha256` and `timber-proof.json`, which reads as a proof whose one index is the version's

#### Scenario: A release from a person's computer

- **WHEN** no CI service runs the installation, and a person applies it
- **THEN** the release holds the same `timber-proof.json` as one that a job makes of that version by that move

#### Scenario: A release of notes alone

- **WHEN** the table names no `files`, and apply runs
- **THEN** the release holds no `timber-proof.json`

### Requirement: A release that lacks its proof takes it at the next apply

Where a release holds the version's files and no uploaded `timber-proof.json`
with the bytes of the version's proof, apply SHALL upload the proof and no asset
that the release holds already.

#### Scenario: A release made before

- **WHEN** the release of `v0.31.0` holds every named asset and each one's checksum file, and no `timber-proof.json`, and apply of `v0.31.0` runs
- **THEN** apply uploads `timber-proof.json` and no other asset

#### Scenario: An upload that stopped half way

- **WHEN** an apply stopped after one of two files was uploaded, with GitHub holding `timber-proof.json` in a state other than `uploaded`, and apply runs again
- **THEN** it uploads each asset that the draft lacks and the proof again, and publishes the release

### Requirement: A release's proof holds every move of its channel

In `timber-proof.json`, `moves` SHALL hold every move of the installation's
channel from its first, oldest first, up to and including the move that the
apply judged, whatever the installation runs. So two applies of one move give the same
moves, and a reader who took any earlier version finds the move that they took.

#### Scenario: A release after others

- **WHEN** the latest release is of `1.1.0`, the channel moved to `1.0.0`, `1.1.0` and `1.2.0`, and `1.2.0` is applied
- **THEN** `timber-proof.json` holds the three moves, and the file that `TIMBER_PROOF` names is as `version-proof` gives it

#### Scenario: The same version applied again

- **WHEN** apply of `1.2.0` converged, and apply of the same move runs again with no new record beside the version
- **THEN** no asset is uploaded

### Requirement: No release is made without a proof that can be read

Where a part of the version's proof cannot be read, apply SHALL be unreadable
naming the proof and carrying the source's words, with nothing asked of GitHub,
so no release is made, written or published without it.

#### Scenario: A store that gives no records

- **WHEN** the version's store answers `503` for the records beside `shop.tar.gz`
- **THEN** apply is unreadable naming the proof of the version and `503`, and `gh` is not run

### Requirement: No file of the table takes the proof's name

A table whose `files` names `timber-proof.json` SHALL make current, apply and
report unreadable, naming the installation, `files` and that name, with no `gh`
run.

#### Scenario: An output of that name

- **WHEN** the table names `files = ["shop.tar.gz", "timber-proof.json"]`
- **THEN** apply is unreadable naming `files` and `timber-proof.json`, and `gh` is not run

## MODIFIED Requirements

### Requirement: Apply attaches each asset the release does not hold

apply SHALL upload each named output's bytes under the output's name,
its checksum file, and the version's proof, where the release holds no uploaded asset of that
name with the bytes' digest, replacing one of that name, and SHALL
upload none it holds so (C.12). No asset SHALL be removed, so one the
version does not name stays as it is.

#### Scenario: Assets held already

- **WHEN** the release of `v0.31.0` holds every named asset, each one's checksum file and the version's proof, each with its bytes' digest
- **THEN** apply uploads nothing

#### Scenario: An asset of other bytes

- **WHEN** the release holds `flume-x86_64-linux.tar.gz` with another digest than the version's bytes
- **THEN** apply uploads the version's bytes under that name in its place, and removes no other asset

#### Scenario: A checksum file of other bytes

- **WHEN** the release holds `flume-x86_64-linux.tar.gz` with its bytes' digest, and `flume-x86_64-linux.tar.gz.sha256` with another digest than its line's, and the version's proof
- **THEN** apply uploads `flume-x86_64-linux.tar.gz.sha256` alone

#### Scenario: A release that holds no checksum file

- **WHEN** the release of `v0.31.0` holds every named asset with its bytes' digest, the version's proof and no checksum file, and apply of `v0.31.0` runs
- **THEN** apply uploads each checksum file and no other asset

#### Scenario: A second apply

- **WHEN** apply of `v0.31.0` converges, and apply of `v0.31.0` runs again
- **THEN** the second apply uploads nothing, and the release's assets, text, title and mark are as the first left them

### Requirement: Each named file has its checksum file beside it

For each output that `files` names, apply SHALL attach to the release a
second asset, named for the output with `.sha256` after it, for a table
that sets `draft = true` too. It SHALL do so with no setting, and attach
no checksum file of any other asset
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A checksum file for each file

- **WHEN** the table names `files = ["cli-x86_64-linux.tar.gz", "cli-aarch64-darwin.tar.gz"]`, GitHub holds the version's tag and no release of it, and apply runs
- **THEN** the release holds those two assets, `cli-x86_64-linux.tar.gz.sha256` and `cli-aarch64-darwin.tar.gz.sha256`, the version's proof, and no other

#### Scenario: A draft release's checksum files

- **WHEN** the table sets `draft = true` and names `files = ["cli-x86_64-linux.tar.gz"]`, and apply runs
- **THEN** the draft holds `cli-x86_64-linux.tar.gz`, `cli-x86_64-linux.tar.gz.sha256` and the version's proof

#### Scenario: A release of notes alone has no checksum file

- **WHEN** the table names no `files`, and apply runs
- **THEN** the release holds no asset
