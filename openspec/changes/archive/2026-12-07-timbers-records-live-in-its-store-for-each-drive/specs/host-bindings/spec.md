## MODIFIED Requirements

### Requirement: The targets are not the host's file's to name

A `[targets]` table, or any table naming a target, SHALL be unreadable
naming it, since the targets are the repository's to bind (92).

#### Scenario: A table naming a target profile

- **WHEN** the bindings file holds a table naming the target profile `nix_cache`
- **THEN** every command bound by the file answers unreadable naming that table

#### Scenario: Targets named in the host's file

- **WHEN** the bindings file holds a `[targets]` table
- **THEN** every command bound by the file answers unreadable naming `[targets]`, since the targets are the repository's to bind

### Requirement: A host with no bindings file is bound to the given profiles

A host with no bindings file SHALL be bound, for every command that
reads one, status among them, as if its file were empty: the store, the
landing, the signer and what tells the gate each bound to its given
binding, the keeper to timber's store for the command's drive, and
nothing answered absent for the file or any table of it (118). A host
where neither `XDG_CONFIG_HOME` nor `HOME` is set SHALL still answer
absent naming both, since no given path can be placed.

#### Scenario: Publish with nothing written

- **WHEN** `timber publish <revision>` runs on a host with no bindings file, in a repository whose branch has landed the revision
- **THEN** the version is offered into the given layout, signed by the given host key, the publish recorded in `timber_local` names the store as `layout <path>` with the given layout's full path, and the same run tells the host's own gate of the version, the gate signing as the host's name

#### Scenario: Status with nothing written

- **WHEN** `timber status` runs on a host with no bindings file
- **THEN** it reads the landing the repository is set up for, over the given landing remote, and each channel's chain from the drive's store, and makes no layout and no key

#### Scenario: Two machines of one repository with nothing written

- **WHEN** one checkout on a host with no bindings file publishes a version its policy accepts as one host, and a second checkout of the same repository on that host, which never published, runs `timber status`
- **THEN** the second checkout shows `beta` at the version the first moved it to, with the same chain

#### Scenario: An empty file

- **WHEN** the bindings file is there and holds nothing
- **THEN** every command is bound exactly as on a host with no file

#### Scenario: No home and no configuration directory

- **WHEN** neither `XDG_CONFIG_HOME` nor `HOME` is set
- **THEN** publish answers absent naming both variables, and nothing is read or written

### Requirement: A table the file leaves out is bound to its given profile

Each of `[store]`, `[landing]`, `[signing]` and `[gate]` the file names
SHALL bind what it names, exactly as written; each it leaves out SHALL
bind its given binding (118): the store the given layout (C.2); the
signer the given host key at `timber/host/signing.key` under that
layout's data directory (C.8); the gate told by the host's own publish
(130).

#### Scenario: A registry and nothing else

- **WHEN** the file names `[store] registry` and no other table
- **THEN** publish writes into that registry, reads the landing the repository is set up for, signs with the given host key, tells the host's own gate, and the gate's promotions are appended to the chains in the drive's store

#### Scenario: A key service and nothing else

- **WHEN** the file names `[signing] kms` and no other table
- **THEN** publish signs through that key and writes into the given layout, and no host key is made

#### Scenario: The data directory set

- **WHEN** `XDG_DATA_HOME` names a directory and the file names no `[store]` and no `[signing]`
- **THEN** the store is the layout at `timber/layout` under that directory, and a publish's given host key is `timber/host/signing.key` under it

#### Scenario: A promote with no ledger table

- **WHEN** the file names no `[ledger]` and `timber promote` runs in a checkout whose one remote is `origin`
- **THEN** the promotion is appended to the channel's chain in the drive's store, and nothing is fetched from or pushed to `origin` for it

#### Scenario: A checkout with no remote and no ledger table

- **WHEN** the file names no `[ledger]` and `timber promote` runs in a checkout with no remote
- **THEN** the promotion is unreadable naming the landing's remote, since every event of the drive's store names its repository by it, and nothing is appended or pushed

#### Scenario: A written landing with no remote

- **WHEN** the file names `[landing] branch = {}` and no `[ledger]`, in a checkout whose remote is `origin`
- **THEN** the landing reads the repository's own branches, `origin` is not read, and the keeper answers each operation unreadable naming the landing's remote, which names no repository

#### Scenario: A written landing's remote carries the given ledger

- **WHEN** the file names a `[landing]` whose `remote` is `upstream`, and no `[ledger]`
- **THEN** each channel's chain is read from and appended to the drive's store, and no ref is fetched from or pushed to `upstream` or `origin` for it

### Requirement: Status is bound with nothing written

Where the host holds no bindings file, status SHALL be bound as 118
binds such a host, of what status asks: the landing, sluice where the
repository's own tree holds `.config/sluice.toml` and the plain branch
otherwise, with the remote `origin` where the repository has one and no
remote where it has none; the keeper to timber's store for the drive;
the policy from the repository; the given layout as the store; and the
signer profiles verify-only, reaching no service (60, 92, 118, C.5,
C.6).

