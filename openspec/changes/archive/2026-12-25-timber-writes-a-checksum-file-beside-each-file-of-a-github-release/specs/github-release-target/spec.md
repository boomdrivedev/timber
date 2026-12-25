# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Apply attaches each asset the release does not hold

apply SHALL upload each named output's bytes under the output's name,
and its checksum file, where the release holds no uploaded asset of that
name with the bytes' digest, replacing one of that name, and SHALL
upload none it holds so (C.12). No asset SHALL be removed, so one the
version does not name stays as it is.

#### Scenario: Assets held already

- **WHEN** the release of `v0.31.0` holds every named asset and each one's checksum file with its bytes' digest
- **THEN** apply uploads nothing

#### Scenario: An asset of other bytes

- **WHEN** the release holds `flume-x86_64-linux.tar.gz` with another digest than the version's bytes
- **THEN** apply uploads the version's bytes under that name in its place, and removes no other asset

#### Scenario: A checksum file of other bytes

- **WHEN** the release holds `flume-x86_64-linux.tar.gz` with its bytes' digest, and `flume-x86_64-linux.tar.gz.sha256` with another digest than its line's
- **THEN** apply uploads `flume-x86_64-linux.tar.gz.sha256` alone

#### Scenario: A release made before checksum files

- **WHEN** the release of `v0.31.0` holds every named asset with its bytes' digest and no checksum file, and apply of `v0.31.0` runs
- **THEN** apply uploads each checksum file and no other asset

#### Scenario: A second apply

- **WHEN** apply of `v0.31.0` converges, and apply of `v0.31.0` runs again
- **THEN** the second apply uploads nothing, and the release's assets, text, title and mark are as the first left them
