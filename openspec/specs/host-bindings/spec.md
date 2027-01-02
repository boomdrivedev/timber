# host-bindings Specification

## Purpose
The operator's bindings for a host: one file beside the landing's own
that names the store, the landing and the signer, and the binding
`timber publish` and `timber verify` are bound to from it, so a
person on a laptop publishes with the installed binary and a second
machine verifies what it published.

## Requirements

### Requirement: The host's bindings are one file beside the landing's own

The operator's bindings for a host SHALL be kept in one TOML file at
`$XDG_CONFIG_HOME/timber/config.toml`, or `~/.config/timber/config.toml`
where that variable is unset or empty, beside sluice's own
`config.toml` under the same directory and in the same form, readable
with a file reader and with no timber process running (118, 62).

#### Scenario: The file beside sluice's

- **WHEN** `XDG_CONFIG_HOME` names a directory holding `sluice/config.toml` and `timber/config.toml`
- **THEN** `timber publish` binds the seams the second names, and both are TOML files a plain file reader opens

#### Scenario: No variable set

- **WHEN** `XDG_CONFIG_HOME` is unset and `~/.config/timber/config.toml` names a layout, a landing and a signer
- **THEN** `timber verify` is bound to what that file names

### Requirement: The file names the store, the landing and the signer

The file SHALL bind the store, the landing and the signer for the host,
and nothing the repository's authors bind (92): `[store]` naming, for
a drive of no account, a layout by its path (C.2) or a registry by its
host and root, `<host>/<root>` (C.1); `[landing]` naming sluice or a plain branch,
each with an optional remote (C.5, C.6); and `[signing]` naming the
signer, as "`[signing]` names a host key or a key service's key" says.
A path SHALL be absolute or begin with `~/`.

#### Scenario: A layout, sluice and a host key

- **WHEN** the file names `[store] layout`, `[landing] sluice` with remote `origin`, and `[signing]` with a signer and a key path beginning `~/`
- **THEN** publish writes into that layout, reads sluice's records from `origin`, and signs as that signer with the key under the home directory

#### Scenario: A key in a key service

- **WHEN** the file's `[signing]` names `kms` with a KMS key ARN and nothing else
- **THEN** publish signs as that ARN through the key service signer, and the file names no credential

#### Scenario: A key service key beside a host key

- **WHEN** the file's `[signing]` names `kms` together with `signer` or `key`
- **THEN** publish and verify answer unreadable, naming the file and `[signing]`, and saying a key service signer's name is its key's and the table names `kms` alone

#### Scenario: A registry

- **WHEN** the file names `[store] registry` with a host and a root such as `localhost:5000/timber`
- **THEN** publish writes under that root and verify reads from under it, neither makes a repository, and the file names no credential

#### Scenario: A registry named by something that is not a repository

- **WHEN** `[store] registry` names a value that is not a registry host followed by a root's path
- **THEN** publish and verify answer unreadable, naming the file, `[store] registry` and the value, and nothing is read or written

#### Scenario: A plain branch

- **WHEN** the file names `[landing] branch`
- **THEN** a revision is landed when the branch's history holds it, and publish attaches no verdicts (78, C.6)

#### Scenario: A relative path

- **WHEN** the file names a layout or a key by a path that is neither absolute nor begins with `~/`
- **THEN** publish and verify answer unreadable, naming the file and the key, and nothing is read or written

#### Scenario: A store named for an account's drive

- **WHEN** the file names `[store] registry = "localhost:5000/other"`, and publish runs in a GitHub Actions job for the drive `d1`, whose trade answer names `localhost:5000/acme/shop`
- **THEN** publish writes under `localhost:5000/acme/shop`, and nothing under `localhost:5000/other`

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

### Requirement: The repository binds the build and the projections

The binding SHALL take the build, the projections and the targets from
the repository, not the host (92): moon is bound as the build, its tasks
named per output in the policy file at the landed revision (C.3), and
the file and image projections are bound by their ecosystem names, the
policy file naming each output's (C.10, C.11). The policy seam SHALL be
bound to the policy file at the landed revision (C.10).

#### Scenario: The bindings file names no build

- **WHEN** the bindings file names a store, a landing and a signer and nothing else
- **THEN** publish asks moon to ensure the outputs the policy file declares where the landing carries no verdicts and the policy lists no signer of results, and to restore them from their entries where it carries verdicts, and packs each with the projection the policy file names for it

#### Scenario: A build named in the host's file

- **WHEN** the bindings file holds a `[build]` table
- **THEN** publish and verify answer unreadable naming the table, since the build is the repository's to bind

#### Scenario: The targets are the repository's

- **WHEN** the bindings file names a store, a landing and a signer and nothing else, and `timber apply` runs
- **THEN** the binding holds the target `nix_cache`, reading through a store binding of its own that is not made

### Requirement: Only publish makes the layout

publish and push SHALL make the layout the host binds, the one the file
names or the given one, when its path is missing or an empty directory,
and write into it thereafter; push SHALL need no `[signing]`, since it
signs nothing. verify, status, sync and rebuild SHALL never make a
layout, and only sync's binding writes into one, what a fetch keeps (60,
core.32).

#### Scenario: The first publish on a laptop

- **WHEN** the file names a layout path that does not exist and a landed revision is published
- **THEN** the layout is made there and holds the version's artifacts and index

#### Scenario: The first publish into the given layout

- **WHEN** the host has no bindings file and no given layout yet, and a landed revision is published
- **THEN** the layout is made at the given path, with its parent directories, and holds the version's artifacts and index

#### Scenario: verify over no layout

- **WHEN** verify runs for a version that no record names, while the layout path the file names does not exist
- **THEN** it exits 4 naming the version's name and the layout, and no directory is made

#### Scenario: verify over no given layout

- **WHEN** verify runs for a version that no record names, on a host with no bindings file and no given layout yet
- **THEN** it exits 4 naming the version's name and the given layout's path, and no directory is made

#### Scenario: The first push on a landing host

- **WHEN** the file names a layout path that does not exist and no `[signing]`, and a landed revision is pushed
- **THEN** the layout is made there and holds the landing's cache entries

#### Scenario: rebuild over no layout

- **WHEN** rebuild runs while the layout path the file names does not exist
- **THEN** it exits 3 naming the layout, and no directory is made

#### Scenario: A fetch into no layout

- **WHEN** sync must fetch a public package on a host whose file names `[cache.npm]` and a layout path that does not exist
- **THEN** the pin is answered unreadable naming the layout, and no directory is made

### Requirement: A layout that nobody has made holds nothing

