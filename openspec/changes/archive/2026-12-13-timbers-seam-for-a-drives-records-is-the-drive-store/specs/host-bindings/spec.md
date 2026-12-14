## RENAMED Requirements

- FROM: `### Requirement: A root left is bound with the host's store and keeper`
- TO: `### Requirement: A root left is bound with the host's store and drive store`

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
- **THEN** it is bound to the given layout, the landing the repository is set up for over the given landing remote, the drive store of the drive's store and the host key verify-only, and no bindings file is written

#### Scenario: Two landings named

- **WHEN** the file's `[landing]` names both sluice and a branch
- **THEN** publish and verify exit 3 naming the file and the table

#### Scenario: Not well formed

- **WHEN** the file is not well formed TOML
- **THEN** publish and verify exit 3, printing the parser's words verbatim, and bind no given profile in its place

### Requirement: Status is bound with nothing written

Where the host holds no bindings file, status SHALL be bound as 118
binds such a host, of what status asks: the landing, sluice where the
repository's own tree holds `.config/sluice.toml` and the plain branch
otherwise, with the remote `origin` where the repository has one and no
remote where it has none; the drive store to timber's store for the drive;
the policy from the repository; the given layout as the store; and the
signer profiles verify-only, reaching no service (60, 92, 118, C.5,
C.6).

#### Scenario: A clone with no bindings file

- **WHEN** status is bound on a host with no bindings file, in a clone with a remote `origin`
- **THEN** the landing is the plain branch read from `origin`, the drive store the drive's store, and no layout or key is made

#### Scenario: A repository set up for sluice

- **WHEN** the repository's tree holds `.config/sluice.toml` and the host has no bindings file
- **THEN** status's landing is sluice's

#### Scenario: A host that never published

- **WHEN** status is bound on a host with no bindings file whose given layout is not there
- **THEN** the binding is made, the store answers every operation unreadable naming the layout, and no layout is made

### Requirement: Status needs only what it asks

Where the host's bindings file is there, status SHALL be bound to its
`[landing]`, its `[store]` or the given layout, opened and never made,
and the drive store of the drive's store; it SHALL need no `[signing]` (60,
118).

#### Scenario: A file naming a landing and no ledger

- **WHEN** status is bound by a file naming a `[landing]` whose remote names the repository, and no `[store]` or `[signing]`
- **THEN** the binding is made, and each channel's chain is read from the drive's store

#### Scenario: A store that cannot be opened

- **WHEN** status is bound by a file whose `[store]` names a layout that is not there
- **THEN** the binding is made, the channels are read from the drive's store, and the store answers every operation unreadable naming the layout

### Requirement: A host with no bindings file is bound to the given profiles

A host with no bindings file SHALL be bound, for every command that
reads one, status among them, as if its file were empty: the store, the
landing and the signer each bound to its given binding, the drive store to
timber's store for the command's drive, and nothing answered absent for
the file or any table of it (118). A host where neither
`XDG_CONFIG_HOME` nor `HOME` is set SHALL still answer absent naming
both, since no given path can be placed.

#### Scenario: Publish with nothing written

- **WHEN** `timber publish <revision>` runs on a host with no bindings file, in a repository whose branch has landed the revision
- **THEN** the version is offered into the given layout, signed by the given host key, the publish recorded in `timber_local` names the store as `layout <path>` with the given layout's full path, and no channel moves

#### Scenario: Status with nothing written

- **WHEN** `timber status` runs on a host with no bindings file
- **THEN** it reads the landing the repository is set up for, over the given landing remote, and each channel's chain from the drive's store, and makes no layout and no key

#### Scenario: Two machines of one repository with nothing written

- **WHEN** one checkout on a host with no bindings file publishes a version and moves `beta` to it with `timber follow`, and a second checkout of the same repository on that host, which never published, runs `timber status`
- **THEN** the second checkout shows `beta` at the version the first moved it to, with the same chain

#### Scenario: An empty file

- **WHEN** the bindings file is there and holds nothing
- **THEN** every command is bound exactly as on a host with no file

