## ADDED Requirements

### Requirement: Cargo fetches a version from a sparse upstream

fetch SHALL read the upstream's `config.json` for its `dl` template, the
name's index file at its sparse path under the upstream, and the line of
the version for its `cksum`, and read the crate at the address the `dl`
template makes for the name and version; and SHALL answer its bytes,
that address and that `cksum`, with metadata naming `cargo`, the name
and the version (84, 4).

#### Scenario: A crate fetched

- **WHEN** fetch is asked for `serde` 1.0.200 of an upstream whose `config.json` names a `dl` template, and whose index file `se/rd/serde` holds a line of 1.0.200 with a `cksum`
- **THEN** the answer is the crate's bytes as served at the address the template makes, that address, that `cksum`, and metadata naming `cargo`, `serde` and 1.0.200

#### Scenario: A name the upstream does not index

- **WHEN** the upstream answers the name's index file with `404`
- **THEN** fetch is absent naming the name, the version and the upstream

#### Scenario: An index file naming no such version

- **WHEN** the name's index file holds no line of the version asked
- **THEN** fetch is absent naming the name, the version and the upstream, and no crate is read

### Requirement: Cargo builds crates.io's crates through the host's serving process

A consumer whose cargo configuration replaces `crates-io` with a source
at its served address, beside the registry `timber`, and whose
`Cargo.lock` pins crates of crates.io, SHALL build with
`cargo build --locked` once `timber sync` has fetched and held them,
each read from the host's serving process, its lockfile unchanged and
naming crates.io's source (49, 114, 137).

#### Scenario: A crates.io crate through the pull-through cache

- **WHEN** a consumer whose `Cargo.lock` pins a crate of crates.io, and whose cargo configuration replaces `crates-io` with the served address, syncs on a host whose `[cache.cargo]` names a sparse upstream the test serves, and runs `cargo build --locked` with no other registry reachable
- **THEN** sync answers the crate fetched and held, the build succeeds reading it from the host's serving process, and the `Cargo.lock` is as it was, the crate's source still crates.io's with its checksum