Where nothing is at the path of the layout that the host binds, or an empty
directory, each read of it SHALL answer as a layout that holds nothing does,
and each write by a command that makes none SHALL be unreadable
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`). Anything else
there that is no layout SHALL be unreadable, and so SHALL a layout that is gone
where a version's record names it. A rebuild SHALL be unreadable over either,
since it writes the record from the store.

#### Scenario: The first apply

- **WHEN** nothing was ever published on a host, `preview` follows `alpha/*`, and `timber apply preview` runs
- **THEN** it exits 4 naming `alpha/*`, and no directory is made

#### Scenario: A layout that is there and broken

- **WHEN** the layout's `oci-layout` is not JSON, or its path is a link to a directory that is gone, and a command reads it
- **THEN** it is unreadable naming the layout

#### Scenario: A layout that a record names is gone

- **WHEN** a version was published to the layout that the host binds, the layout is removed, and the version is read
- **THEN** it is unreadable naming the layout

### Requirement: A laptop publishes a sluice landing from the installed binary

The built binary, bound by a bindings file naming a layout, sluice and a
host key, SHALL play S1 and S2 against a repository whose landings
sluice makes and whose builds moon runs, declaring two outputs, one
packed as a file and one as an image (S1, S2, 14 to 20).

#### Scenario: S1 from the binary

- **WHEN** sluice lands a revision and the built binary runs `timber publish <revision> --json`
- **THEN** the answer names the version the history derives, the index's digest, both artifacts' digests and ecosystem names, the provenance on each signed by the host's key and sluice's verdicts carried in it; the layout holds no name but the version's, so no channel moved

#### Scenario: S2 from the binary

- **WHEN** the built binary publishes the same revision again
- **THEN** it answers the same index, and no file of the layout and no file of the host's record changed

### Requirement: A second machine verifies a copied layout

A machine that never published, holding a clone of the repository, a
copy of the layout and a bindings file naming the copy and a landing
but no key, SHALL verify a version published elsewhere: each provenance
told as made by the publishing host's listed key, and counted where the
policy lets that signer claim it (80, 9, 61).

#### Scenario: verify from a copy

- **WHEN** the layout is copied to another directory, the repository cloned beside it, and the built binary runs `timber verify <version> --json` there under a bindings file naming the copy, sluice with the clone's remote, and no `[signing]` table
- **THEN** every provenance on the index's artifacts is made by the publishing host and counts under an acceptance policy requiring provenance from it, and each of sluice's verdicts is reported as carried in the provenance that holds it

### Requirement: The host trusts its own signer

For reading, the host SHALL trust its own signer, the one `[signing]`
names, verified by what its profile verifies it by: a host key by its
key's public half, the file beside the key that ssh-keygen names
`<key>.pub`, read when sync binds and never the key itself; a key in a
key service by its key ARN, which is its name. So a host consumes what
it published itself (118, C.10).

#### Scenario: The host's own signer trusted

- **WHEN** the file names `[signing]` for the signer `laptop` with a key whose public half lies beside it, and `[trust.gate]`
- **THEN** a sync's binding trusts `laptop`, verified by that public half, then `gate`, neither with a claim of its own, and the key itself was not read

#### Scenario: A key service's own signer trusted

- **WHEN** the file names `[signing] kms` with a key ARN and no `[trust]`
- **THEN** a sync's binding trusts that ARN's signer, verified by the ARN, with no claim of its own, and nothing is read or reached

#### Scenario: No trust named

- **WHEN** the file names `[store]`, `[landing]` and `[signing]` and no `[trust]`
- **THEN** a sync's binding trusts the host's own signer alone, and publish and verify answer as before

#### Scenario: Neither signing nor trust named

- **WHEN** the file names `[store]` and `[landing]`, no `[signing]` and no `[trust]`
- **THEN** a sync's binding trusts no signer

### Requirement: The file names the other signers the host trusts

The file SHALL name the other signers the host trusts, one
`[trust.<signer>]` table each, holding exactly one key whose string
value is the text the signer's profile verifies it by, in the policy
file's `[signers]` form and with no `kinds` or `checks` (section 2,
118, C.10), and never a credential (64, core.21). No trusted signer
SHALL carry a claim of its own to make: its reader allows it the one
claim it reads through it (C.10).

#### Scenario: A signer trusted

- **WHEN** the file names `[trust.gate]` with `ssh = "ssh-ed25519 AAAA… gate@box"`
- **THEN** the binding trusts `gate`, verified by that key, with no claim of its own

### Requirement: A broken trust table is unreadable
A trust table naming no key, two keys, or a value that is not a string
SHALL be unreadable naming the file and the table; a public half beside
the `[signing]` key that is missing or holds no OpenSSH public key line
SHALL be unreadable naming its file, in the operating system's or the
parser's words; and sync SHALL then read and write nothing (58, 59,
core.19).

#### Scenario: A trust table with two keys

- **WHEN** `[trust.gate]` names both `ssh` and `kms`
- **THEN** sync answers unreadable naming the file and `[trust.gate]`, and nothing is read or written

#### Scenario: No public half beside the signing key

- **WHEN** `[signing]` names a key with no `<key>.pub` beside it, and sync runs
- **THEN** sync answers unreadable naming the public half's file, and nothing is read or written

### Requirement: Every host binds every signer profile for verify

The binding SHALL bind every signer profile on every host: the one
`[signing]` names first, signing as its signer, and the others
verify-only, the profile of a person's key last, so a claim made by any kind of
signer is told on any host whatever it signs with (80, 92). A host whose
file names no `[signing]` SHALL bind the given host key first, signing
as the host's name, for publish and follow, and every profile
verify-only for every other command.

#### Scenario: A host key host

- **WHEN** a host whose `[signing]` names a host key is bound for verify
- **THEN** the signers bound are the host key, signing as its signer, then the key service signer, the workflow identity signer and the profile of a person's key, each verify-only

#### Scenario: A key service host

- **WHEN** a host whose `[signing]` names a KMS key ARN is bound for publish
- **THEN** the binding's signer is that ARN, and the signers bound are the key service signer bound to that key, then the host key, the workflow identity signer and the profile of a person's key, each verify-only

#### Scenario: A CI job's host

- **WHEN** a host whose `[signing]` names the signer `main` and a workflow identity is bound for follow
- **THEN** the binding's signer is `main`, and the signers bound are the workflow identity signer, signing as `main`, then the host key, the key service signer and the profile of a person's key, each verify-only

#### Scenario: A host that names no signer, publishing

- **WHEN** a host whose file names no `[signing]` is bound for publish
- **THEN** the binding's signer is the host's name, and the signers bound are the given host key, signing as it, then the key service signer, the workflow identity signer and the profile of a person's key, each verify-only, and no key is read or made in binding them

#### Scenario: A host that names no signer, following

- **WHEN** a host whose file names no `[signing]` is bound for follow
- **THEN** the binding's signer is the host's name, and the signers bound are the given host key, signing as it, then the key service signer, the workflow identity signer and the profile of a person's key, each verify-only

#### Scenario: A host that signs nothing

- **WHEN** a host whose file names no `[signing]` is bound for verify
- **THEN** every signer profile is bound verify-only, and nothing is read, made or reached in binding them

#### Scenario: A key service host asking status

- **WHEN** a host whose `[signing]` names a KMS key ARN is bound for status
- **THEN** every signer profile is bound verify-only, the key service profile reaching no service, and the binding names no signer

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
- **THEN** the binding is made, the store is read as one that holds nothing, and no layout is made

### Requirement: Status needs only what it asks

Where the host's bindings file is there, status SHALL be bound to its
`[landing]`, its `[store]` or the given layout, opened and never made,
and the drive store of the drive's store; it SHALL need no `[signing]` (60,
118).

#### Scenario: A file naming a landing and no ledger

- **WHEN** status is bound by a file naming a `[landing]` whose remote names the repository, and no `[store]` or `[signing]`
- **THEN** the binding is made, and each channel's chain is read from the drive's store

#### Scenario: A store that cannot be opened

- **WHEN** status is bound by a file whose `[store]` names a layout whose `oci-layout` cannot be read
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
given host key, which lies in weir's store of keys, its public half at
`timber/host/signing.key.pub` under that layout's data directory (C.8).

#### Scenario: A registry and nothing else

- **WHEN** the file names `[store] registry` and no other table
- **THEN** publish writes into that registry, reads the landing the repository is set up for and signs with the given host key, and `timber follow`'s promotions are appended to the chains in the drive's store

#### Scenario: A key service and nothing else

- **WHEN** the file names `[signing] kms` and no other table
- **THEN** publish signs through that key and writes into the given layout, and no host key is made

#### Scenario: The data directory set

- **WHEN** `XDG_DATA_HOME` names a directory and the file names no `[store]` and no `[signing]`
- **THEN** the store is the layout at `timber/layout` under that directory, and the public half of a publish's given host key is `timber/host/signing.key.pub` under it

#### Scenario: A promote with no ledger table

- **WHEN** `timber promote --signed` records a move a member signed, in a checkout whose one remote is `origin`
- **THEN** the move is appended to the channel's chain in the drive's store, and nothing is fetched from or pushed to `origin` for it

#### Scenario: A checkout with no remote and no ledger table

- **WHEN** `timber promote` runs in a checkout with no remote
- **THEN** the promotion is unreadable naming the landing's remote, since every event of the drive's store names its repository by it, and nothing is appended or pushed

#### Scenario: A written landing with no remote

- **WHEN** the file names `[landing] branch = {}`, in a checkout whose remote is `origin`
- **THEN** the landing reads the repository's own branches, `origin` is not read, and the drive store answers each operation unreadable naming the landing's remote, which names no repository

#### Scenario: A written landing's remote carries the given ledger

- **WHEN** the file names a `[landing]` whose `remote` is `upstream`
- **THEN** each channel's chain is read from and appended to the drive's store, and no ref is fetched from or pushed to `upstream` or `origin` for it

### Requirement: The given landing is sluice where the repository is set up for it

Where the file names no `[landing]`, the landing SHALL be sluice where
the repository's `HEAD` commit holds sluice's policy file,
`.config/sluice.toml`, read with git from that commit and never from the
working tree, and a plain branch otherwise, either over the given
landing remote (C.5, C.6). A repository git cannot read SHALL be
answered unreadable with git's words (58, 59).

#### Scenario: A repository sluice gates

- **WHEN** the repository's `HEAD` commit holds `.config/sluice.toml` and the file names no `[landing]`
- **THEN** a revision is landed when it is one of sluice's landing commits on the branch's first-parent line, and publish carries sluice's verdicts

#### Scenario: A repository with no sluice

- **WHEN** the repository's `HEAD` commit holds no `.config/sluice.toml` and the file names no `[landing]`
- **THEN** a revision is landed when the branch's history holds it, and publish attaches no verdicts (78)

#### Scenario: sluice's file only in the working tree

- **WHEN** `.config/sluice.toml` is in the working tree and not in the `HEAD` commit
- **THEN** the landing is a plain branch

#### Scenario: A repository with no commit

- **WHEN** the repository's `HEAD` names no commit yet
- **THEN** the landing is a plain branch, which answers every revision not landed

### Requirement: The given landing remote is the checkout's origin or its one remote

Where the file names no `[landing]`, the landing's remote SHALL be the
checkout's `origin`, else its one remote, else none, its own refs then
read (118). Where it has several remotes and none is `origin`, every
command SHALL answer unreadable naming the repository, each remote and
`[landing]` in the bindings file, and SHALL read, offer and write
nothing (58). The serving address's repository SHALL be named from the
same remote (114).

#### Scenario: A clone

- **WHEN** the checkout's remotes are `origin` and `upstream` and the file names no `[landing]`
- **THEN** the landing reads `origin`

#### Scenario: One remote of another name

- **WHEN** the checkout's one remote is `github`
- **THEN** the landing reads `github`

#### Scenario: No remote

- **WHEN** the checkout has no remote
- **THEN** the landing reads the repository's own refs

#### Scenario: Several remotes, none origin

- **WHEN** the checkout's remotes are `github` and `gitlab` and the file names no `[landing]`
- **THEN** publish, verify and status exit 3, naming both remotes and `[landing]` in the bindings file, and no layout or key is made

### Requirement: A push before the landing binds with a store alone

`timber push --left` and `timber push <folder>` SHALL bind from the
host's file with `[store]` alone: a file naming no `[landing]` and no `[signing]` SHALL bind, the
landing answering absent naming its binding for every operation, and a
registry store bound for the repository the given landing remote
names; it SHALL make the layout the file names as push does. Every
other command SHALL still answer absent naming `[landing]` where the
file names none.

#### Scenario: A check job's file

- **WHEN** the file names `[store] registry` and nothing else, and `timber push --left` runs
- **THEN** the push binds and writes the checkout's entries into the cache repository under the root and the owner and name of the checkout's `origin`, and the file names no credential

#### Scenario: The same file for a publish

- **WHEN** the same file is read for `timber publish`
- **THEN** publish answers absent naming `[signing]`, and nothing is read or written

### Requirement: `[signing]` names a host key, a key service's key or a workflow identity

`[signing]` SHALL name either the host's signer and the path of its key
file, in sluice's `[signing]` shape (C.8); or a key in a key service by
its key ARN alone, `kms = "<key ARN>"`, whose ARN is the signer's name
(C.7); or the host's signer and `workflow = "github-actions"`, a GitHub
Actions job's workflow identity, signing as that signer with the job's
ID token (C.9).

#### Scenario: A host key's signing table

- **WHEN** the file's `[signing]` names the signer `laptop` and a key path beginning `~/`
- **THEN** publish signs as `laptop` with the key at that path under the home directory

#### Scenario: A CI job's signing table

- **WHEN** the file's `[signing]` names the signer `main` and `workflow = "github-actions"`
- **THEN** publish signs as `main` through the workflow identity profile, and the file names no key and no credential

### Requirement: Sync alone carries the trusted signers

The binding SHALL carry the trusted signers to sync alone, the host's
own before those `[trust]` names; a file naming no `[signing]` and no
`[trust]` SHALL trust no signer (118).

#### Scenario: Trust carried to sync alone

- **WHEN** the file names `[signing]` for the signer `laptop` and `[trust.gate]`, and verify and sync are bound
- **THEN** verify's binding carries no trusted signer, and sync's carries `laptop` and then `gate`

### Requirement: Status binds every signer profile verify-only

For status, every signer profile SHALL be bound verify-only, the key
service profile bound to reach no service, whatever `[signing]` names,
since status reaches no signer (60). The workflow identity profile
reaches no service to verify.

#### Scenario: A host key host asking status

- **WHEN** a host whose `[signing]` names a host key is bound for status
- **THEN** every signer profile is bound verify-only, and the binding names no signer

#### Scenario: A CI job asking status

- **WHEN** a host whose `[signing]` names a workflow identity is bound for status
- **THEN** every signer profile is bound verify-only, the binding names no signer, and no ID token is asked for

### Requirement: The targets are not the host's file's to name

A `[targets]` table, or any table naming a target but `[adapters]`,
SHALL be unreadable naming it, since which adapter an installation
reaches is the repository's to name (92). `[adapters]` defines adapters
and names no installation's target.

#### Scenario: A table naming a target profile

- **WHEN** the bindings file holds a table naming the target profile `nix_cache`
- **THEN** every command bound by the file answers unreadable naming that table

#### Scenario: Targets named in the host's file

- **WHEN** the bindings file holds a `[targets]` table
- **THEN** every command bound by the file answers unreadable naming `[targets]`, since the targets are the repository's to bind

#### Scenario: The host's adapters

- **WHEN** the bindings file holds `[adapters.fly]`, a definition that reads
- **THEN** it is bound as before, with `fly` among the adapters bound

### Requirement: Status's given layout is opened and never made

Where the host holds no bindings file, status SHALL be bound to the
given layout as the store, opened and never made, and a layout that
cannot be opened SHALL be bound as a store whose every operation answers
unreadable with the opening's words. Status SHALL write nothing to bind the given bindings
(60).

#### Scenario: A clone with no remote and no layout

- **WHEN** status is bound on a host with no bindings file and no given layout, in a clone with no remote
- **THEN** the landing is the plain branch with no remote, the drive store answers each operation unreadable naming the landing's remote, and no file or directory is made

### Requirement: timber writes nothing in its configuration directory

timber SHALL read its bindings file in the configuration directory and SHALL
write, move and remove nothing there: a person or a host's module writes it.
What timber makes SHALL lie in the data directory, its state folder or weir's
store of keys (`the-configuration-directory-holds-nothing-timber-made`).

#### Scenario: A first publish on a host with nothing written

- **WHEN** a host with no `~/.config/timber` publishes a version and signs it with the given host key
- **THEN** the layout and `signing.key.pub` are under the data directory, and there is still no `~/.config/timber`

### Requirement: The given store is the layout in the data directory

Where the file leaves out `[store]`, the store of a drive of no account
SHALL be the layout at `$XDG_DATA_HOME/timber/layout`, or
`~/.local/share/timber/layout` (C.2).

#### Scenario: No data directory set

- **WHEN** `XDG_DATA_HOME` is unset and the file names no `[store]`
- **THEN** the store is the layout at `~/.local/share/timber/layout`

### Requirement: A registry store is bound for the checkout's repository

Every command SHALL bind a registry store for the repository the
checkout is of, by the owner and name the address of its landing's
remote ends in, the landing as the file names it or as given, as the
serving process names the repository (114, 118, C.1). Where that
answer is absent or unreadable, the store SHALL be bound all the same
and SHALL answer it for every write and every name of the repository's
own spaces.

#### Scenario: A checkout of a forge's repository

- **WHEN** the file names `[store] registry = "<host>/store"` and `[landing] branch = { remote = "origin" }`, the checkout's `origin` is `https://github.com/Acme/Site.git`, and publish puts bytes
- **THEN** they are put into the repository `store/acme/site`

#### Scenario: A push's cache entries

- **WHEN** `timber push` puts a cache entry's bytes in the same checkout, with the moon build profile bound
- **THEN** they are put into the repository `store/acme/site/cache/moon`

#### Scenario: A check job's file with no landing table

- **WHEN** `timber push --left` binds a file naming `[store]` alone in a checkout whose `origin` is `https://github.com/acme/site`
- **THEN** its entries are put into the repository `store/acme/site/cache/moon`

#### Scenario: A checkout whose landing names no remote

- **WHEN** the file names `[store] registry` and `[landing] branch = {}`, and sync resolves an artifact's name and publish puts bytes
- **THEN** sync reads the name from `store/artifact/…`, and the put answers absent naming the landing's remote, with nothing written

### Requirement: Every binding answers the root its store is bound for

Every binding SHALL answer the root its store is bound for: for a
registry, the repository the landing's remote names, as the store is
bound for it, its absent or unreadable answer among them; for a layout,
none, since a layout places no name by repository (C.1, C.2).

#### Scenario: A registry's root

- **WHEN** a host bound to a registry publishes from a checkout whose `origin` is `https://github.com/Acme/Site.git`
- **THEN** the binding answers the root `Acme/Site`

#### Scenario: A layout's root

- **WHEN** a host bound to a layout publishes
- **THEN** the binding answers no root

### Requirement: A root left is bound with the host's store and drive store

Asked for a root the repository left, a binding to a registry SHALL
bind a registry store for it under the same registry and root, reading
past a mark naming the repository that it was left for, and the drive
store of the drive's store for the root left's repository, whose chains
are its own apart from the bound root's (61, 62). That store SHALL read
the root's cache entries and signed results too.

#### Scenario: A root left with the store ledger

- **WHEN** a host binds the root left `acme/app` while bound to `acme/site`
- **THEN** its store reads `<root>/acme/app`, and its drive store reads the chains of `acme/app` in the drive's store, leaving `acme/site`'s as they were

#### Scenario: A root left with the git ref ledger

- **WHEN** a host binds the root left `acme/app`
- **THEN** its drive store reads the chains of `acme/app` in the drive's store, and no ref under `refs/timber/ledger/` of the repository is read

#### Scenario: The signed results of a root left

- **WHEN** a repository was `acme/old`, then `acme/app`, and is `acme/site`, and a host binds each root left for the one after it
- **THEN** each store reads the files and the signed results that a push wrote under its root, past the mark there

### Requirement: Prune binds the landing, the policy and the store's cache alone

The binding for prune SHALL hold the landing and the policy as the file
names them or as given, and the store bound for the build profile's cache
repository and for `cache/runs` as a push's is, a layout opened and never
made. The drive store, the signers, the projections and the targets SHALL
each be absent naming the binding, and no signer reached (145, 135).

#### Scenario: A registry's binding for prune

- **WHEN** a host whose file names a registry is bound for prune
- **THEN** the store lists the cache repository of the bound build profile and `cache/runs`, and asks nothing of the repository's own

#### Scenario: A host with no layout

- **WHEN** a host whose given store is a layout that does not exist is bound for prune
- **THEN** no layout is made, and the store lists no entry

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

### Requirement: A laptop with nothing written publishes and moves no channel

The built binary, on a host with no bindings file, SHALL publish a
landed revision into the given layout with a host key it makes, and the
publish SHALL move no channel. Once the policy lists the key's
`signing.key.pub` line for provenance only and writes no channel, a
later landing's publish SHALL still move no channel, and verify SHALL
count its provenance (S1, 80, 118, C.10,
publish-offers-only-what-the-verdicts-name-and-moves-nothing).

#### Scenario: The first publish on a fresh laptop

- **WHEN** a host with a home and no bindings file, no layout and no key publishes a revision sluice landed, in a repository whose policy does not yet list the host
- **THEN** the given layout and the key are made, the answer names the version and its index and no gate, each provenance is signed as the host's name, and no channel's chain in `timber_local` holds a promotion

#### Scenario: The next landing moves no channel

- **WHEN** the repository's policy then lists the host's name with the line `signing.key.pub` holds, for provenance only, names no other signer and writes no channel, a later revision that changes the component lands, and the built binary runs `timber publish` on the same host
- **THEN** the version is offered, `beta`'s chain in `timber_local` holds no promotion, no ref under `refs/timber/ledger/` is written, and the exit code is 0

#### Scenario: Verify after listing the made key

- **WHEN** the built binary then runs `timber verify <that version> --json` on the same host
- **THEN** every provenance is made by the host's name and counts under the acceptance policy, read at the revision whose gate judged that version's landing, a revision at which the policy lists the host's key

### Requirement: A `[signing]` table that names a workflow outside its form is unreadable

A `[signing]` table SHALL be unreadable, naming the file and the table
or its key, and nothing SHALL be read or written, where it names
`workflow` with any value but `github-actions`, `workflow` with no
`signer`, or `workflow` beside `key` or `kms` (58, 59, core.19).

#### Scenario: Another CI's workflow

- **WHEN** the file's `[signing]` names the signer `main` and `workflow = "gitlab"`
- **THEN** publish answers unreadable naming the file and `[signing] workflow`, saying it reads `github-actions` alone

#### Scenario: A workflow beside a key

- **WHEN** the file's `[signing]` names the signer `main`, `workflow = "github-actions"` and a key path
- **THEN** publish answers unreadable naming the file and `[signing]`, saying a workflow identity signs with no key

### Requirement: `[sigstore]` names the Sigstore instance

The file SHALL name the Sigstore instance the workflow identity profile
signs through and verifies under, where it is not Sigstore's
public-good instance, as `[sigstore]` with `root`, the path of the
instance's trusted root, and `signing`, the path of its signing
configuration, each in Sigstore's own JSON form. With no `[sigstore]`,
the binding SHALL take the public-good instance as the pinned Sigstore
crates carry it (118, 142, C.9).

#### Scenario: The given instance

- **WHEN** the file names no `[sigstore]`
- **THEN** the workflow identity profile is bound to Sigstore's public-good trusted root and signing configuration, and no file is read for them

#### Scenario: Another instance

- **WHEN** the file's `[sigstore]` names a `root` and a `signing` path beginning `~/`
- **THEN** the workflow identity profile verifies under that root and signs through the authority and the log that signing configuration names

### Requirement: A `[sigstore]` table that cannot be read is unreadable

A `[sigstore]` table naming one of `root` and `signing` without the
other, a key besides them, a value that is not a path, absolute or
beginning `~/`, or a file that cannot be read or does not parse as its
form, SHALL be unreadable naming the file and the key, or the named
file with the parser's or the operating system's words, and nothing
SHALL be read or written (58, 59, core.19).

#### Scenario: A root with no signing configuration

- **WHEN** the file's `[sigstore]` names `root` alone
- **THEN** publish and verify answer unreadable naming the file and `[sigstore]`, saying the table names both

#### Scenario: A root that is no trusted root

- **WHEN** `[sigstore] root` names a file that does not parse as a trusted root
- **THEN** verify answers unreadable naming that file with the parser's words, and nothing is read from the store

### Requirement: The workflow identity signs what a CI job's commands sign

Where `[signing]` names a workflow identity, publish SHALL sign each
claim, follow each move and apply each report as its signer through the
workflow identity profile, with the job's ID token at each signature
(`timber-runs-in-a-ci-job-by-its-own-action`,
`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: Main's CI job publishes and follows

- **WHEN** a host whose `[signing]` names `main` and a workflow identity runs `timber publish` and then `timber follow` of the version in a stand-in job
- **THEN** each provenance and `beta`'s promotion carry a certificate for the job's identity and the log's entry, and an apply of an installation on `beta` counts the move

### Requirement: A host signing as a workflow identity trusts it only through `[trust]`

A host whose `[signing]` names a workflow identity SHALL trust no signer
of its own for reading, since its identity is learned only at a
signature; `[trust.<signer>]` SHALL name a workflow identity, as the
policy file lists one, where the host reads its claims (118, C.10).

#### Scenario: A CI job's sync

- **WHEN** the file's `[signing]` names `main` and a workflow identity, and `[trust.main]` names `workflow` with main's workflow identity
- **THEN** a sync's binding trusts `main`, verified by that identity, and no ID token is asked for

### Requirement: The file defines adapters under `[adapters.<name>]`

The file SHALL define each adapter of the host's under
`[adapters.<name>]`, a definition in the form timber's own take, read by
the one reader of definitions. The bindings module SHALL read the table
and name no tool. A file with no `[adapters]` SHALL define none
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A host's adapter for a system timber does not know

- **WHEN** the file defines `[adapters.fly]` with `settings.app = {}`, `credentials = "value"` and an `apply` of one run
- **THEN** an apply binds `fly` to that definition, and an installation naming `target.fly = { app = "acme-web" }` is applied through it

#### Scenario: No adapters table

- **WHEN** the file names no `[adapters]`, and `timber apply` runs
- **THEN** it is bound as before, with timber's own adapters alone

### Requirement: A broken adapters table binds nothing

An `[adapters]` that is not a table of tables, or a definition the
reader refuses, SHALL make every command bound by the file unreadable,
naming the file, the definition's table and the key, and SHALL bind
nothing in its place (`a-bindings-table-left-out-is-bound-to-its-given`).

#### Scenario: A definition with a key it does not hold

- **WHEN** the file's `[adapters.fly]` names `command = "flyctl deploy"`
- **THEN** every command bound by the file answers unreadable naming the file, `[adapters.fly]` and `command`, and nothing is read or written

### Requirement: No `[signing]` names a member

A `[signing]` table that names `passkey` SHALL be unreadable naming the
file and `[signing]`, saying a member signs on their own device and no
host signs as one, and nothing SHALL be read or written
(`a-member-signs-with-a-short-lived-key-on-their-device`).

#### Scenario: A host told to sign as a member

- **WHEN** the file's `[signing]` names `passkey = "mbr_7Q2@acme"`
- **THEN** publish, promote and follow answer unreadable naming the file and `[signing]`, and nothing is read or written

### Requirement: Promote binds the host's signer to sign its store's head alone

`timber promote`, asked or recording a signed move, SHALL bind the
host's signer, the one `[signing]` names or else the given host key, to
sign its store's head alone, never a claim, and SHALL make no host key,
beside the landing, the policy, the store opened and never made, and the
drive store of the drive's store; every other signer profile verify-only
(`only-the-gate-accepts-or-promotes`).

#### Scenario: A host with no bindings file records a member's move

- **WHEN** `timber promote --signed` runs on a host with no bindings file, given a move a member signed
- **THEN** it is appended to the chain in the drive's store, no claim is signed, no host key is made, and no layout is made

### Requirement: Apply binds the host's signer to sign an installation's report

`timber apply` SHALL bind the host's signer to sign, the one `[signing]`
names or the given host key where the file names none, as publish and
follow bind it (118, C.8). It SHALL sign only the report of an apply
that converged, and never a move of a channel (11, 64,
an-after-channel-moves-only-to-what-every-environment-last-reported).
Every other signer profile SHALL be bound verify-only.

#### Scenario: A host with no bindings file applies

- **WHEN** a host with no bindings file applies an installation that converges
- **THEN** its report is signed by the given host key, made on first use, and named as given in the answer

#### Scenario: Nothing converged

- **WHEN** apply is refused before the target is asked
- **THEN** nothing is signed

#### Scenario: A channel that comes after the installation

- **WHEN** a host applies `first`, which converges, and `second` comes after `first`
- **THEN** the report alone is signed, and `second`'s chain holds no new promotion

### Requirement: Every target profile is bound by the name an installation picks it by

Every adapter of timber's own, each target profile built and each
definition timber ships, and each adapter the file defines SHALL be
bound by its name, the file's standing over timber's own of that name,
each installation's `target` in the policy file picking among them (C.10,
C.12); a target that reads the store SHALL read it through a store
binding of its own, opened and never made.

#### Scenario: An installation picking its target

- **WHEN** the policy file's installation `fleet` names `target.clan = { machine = "m1", closure = "system" }`
- **THEN** an apply of `fleet` is handed to the target profile bound as `clan`

#### Scenario: timber's own definition bound

- **WHEN** the file defines no `[adapters.alchemy]`, and an apply binds its targets
- **THEN** `alchemy` is bound to timber's own definition, beside `clan`, `cloudflare_workers`, `dash0`, `github_release`, `jira_version` and `nix_cache`

#### Scenario: The host's definition over timber's own

- **WHEN** the file defines `[adapters.alchemy]`
- **THEN** `alchemy` is bound to the file's definition, and timber's own is not bound

### Requirement: A store status cannot open answers unreadable, and each installation from the copy

A store status cannot open SHALL be bound as a store whose every
operation answers unreadable with the opening's words, so the channels
are read and each installation is answered from its copy (61).

#### Scenario: Installations answered from the copy

- **WHEN** status is bound by a file whose `[store]` names a layout whose `oci-layout` cannot be read, and the host's copy holds an installation's reports
- **THEN** that installation is answered from the copy, and the channels are read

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

### Requirement: A drive of no account is bound by the file

A drive of no account is the drive `local`, and, outside a GitHub
Actions job, a drive that no account's `host.toml` names. Every other
drive is an account's. Only a drive of no account SHALL be bound to the
file's `[store]` or the given layout
(`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: The drive local in a job

- **WHEN** a GitHub Actions job publishes for the drive `local`, and the file names `[store] registry = "localhost:5000/timber"`
- **THEN** publish writes under `localhost:5000/timber`, and no trade is made for a registry

#### Scenario: A drive no host.toml names

- **WHEN** a host holds no account's `host.toml`, its file names `[store] layout = "/srv/timber"`, and publish runs for the drive `d1`
- **THEN** publish writes into the layout at `/srv/timber`

### Requirement: An account's drive in a job is bound to its sign-in's registry

In a GitHub Actions job, publish, rebuild, push, `push --left` and prune
SHALL bind an account's drive to the registry that the job's trade
answer names (`ci-job-sync`), its `name` followed by the drive's `path`,
as `[store] registry` binds a registry, whether or not it is `hosted`.
Each SHALL reach the drive store in binding, so that its trade is made,
and SHALL read no `[store]` of the file.

#### Scenario: A job's publish

- **WHEN** a job of the drive `d1` publishes from a checkout whose `origin` is `https://github.com/Acme/Site.git`, and its trade answer's `registry` is `{ "name": "localhost:5000/acme", "path": "shop", "hosted": false }`
- **THEN** publish puts its bytes into the repository `acme/shop/acme/site`, and records the store `registry localhost:5000/acme/shop`

#### Scenario: A job's push

- **WHEN** a job of the drive `d1` runs `timber push`, and its trade answer's `registry` names `localhost:5000/acme` and the path `shop`
- **THEN** push makes a trade before it puts anything, and puts its cache entries under `localhost:5000/acme/shop`

### Requirement: A job whose account names no registry writes none

Where a job's trade answer says that the drive has no registry, each
command that binds an account's drive to its registry SHALL be refused.
The refusal SHALL name the drive and the account's setting of its
registry. It SHALL come before anything is built or written, and a
refused publish SHALL be recorded.

#### Scenario: A publish with no registry

- **WHEN** a job of the drive `d1` publishes, and its trade answer's `registry` is `null`
- **THEN** publish is refused naming `d1` and the account's registry, nothing is built, put or tagged, and the drive store records the refused publish

### Requirement: A job whose cloud names no registry binds none

Where a job's trade answer names no registry, or a `registry` that is
neither `null` nor an object of `name`, `path` and `hosted` alone whose
`<name>/<path>` is a registry host followed by a root's path, each
command that binds an account's drive to its registry SHALL answer
unreadable. It SHALL name the cloud's origin, and the value where there
is one. Nothing SHALL be built or written.

#### Scenario: A cloud before the registry

- **WHEN** a job of the drive `d1` publishes, and its trade answer holds no `registry`
- **THEN** publish answers unreadable naming the cloud's origin and that it names no registry, and nothing is built, put or tagged

#### Scenario: A registry in version 1's form

- **WHEN** a job of the drive `d1` publishes, and its trade answer's `registry` is the string `localhost:5000/acme/shop`
- **THEN** publish answers unreadable naming the cloud's origin and that value, and nothing is built, put or tagged

### Requirement: A reader of an account's drive binds no store

For an account's drive, promote, follow, apply, verify, status and qualify
SHALL bind no store of the file, and none of the sign-in. Their bound store
SHALL hold nothing and take no write, and each version SHALL be read in
the store that its record names (`version-stores`).

#### Scenario: A job's promotion

- **WHEN** a job of the drive `d1` promotes `stable` to `0.2.0`, the file names `[store] registry = "localhost:5000/other"`, and `0.2.0`'s record names `registry localhost:5000/acme/shop`
- **THEN** `0.2.0` is read under `localhost:5000/acme/shop`, and nothing under `localhost:5000/other` is asked

### Requirement: A consumer's layout reads through the host's store

`timber sync` and the serving process SHALL bind the file's `[store]`, or
the given layout, whatever the drive. What they read is named in the
artifact and upstream spaces, which no record of the drive names.

#### Scenario: Sync for an account's drive

- **WHEN** an account's `host.toml` names the drive `d1`, the file names `[store] registry = "localhost:5000/timber"`, and `timber sync` runs for `d1`
- **THEN** sync reads its artifact names under `localhost:5000/timber`

### Requirement: timber reads no registry variable

No setting of the process SHALL name a store or a registry, but
`SLUICE_REGISTRY` for a pool's push of a folder. A job's registry SHALL be
its trade answer's alone for every other command, and `TIMBER_REGISTRY`, or
any other variable, SHALL change no binding.

#### Scenario: A job that sets TIMBER_REGISTRY

- **WHEN** a job of the drive `d1` sets `TIMBER_REGISTRY` to `localhost:5000/other`, and its trade answer names `localhost:5000/acme/shop`
- **THEN** publish writes under `localhost:5000/acme/shop`, and nothing under `localhost:5000/other`

#### Scenario: Another command in a run that sets SLUICE_REGISTRY

- **WHEN** a job of the drive `d1` sets `SLUICE_REGISTRY` to `localhost:5000/other`, its trade answer names `localhost:5000/acme/shop`, and publish and `timber push --left` each run
- **THEN** each writes under `localhost:5000/acme/shop`, and nothing under `localhost:5000/other`

### Requirement: A job's hosted registry is signed in to as the job

Where a job's trade answer marks its drive's registry `hosted`, the
binding SHALL sign in as the job, with the job's cloud origin, at the
host of that registry's `name`: in the store it binds, and in each store
that a version's record names at that host. Where the answer's registry
is not hosted, each store at its host SHALL take the Docker
configuration's credential.

#### Scenario: A hosted publish

- **WHEN** a job of the drive `d1` publishes, and its trade answer's `registry` is `{ "name": "registry.timber.dev/acme", "path": "shop", "hosted": true }`
- **THEN** publish binds `registry.timber.dev/acme/shop` and signs in there with the job's identity token for the job's cloud origin

#### Scenario: A record at the hosted registry

- **WHEN** a job's apply of the same drive reads a version whose record names `registry registry.timber.dev/acme/shop`
- **THEN** the store the record names signs in with the job's identity token, as the bound store does

#### Scenario: An outside registry

- **WHEN** a job's trade answer's `registry` is `{ "name": "ghcr.io/acme-inc", "path": "shop", "hosted": false }`
- **THEN** each store at `ghcr.io` reaches its credential through the Docker configuration, and no identity token is asked for it

### Requirement: A job signs in at the registry that its account left

Where a job's trade answer marks no registry `hosted`, the binding SHALL
sign in as the job at the host of the cloud's own registry alone,
`registry.timber.dev` for `https://app.timber.dev`, in each store that a
version's record names there. Every other store's credential SHALL be the
Docker configuration's.

#### Scenario: A record at the registry that the account left

- **WHEN** a job's trade answer names `ghcr.io/acme-inc`, not `hosted`, and its apply reads a version whose record names `registry registry.timber.dev/acme/shop`
- **THEN** that store signs in with the job's identity token for the job's cloud origin, and the Docker configuration's login for `ghcr.io` is not sent there

### Requirement: A job's read before any trade signs in at the cloud's own registry

In a job that can ask an identity token, verify, status and qualify SHALL
sign in as the job at the host of the cloud's own registry, with no trade
made for it in binding. In a job that can ask none, each store's credential
SHALL be the Docker configuration's.

#### Scenario: A verify in a job

- **WHEN** a job of the drive `d1` with `id-token: write` runs `timber verify 0.1.0`, and its record names `registry registry.timber.dev/acme/shop`
- **THEN** the version is read with the job's identity token for the job's cloud origin

#### Scenario: A job with no identity token

- **WHEN** the same command runs in a job that is given no identity token, and its Docker configuration holds a login for `registry.timber.dev`
- **THEN** the version is read with that login

### Requirement: A table that the file does not bind is unreadable

A file that holds a table of a name it does not bind SHALL make every
command bound by the file unreadable, naming the file, the table and the
tables that the file binds, and SHALL bind nothing. No name or value of the
table SHALL be in its words, so a credential written there is not repeated
(`timber-keeps-no-credential@9f1fbdd83602`). Status SHALL still answer its
record's part and the store's sync from the drive's store
(every-record-is-readable-with-no-timber-process-running).

#### Scenario: A credential's text in a table

- **WHEN** the file names `[credentials] dash0 = "auth_abc"`
- **THEN** every command bound by the file answers unreadable naming the file and `[credentials]`, the words hold no `auth_abc`, and nothing is read or written

#### Scenario: Status with a table that the file does not bind

- **WHEN** the bindings file names `[deploy]` and `timber status` runs
- **THEN** its channels' part is unreadable naming `[deploy]`, and its record's part and the store's sync are answered from the drive's store

### Requirement: Qualify binds as status does, with a landing that can ask

The binding for `timber qualify` SHALL hold what status' holds: the landing,
the policy and the drive store, a store never made, and each signer to
verify alone, reaching none. In a CI job, whatever drive it names, its
landing SHALL answer each read as bound and refuse each ask for checks,
saying that timber runs in a CI job.

#### Scenario: A host

- **WHEN** a host whose repository sluice gates is bound for `timber qualify`
- **THEN** no layout is made, no signer is reached, and an ask for a check runs `sluice`

#### Scenario: A CI job

- **WHEN** `GITHUB_ACTIONS` is `true`, the binding is made for `timber qualify`, and a check is asked for
- **THEN** the ask is refused saying that timber runs in a CI job, no `sluice` is run, and landed answers as on a host

### Requirement: Every host binds the profile of a person's key for verify

The binding SHALL bind the profile of a person's key on every host and
for every command that binds a signer profile, verify-only and after the
others, so a person's signature is told on any host whatever it signs
with (80, 92). Binding it SHALL read, make and reach nothing.

#### Scenario: A host key host verifying

- **WHEN** a host whose `[signing]` names a host key is bound for verify
- **THEN** the signers bound end with the profile of a person's key, verify-only, and nothing is read for it

#### Scenario: Status

- **WHEN** a host is bound for status
- **THEN** the profile of a person's key is bound verify-only beside the others, and the binding names no signer

### Requirement: The binding holds the keys of the host's ledgers

The core's one binding SHALL hold the keys' seam, bound to the host's own
domain's ledger and to the copy of each account's ledger that the serving
process keeps. Binding it SHALL open no ledger and start no process; in a
CI job it SHALL hold no account's ledger.

#### Scenario: A binding that opens nothing

- **WHEN** a host attached to an account is bound for apply
- **THEN** no copy of the ledger is opened, no serving process is started, and `ledger_local` is not read

#### Scenario: A CI job's binding

- **WHEN** a GitHub Actions job is bound for publish
- **THEN** the keys' seam holds no account's ledger, and nothing is read for it

### Requirement: Each command that writes the drive's store binds the host's signer for its head

publish, apply, follow, promote, rebuild and a signed policy's record SHALL bind the host's
signer, the one `[signing]` names or else the given host key, to sign
their store's head, and the given host key SHALL never be made for a
head (`each-store-writes-its-signed-head-into-the-ledger`).

#### Scenario: A rebuild on a host with no bindings file

- **WHEN** `timber rebuild` re-records a publish on a host with no bindings file whose given host key is there and stands for a machine of the domain
- **THEN** the store's head is signed by the given host key, and no other key is read

### Requirement: An attached host binds the registry of an account's drive

Outside a GitHub Actions job, for a drive that an account's `host.toml`
names, publish, rebuild, push and prune SHALL bind the registry that the
cloud names with the sync token of the drive's store. Each SHALL ask the
host's serving process for it, and SHALL read no `[store]` of the file
(`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: A host attached to the drive's account

- **WHEN** an account's `host.toml` names the drive `d1`, the file names `[store] layout = "/srv/timber"`, the cloud names the registry `registry.timber.dev/acme` with the path `shop` and `hosted`, and publish, rebuild, `push --left`, `push <folder>` and prune are each bound for `d1`
- **THEN** each binds `registry.timber.dev/acme/shop`, and nothing is written into `/srv/timber`

### Requirement: An attached host with no registry writes none

Where the cloud names no registry for the drive of an attached host, each
command that binds it SHALL be refused naming the drive, as in a job.
Where the host's sync gives no token, each SHALL answer unreadable with the
sync's words. Nothing SHALL be built or written.

#### Scenario: An account with no registry

- **WHEN** the sync token for `d1` names no registry, and `timber push --left` runs for `d1` on an attached host
- **THEN** the push is refused naming `d1` and the account's registry

#### Scenario: A cloud that is away

- **WHEN** the serving process can get no sync token, and `timber push --left` runs for `d1` on an attached host
- **THEN** the push answers unreadable with the sync's words, and nothing is put

### Requirement: An attached host signs in to the hosted registry with its key

Where the cloud marks the registry of an attached host's drive `hosted`,
the binding SHALL sign in as the host at that registry's host: in the store
it binds, and in each store that a version's record names there. The
cloud's origin SHALL be `TIMBER_CLOUD`'s, else `https://app.timber.dev`,
and never the origin in `host.toml`.

#### Scenario: A host's push

- **WHEN** `timber push --left` runs for `d1` on a host attached at `https://app.boomdrive.dev`, `TIMBER_CLOUD` is not set, and the cloud names `registry.timber.dev/acme` with the path `shop` and `hosted`
- **THEN** the push signs in with the host's statement for `https://app.timber.dev`, and asks for `acme/shop/acme/site/cache/moon` alone

#### Scenario: A person's login beside it

- **WHEN** the Docker configuration of the same host holds a login for `registry.timber.dev`
- **THEN** the push reads no Docker configuration, and that login is never sent

### Requirement: An attached host's writer signs in at the registry that its account left

Where the cloud marks the registry of an attached host's drive not
`hosted`, publish, rebuild and prune SHALL sign in as the host at the host
of the cloud's own registry alone, in each store that a version's record
names there.

#### Scenario: A publish after the account named another registry

- **WHEN** publish runs for `d1` on an attached host, the cloud names `ghcr.io/acme-inc`, not `hosted`, and the newest record names `registry registry.timber.dev/acme/shop`
- **THEN** the cache entries that `ghcr.io/acme-inc/shop` lacks are read at `registry.timber.dev` with the host's statement, and are written to `ghcr.io` with the Docker configuration's login

### Requirement: An attached host's reader signs in to the hosted registry

Outside a job, for an account's drive, a command that binds no registry of
the cloud's SHALL sign in as the host, as a push does, at the host of the
registry that the cloud marks `hosted` for the drive, or, where it marks
none, at that of the cloud's own registry, and at no other. It
SHALL ask the cloud for that registry one time, and only once a registry
names a realm at the cloud's origin. Every other sign-in SHALL be the Docker
configuration's.

#### Scenario: A verify on the computer that published

- **WHEN** `timber verify 0.3.0` runs for `d1` on an attached host, its record names `registry registry.timber.dev/acme/shop`, and the cloud names `registry.timber.dev/acme`, `hosted`
- **THEN** the version is read with the host's statement for `https://app.timber.dev`, and no Docker configuration is read

#### Scenario: A version from before the account named another registry

- **WHEN** a record names `registry registry.timber.dev/acme/shop`, and the cloud names `ghcr.io/acme-inc`, not `hosted`, for `d1`, or no registry
- **THEN** the version is read with the host's statement for `https://app.timber.dev`, and no Docker configuration is read

#### Scenario: A deploy in the version's own folder

- **WHEN** a launch hands `timber apply` a start of `d1` on an attached host, and the version's runs are made in a folder outside the checkout
- **THEN** the version is read with the host's statement for the origin that the command's `TIMBER_CLOUD` names, and the run's end is recorded under the start

#### Scenario: A record of another drive at the same host

- **WHEN** a record names `registry registry.timber.dev/acme/tools`, and the same host reads it for `d1`
- **THEN** the host signs in with its statement, and the cloud decides whether it may read there

#### Scenario: A registry that the cloud does not name

- **WHEN** a record names a registry at `registry.example`, whose realm is at the cloud's origin, and the cloud names `registry.timber.dev/acme`
- **THEN** no statement is asked, and the read takes the Docker configuration's login or none

#### Scenario: Binding asks nothing

- **WHEN** status is bound for `d1` on an attached host, and it reads no registry
- **THEN** the cloud is not asked for the drive's registry

### Requirement: A cloud that is away stops no read of an outside registry

Where the cloud can't be asked for the drive's registry, a reader on an
attached host SHALL read each registry that asks for no sign-in, or whose
realm is not at the cloud's origin, as it does otherwise. A read of a
registry whose realm is at the cloud's origin SHALL be unreadable, saying
that the cloud could not be asked, and SHALL send no login.

#### Scenario: A version in an outside registry

- **WHEN** the serving process can get no sync token, and a record names `registry ghcr.io/acme-inc/shop`
- **THEN** the version is read with the Docker configuration's login or none, and the cloud is not asked

#### Scenario: A version in the cloud's own registry

- **WHEN** the serving process can get no sync token, and a record names `registry registry.timber.dev/acme/shop`
- **THEN** the read is unreadable, naming `registry.timber.dev`, the cloud and the serving process's words

### Requirement: An attached host's push refuses an outside registry

Where the cloud names a registry that is not `hosted` for the drive of an
attached host, each form of `timber push` SHALL be refused, naming the
registry, before anything is written, and SHALL read no Docker
configuration. Publish, rebuild and prune SHALL bind it with the host's
own login
(`an-outside-registry-is-reached-with-the-callers-own-credential`).

#### Scenario: A push to an account's own registry

- **WHEN** the cloud names `ghcr.io/acme-inc` with the path `shop`, not `hosted`, for `d1`, and `timber push`, `timber push --left` and `timber push <folder>` each run on an attached host
- **THEN** each is refused naming `ghcr.io/acme-inc/shop`, and nothing reaches `ghcr.io`

#### Scenario: A publish to the same registry

- **WHEN** publish runs for `d1` on the same host
- **THEN** it binds `ghcr.io/acme-inc/shop`, with the credential of the host's Docker configuration

### Requirement: A pool's push of a folder takes the registry its run gives

On a computer that is attached to no account, `timber push <folder>` SHALL
bind the registry that `SLUICE_REGISTRY` names, a registry's host and a
root, where the variable is set and not empty. It SHALL make no trade, ask
no identity token and read no `[store]` of the file. An address of another
form, one that is no UTF-8 text among them, SHALL be unreadable, naming
the variable and its value.

#### Scenario: A pool's run

- **WHEN** `SLUICE_REGISTRY` is `registry.timber.dev/acme/shop`, `DOCKER_CONFIG` names a folder that holds a login for `registry.timber.dev`, and `timber push <folder>` runs in a job of the drive `d1`, in a checkout of `acme/site`
- **THEN** the files are written under `registry.timber.dev/acme/shop/acme/site/cache/`, and no trade is made

#### Scenario: An address that is none

- **WHEN** `SLUICE_REGISTRY` is `registry.timber.dev`
- **THEN** the push answers unreadable naming `SLUICE_REGISTRY` and `registry.timber.dev`, and nothing is written

#### Scenario: An address that is no text

- **WHEN** `SLUICE_REGISTRY` holds bytes that are no UTF-8 text, and `timber push <folder>` runs in a job of the drive `d1`
- **THEN** the push answers unreadable naming `SLUICE_REGISTRY`, no trade is made, and nothing is written

### Requirement: A run's empty address never becomes the job's sign-in

On a computer that is attached to no account, where `SLUICE_REGISTRY` is
set and empty, `timber push <folder>` in a job SHALL be refused, naming the
variable. It SHALL then ask no identity token, make no trade and send
nothing. With the variable not set in a job, and with it empty or not set
outside a job, the push SHALL bind as `timber push --left` does.

#### Scenario: An empty address in a job

- **WHEN** `SLUICE_REGISTRY` is set and empty, an identity token can be had, and `timber push <folder>` runs in a job for `d1` or `local`
- **THEN** the push is refused naming `SLUICE_REGISTRY`, no identity token is asked, and nothing is sent

#### Scenario: A run that gives none

- **WHEN** `SLUICE_REGISTRY` is not set, and `timber push <folder>` runs in a job of the drive `d1`
- **THEN** the push binds the registry that the job's trade names, as `timber push --left` does

### Requirement: A computer that is attached to an account reads no run's registry

Where the accounts folder of flume's configuration holds a `host.toml`,
whether or not it reads, `timber push <folder>` SHALL NOT bind the registry
of `SLUICE_REGISTRY`, whatever the drive. Outside a job it SHALL ignore the
variable and bind as `timber push --left` does. In a job, whether the
variable is set, empty or not set, it SHALL be refused, naming the variable
and saying that the computer is attached to an account. It SHALL then ask
no identity token, make no trade and send nothing.

#### Scenario: A job on an attached computer

- **WHEN** a job on such a computer sets `SLUICE_REGISTRY` to `localhost:5000/other`, an identity token can be had there, and `timber push <folder>` runs for `d1` or `local`
- **THEN** the push is refused naming `SLUICE_REGISTRY` and the attached computer, no identity token is asked, and nothing is sent

#### Scenario: A job with no address on an attached computer

- **WHEN** a job on such a computer sets no `SLUICE_REGISTRY`, or an empty one, and `timber push <folder>` runs for `d1` or `local`
- **THEN** the push is refused in the same words, no identity token is asked, and nothing is sent

#### Scenario: The variable on an attached host

- **WHEN** `SLUICE_REGISTRY` is `localhost:5000/other` on an attached host, the cloud names `registry.timber.dev/acme/shop` for `d1`, and `timber push <folder>` runs for `d1`
- **THEN** the push binds `registry.timber.dev/acme/shop`, and nothing reaches `localhost:5000`

#### Scenario: A drive that the account does not name

- **WHEN** the same computer's `host.toml` names `d1` alone, and `timber push <folder>` runs for the drive `local` or `d2`
- **THEN** the push binds the file's `[store]`, and nothing reaches `localhost:5000`

### Requirement: A run's push takes the run's own login alone

A push that binds the registry of `SLUICE_REGISTRY` SHALL take the login
that the `config.json` in the folder that `DOCKER_CONFIG` names holds for
that registry's host. It SHALL run no credential helper, and SHALL read no
other Docker configuration. Where the variable is not set or is empty, or
the folder holds no login for the host, the push SHALL be refused, naming
`DOCKER_CONFIG` and the host, and SHALL send nothing.

#### Scenario: A run with no login

- **WHEN** `SLUICE_REGISTRY` names a registry, the `.docker` folder of the same home holds a login for its host, and `DOCKER_CONFIG` is not set, is empty, or names a folder with no login for the host
- **THEN** the push is refused naming `DOCKER_CONFIG` and the host, and neither the registry nor a realm is asked

#### Scenario: A helper beside the login

- **WHEN** the run's `config.json` holds a login for the host, and names a credential helper for it too
- **THEN** the push takes the login that the file holds, and runs no helper

#### Scenario: A helper alone

- **WHEN** the run's `config.json` names a credential helper for the host, and holds no login for it
- **THEN** the push is refused, and no helper is run

### Requirement: A run's Docker configuration is a plain file outside the checkout

For a push that binds the registry of `SLUICE_REGISTRY`, the folder that
`DOCKER_CONFIG` names SHALL be an absolute path outside the working tree
that the push runs in, by its names and once its symlinks are followed.
The folder's `config.json` SHALL be a plain file and no symlink. Where one
of these does not hold, the push SHALL be refused, naming `DOCKER_CONFIG`
and the path, before it reads the file or sends anything.

#### Scenario: A relative folder

- **WHEN** `SLUICE_REGISTRY` names a registry, and `DOCKER_CONFIG` is `docker`
- **THEN** the push is refused naming `DOCKER_CONFIG` and `docker`, and nothing is sent

#### Scenario: A folder in the checkout

- **WHEN** `DOCKER_CONFIG` names a folder of the working tree that holds a login for the host, or a symlink outside the tree to such a folder, or a symlink in the tree to a folder outside it
- **THEN** each push is refused naming `DOCKER_CONFIG` and the folder, and nothing is sent

#### Scenario: A configuration that is a symlink

- **WHEN** the folder lies outside the checkout, and its `config.json` is a symlink to a file that holds a login for the host, or a folder, or a socket
- **THEN** the push is refused naming `DOCKER_CONFIG` and that `config.json`, and nothing is sent

### Requirement: An unreadable host.toml is no lack of an account

Where no `host.toml` that reads names the drive, and one does not read, or
the accounts folder does not, publish, rebuild, prune and each form of push
SHALL answer unreadable, naming that file, before anything is built or
written. A command that binds no store for an account's drive SHALL answer
the same of its bound store. The drive `local` is no account's, and SHALL
be bound by the file
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A broken host.toml

- **WHEN** an account's `host.toml` is no attachment, the file names `[store] layout = "/srv/timber"`, and each form of push, publish, rebuild and prune run for `d1`
- **THEN** each answers unreadable naming that `host.toml`, and nothing is written into `/srv/timber`