#### Scenario: A clone with no bindings file

- **WHEN** status is bound on a host with no bindings file, in a clone with a remote `origin`
- **THEN** the landing is the plain branch read from `origin`, the keeper the drive's store, and no layout or key is made

#### Scenario: A repository set up for sluice

- **WHEN** the repository's tree holds `.config/sluice.toml` and the host has no bindings file
- **THEN** status's landing is sluice's

#### Scenario: A host that never published

- **WHEN** status is bound on a host with no bindings file whose given layout is not there
- **THEN** the binding is made, the store answers every operation unreadable naming the layout, and no layout is made

### Requirement: A laptop with nothing written publishes and moves beta

The built binary, on a host with no bindings file, SHALL publish a
landed revision into the given layout with a host key it makes. Once
the policy lists the key's `signing.key.pub` line for provenance only and
writes no channel, a later landing's publish SHALL be accepted as one
host and move the given `beta` through the drive's store in the same
run, and verify SHALL count its provenance (S1, 80, 95, 108, 118,
C.10).

#### Scenario: The first publish on a fresh laptop

- **WHEN** a host with a home and no bindings file, no layout and no key publishes a revision sluice landed, in a repository whose policy does not yet list the host
- **THEN** the given layout and the key are made, the answer names the version and its index, each provenance is signed as the host's name, and the gate's answer beside it says the version is not accepted, naming why

#### Scenario: beta moves on the next landing

- **WHEN** the repository's policy then lists the host's name with the line `signing.key.pub` holds, for provenance only, names no other signer and writes no channel, a later revision that changes the component lands, and the built binary runs `timber publish` on the same host
- **THEN** the same run accepts that version, the acceptance saying one host offered and accepted, `beta`'s chain in `timber_local` holds one promotion to its index, no ref under `refs/timber/ledger/` is written, and the exit code is 0

#### Scenario: Verify after listing the made key

- **WHEN** the built binary then runs `timber verify <that version> --json` on the same host
- **THEN** every provenance is made by the host's name and counts under the acceptance policy, read at that version's revision

### Requirement: A root left is bound with the host's store and ledger

Asked for a root the repository left, a binding to a registry SHALL
bind a registry store for it under the same registry and root, reading
past a mark naming the bound repository, and the keeper of the drive's
store for the root left's repository, whose chains are its own apart
from the bound root's (61, 62).

#### Scenario: A root left with the store ledger

- **WHEN** a host binds the root left `acme/app` while bound to `acme/site`
- **THEN** its store reads `<root>/acme/app`, and its keeper reads the chains of `acme/app` in the drive's store, leaving `acme/site`'s as they were

#### Scenario: A root left with the git ref ledger

- **WHEN** a host whose file names no `[ledger]` binds the root left `acme/app`
- **THEN** its keeper reads the chains of `acme/app` in the drive's store, and no ledger ref of the repository is read

### Requirement: Status needs only what it asks

Where the host's bindings file is there, status SHALL be bound to its
`[landing]`, its `[store]` or the given layout, opened and never made,
and the keeper of the drive's store; it SHALL need no `[signing]` (60,
118).

#### Scenario: A file naming a landing and no ledger

- **WHEN** status is bound by a file naming a `[landing]` whose remote names the repository, and no `[store]` or `[signing]`
- **THEN** the binding is made, and each channel's chain is read from the drive's store

#### Scenario: A store that cannot be opened

- **WHEN** status is bound by a file whose `[store]` names a layout that is not there
- **THEN** the binding is made, the channels are read from the drive's store, and the store answers every operation unreadable naming the layout

## REMOVED Requirements

### Requirement: The file names the ledger

**Reason**: No git ref and no store attachment holds a chain; the keeper is timber's store for the drive, which the file does not bind (timbers-records-are-events-of-its-store-for-each-drive).
**Migration**: Remove `[ledger]` from the host's bindings file; a file that names it is unreadable naming it. `timber rebuild` writes the chains the store holds into the drive's store.

### Requirement: A file with no ledger table binds the git ref on the landing's remote

**Reason**: No git ref holds a chain.
**Migration**: The keeper is timber's store for the command's drive on every host.

## ADDED Requirements

### Requirement: A ledger table is unreadable

A `[ledger]` table SHALL be unreadable naming it, saying that each
chain is kept in timber's store for the drive, and every command bound
by the file SHALL answer so before anything it binds is read or written.
Status SHALL still answer its record's part and the store's sync from
the drive's store, as it does for any file it cannot read
(every-record-is-readable-with-no-timber-process-running).

#### Scenario: A file that still names a git ref ledger

- **WHEN** the bindings file names `[ledger] git_ref = { remote = "origin" }`
- **THEN** every command bound by the file answers unreadable naming `[ledger]`, and no ref, remote or bound store is read or written

#### Scenario: Status with a ledger table

- **WHEN** the bindings file names `[ledger]` and `timber status` runs
- **THEN** its channels' part is unreadable naming `[ledger]`, and its record's part and the store's sync are answered from the drive's store
