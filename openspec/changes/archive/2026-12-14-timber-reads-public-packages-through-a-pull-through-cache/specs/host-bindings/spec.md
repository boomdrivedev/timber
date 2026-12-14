## MODIFIED Requirements

### Requirement: Only publish makes the layout

publish and push SHALL make the layout the host binds, the one the file
names or the given one, when its path is missing or an empty directory,
and write into it thereafter; push SHALL need no `[signing]`, since it
signs nothing. verify, status, sync and rebuild SHALL never make a
layout, and only sync's binding writes into one, what a fetch keeps (60,
core.32): verify over a layout that is not there SHALL answer unreadable
with the operating system's words.

#### Scenario: The first publish on a laptop

- **WHEN** the file names a layout path that does not exist and a landed revision is published
- **THEN** the layout is made there and holds the version's artifacts and index

#### Scenario: The first publish into the given layout

- **WHEN** the host has no bindings file and no given layout yet, and a landed revision is published
- **THEN** the layout is made at the given path, with its parent directories, and holds the version's artifacts and index

#### Scenario: verify over no layout

- **WHEN** verify runs while the layout path the file names does not exist
- **THEN** it exits 3 naming the layout, and no directory is made

#### Scenario: verify over no given layout

- **WHEN** verify runs on a host with no bindings file and no given layout yet
- **THEN** it exits 3 naming the given layout's path, and no directory is made

#### Scenario: The first push on a landing host

- **WHEN** the file names a layout path that does not exist and no `[signing]`, and a landed revision is pushed
- **THEN** the layout is made there and holds the landing's cache entries

#### Scenario: rebuild over no layout

- **WHEN** rebuild runs while the layout path the file names does not exist
- **THEN** it exits 3 naming the layout, and no directory is made

#### Scenario: A fetch into no layout

- **WHEN** sync must fetch a public package on a host whose file names `[cache.npm]` and a layout path that does not exist
- **THEN** the pin is answered unreadable naming the layout, and no directory is made

## ADDED Requirements

### Requirement: The file names an upstream for each ecosystem the pull-through cache serves

The file SHALL name the upstream of each ecosystem the pull-through
cache serves in a table of its own, `[cache.npm]` and `[cache.cargo]`,
each holding `upstream` alone: npm's an `https://` or `http://` address
of an npm registry, Cargo's a `sparse+https://` or `sparse+http://`
address of a sparse index ending in `/`
(`timber-reads-public-packages-through-a-pull-through-cache`).

#### Scenario: Two upstreams named

- **WHEN** the file names `[cache.npm]` with `upstream = "https://registry.npmjs.org"` and `[cache.cargo]` with `upstream = "sparse+https://index.crates.io/"`
- **THEN** sync's binding carries both upstreams, each for its ecosystem, as written

### Requirement: A `[cache]` table outside its form is unreadable

A `[cache]` that is no table of tables, a table under it naming an
ecosystem other than `npm` or `cargo`, a key other than `upstream`, or an
`upstream` outside its ecosystem's form SHALL make the file unreadable
naming the file and the table, as a broken file is, binding no given in
its place (58, 59, `a-bindings-table-left-out-is-bound-to-its-given`).

#### Scenario: An ecosystem the pull-through cache does not serve

- **WHEN** the file names `[cache.pypi]` with an upstream
- **THEN** every command answers unreadable naming the file and `[cache.pypi]`, saying the pull-through cache serves `npm` and `cargo`, and nothing is read or written

#### Scenario: A Cargo upstream that is no sparse index

- **WHEN** the file's `[cache.cargo]` names `upstream = "https://github.com/rust-lang/crates.io-index"`
- **THEN** every command answers unreadable naming the file and `[cache.cargo]`, saying its upstream is a `sparse+` address ending in `/`

#### Scenario: A credential beside the upstream

- **WHEN** the file's `[cache.npm]` names `token` beside `upstream`
- **THEN** every command answers unreadable naming the file and `[cache.npm]`, and nothing is read or written

### Requirement: A `[cache]` the file leaves out binds no upstream

An ecosystem the file names no `[cache.<ecosystem>]` for, and every
ecosystem on a host with no file, SHALL be bound to no upstream, so the
host fetches nothing of it and reaches no registry of its own accord
(118, `a-bindings-table-left-out-is-bound-to-its-given`).

#### Scenario: No file

- **WHEN** sync runs on a host with no bindings file, in a checkout whose lockfile pins a package the registry does not hold
- **THEN** sync's binding carries no upstream, and nothing is fetched

#### Scenario: One ecosystem named

- **WHEN** the file names `[cache.npm]` alone
- **THEN** sync's binding carries npm's upstream, and none for Cargo

### Requirement: Sync and a served miss alone carry the upstreams and sign a fetch

The binding SHALL carry the upstreams to sync, and to the host's serving
process's render on a miss, alone, each with the signer `[signing]`
names bound to sign a fetch claim; every other command SHALL read the
`[cache]` tables only to answer the file unreadable where one is broken
(118, 60).

#### Scenario: Upstreams carried to sync alone

- **WHEN** the file names `[signing]` for `box` and `[cache.npm]`, and verify, status and sync are bound
- **THEN** sync's binding carries npm's upstream and `box` to sign a fetch, and verify's and status's carry no upstream

#### Scenario: Upstreams and no signer

- **WHEN** the file names `[cache.npm]` and no `[signing]`, and sync is bound
- **THEN** the binding carries npm's upstream and no signer that signs, and no given host key is read or made