#### Scenario: No home and no configuration directory

- **WHEN** neither `XDG_CONFIG_HOME` nor `HOME` is set
- **THEN** publish answers absent naming both variables, and nothing is read or written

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
- **THEN** the landing reads the repository's own branches, `origin` is not read, and the drive store answers each operation unreadable naming the landing's remote, which names no repository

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
- **THEN** the landing is the plain branch with no remote, the drive store answers each operation unreadable naming the landing's remote, and no file or directory is made

### Requirement: A root left is bound with the host's store and drive store

Asked for a root the repository left, a binding to a registry SHALL
bind a registry store for it under the same registry and root, reading
past a mark naming the bound repository, and the drive store of the drive's
store for the root left's repository, whose chains are its own apart
from the bound root's (61, 62).

#### Scenario: A root left with the store ledger

- **WHEN** a host binds the root left `acme/app` while bound to `acme/site`
- **THEN** its store reads `<root>/acme/app`, and its drive store reads the chains of `acme/app` in the drive's store, leaving `acme/site`'s as they were

#### Scenario: A root left with the git ref ledger

- **WHEN** a host whose file names no `[ledger]` binds the root left `acme/app`
- **THEN** its drive store reads the chains of `acme/app` in the drive's store, and no ref under `refs/timber/ledger/` of the repository is read

### Requirement: Prune binds the landing, the policy and the store's cache alone

The binding for prune SHALL hold the landing and the policy as the file
names them or as given, and the store bound for the build profile's
cache repository as a push's is, a layout opened and never made. The
drive store, the signers, the projections and the targets SHALL each be
absent naming the binding, and no signer reached (145, 135).

#### Scenario: A registry's binding for prune

- **WHEN** a host whose file names a registry is bound for prune
- **THEN** the store lists the cache repository of the bound build profile and asks nothing of the repository's own

#### Scenario: A host with no layout

- **WHEN** a host whose given store is a layout that does not exist is bound for prune
- **THEN** no layout is made, and the store's answers say the layout is not there

### Requirement: `timber follow` binds the host's signer to sign each move

`timber follow` SHALL be bound by the landing and the policy as the file
names them or as given, the store opened and never made, the drive store of
the drive's store, and the host's signer to sign each move, the one
`[signing]` names or else the given host key, every other signer
profile verify-only (118, C.8,
a-channel-move-is-signed-by-whoever-makes-it). Where the binding holds
no signer, follow SHALL answer absent naming `[signing]` before
anything is read.

#### Scenario: A host with no bindings file follows a publish

- **WHEN** `timber follow <version>` runs on a host with no bindings file, `beta` following each publish, the policy letting the host's name claim a promotion, and the version's artifacts carrying the provenance the given host key made in no CI job's run
- **THEN** the given host key is bound to sign `beta`'s move as the host's name, no layout is made, and the move is refused naming the first artifact's build record, since only a promoter's provenance made in a run on the governed branch counts, and nothing is appended to `beta`'s chain

#### Scenario: A key service signs the moves

- **WHEN** the file's `[signing]` names `kms` with a key ARN, and `timber follow` moves a channel
- **THEN** the promotion is signed as that ARN through the key service signer, and the host key is bound verify-only

#### Scenario: No signer bound

- **WHEN** `timber follow` runs with a binding that holds no signer
- **THEN** it answers absent naming `[signing]`, and nothing is read, signed or appended

### Requirement: Promote binds no signer to sign

`timber promote`, asked or recording a signed move, SHALL bind no
signer to sign: every signer profile verify-only, `[signing]` and the
given host key neither read nor made for it, beside the landing, the
policy, the store opened and never made, and the drive store of the drive's
store (`only-the-gate-accepts-or-promotes`).

#### Scenario: A host with no bindings file records a member's move

- **WHEN** `timber promote --signed` runs on a host with no bindings file, given a move a member signed
- **THEN** it is appended to the chain in the drive's store, no host key is read or made, and no layout is made
