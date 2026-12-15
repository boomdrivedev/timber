# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A root left is bound with the host's store and ledger`
- TO: `### Requirement: A root left is bound with the host's store and keeper`

## MODIFIED Requirements

### Requirement: A missing or broken file is answered, never guessed

Where the host holds no bindings file, every command SHALL be bound to
the given profiles, as a file that names nothing is. A file that is not
well formed, names an unknown table or profile, or names more than one
profile for one seam, SHALL be answered unreadable naming the file, with
the parser's own words (58, 59, core.19), and SHALL offer, read or write
nothing: a file that is there is never guessed past.

#### Scenario: No file

- **WHEN** `timber verify <version>` runs on a host with no bindings file
- **THEN** it is bound to the given layout, the landing the repository is set up for over the given landing remote, the keeper of the drive's store and the host key verify-only, and no bindings file is written

#### Scenario: Two landings named

- **WHEN** the file's `[landing]` names both sluice and a branch
- **THEN** publish and verify exit 3 naming the file and the table

#### Scenario: Not well formed

- **WHEN** the file is not well formed TOML
- **THEN** publish and verify exit 3, printing the parser's words verbatim, and bind no given profile in its place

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

### Requirement: A table the file leaves out is bound to its given profile

Each of `[store]`, `[landing]` and `[signing]` the file names SHALL bind
what it names, exactly as written; each it leaves out SHALL bind its
given binding (118): the store the given layout (C.2); the signer the
given host key at `timber/host/signing.key` under that layout's data
directory (C.8).

#### Scenario: A registry and nothing else

- **WHEN** the file names `[store] registry` and no other table
- **THEN** publish writes into that registry, reads the landing the repository is set up for and signs with the given host key, and `timber follow`'s promotions are appended to the chains in the drive's store

#### Scenario: A key service and nothing else

- **WHEN** the file names `[signing] kms` and no other table
- **THEN** publish signs through that key and writes into the given layout, and no host key is made

#### Scenario: The data directory set

- **WHEN** `XDG_DATA_HOME` names a directory and the file names no `[store]` and no `[signing]`
- **THEN** the store is the layout at `timber/layout` under that directory, and a publish's given host key is `timber/host/signing.key` under it

#### Scenario: A promote with no ledger table

- **WHEN** the file names no `[ledger]` and `timber promote --signed` records a move a member signed, in a checkout whose one remote is `origin`
- **THEN** the move is appended to the channel's chain in the drive's store, and nothing is fetched from or pushed to `origin` for it

#### Scenario: A checkout with no remote and no ledger table

- **WHEN** the file names no `[ledger]` and `timber promote` runs in a checkout with no remote
- **THEN** the promotion is unreadable naming the landing's remote, since every event of the drive's store names its repository by it, and nothing is appended or pushed

#### Scenario: A written landing with no remote

- **WHEN** the file names `[landing] branch = {}` and no `[ledger]`, in a checkout whose remote is `origin`
- **THEN** the landing reads the repository's own branches, `origin` is not read, and the keeper answers each operation unreadable naming the landing's remote, which names no repository

#### Scenario: A written landing's remote carries the given ledger

- **WHEN** the file names a `[landing]` whose `remote` is `upstream`, and no `[ledger]`
- **THEN** each channel's chain is read from and appended to the drive's store, and no ref is fetched from or pushed to `upstream` or `origin` for it

### Requirement: Status's given layout is opened and never made

Where the host holds no bindings file, status SHALL be bound to the
given layout as the store, opened and never made, and a layout that is
not there SHALL be bound as a store whose every operation answers unreadable with the
opening's words. Status SHALL write nothing to bind the given bindings
(60).

#### Scenario: A clone with no remote and no layout

- **WHEN** status is bound on a host with no bindings file and no given layout, in a clone with no remote
- **THEN** the landing is the plain branch with no remote, the keeper answers each operation unreadable naming the landing's remote, and no file or directory is made

### Requirement: A root left is bound with the host's store and keeper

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
- **THEN** its keeper reads the chains of `acme/app` in the drive's store, and no ref under `refs/timber/ledger/` of the repository is read
