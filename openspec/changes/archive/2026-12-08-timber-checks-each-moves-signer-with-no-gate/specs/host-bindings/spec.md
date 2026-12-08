## ADDED Requirements

### Requirement: A file that writes `[gate]` is unreadable

A `[gate]` table SHALL be unreadable naming it, saying that no gate is
told and that main's CI job runs `timber follow`, and every command
bound by the file SHALL answer so before anything it binds is read or
written, binding nothing given in its place. Status
SHALL still answer its record's part and the store's sync from the
drive's store, as it does for any file it cannot read
(every-record-is-readable-with-no-timber-process-running,
a-channel-move-is-signed-by-whoever-makes-it).

#### Scenario: A file that still names the host's own publish

- **WHEN** the bindings file names `[gate] publish = {}`
- **THEN** every command bound by the file answers unreadable naming `[gate]` and saying main's CI job runs `timber follow`, nothing is read or written, and the layout the file names is not made

#### Scenario: A file that still names a job

- **WHEN** the bindings file names `[gate] job = "the release job a push to main wakes"`
- **THEN** every command bound by the file answers unreadable naming `[gate]`, and nothing of timber starts or reaches that job

#### Scenario: A gate table naming no key

- **WHEN** the bindings file names `[gate]` holding no key
- **THEN** publish and verify answer unreadable naming the file and `[gate]`, and nothing is written

#### Scenario: Status with a gate table

- **WHEN** the bindings file names `[gate]` and `timber status` runs
- **THEN** its channels' part is unreadable naming `[gate]`, and its record's part and the store's sync are answered from the drive's store

### Requirement: `timber follow` binds as promote does

`timber follow` SHALL be bound as `timber promote` is: the landing and
the policy as the file names them or as given, the store opened and
never made, the keeper of the drive's store, and the host's signer to
sign each move, the one `[signing]` names or else the given host key,
every other signer profile verify-only (118, C.8,
a-channel-move-is-signed-by-whoever-makes-it). Where the binding holds
no signer, follow SHALL answer absent naming `[signing]` before
anything is read.

#### Scenario: A host with no bindings file follows a publish

- **WHEN** `timber follow <version>` runs on a host with no bindings file, `beta` following each publish and the policy letting the host's name claim a promotion
- **THEN** `beta`'s move is signed by the given host key as the host's name and appended to its chain in the drive's store, and no layout is made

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
- **THEN** every provenance is made by the host's name and counts under the acceptance policy, read at that version's revision

## MODIFIED Requirements

### Requirement: Every host binds every signer profile for verify

The binding SHALL bind both signer profiles on every host: the one
`[signing]` names first, signing as its signer, and the other verify-only,
so a claim made by either kind of signer is told on any host whatever it
signs with (80, 92). A host whose file names no `[signing]` SHALL bind
the given host key first, signing as the host's name, for publish,
promote and follow, and both profiles verify-only for every other
command.

#### Scenario: A host key host

- **WHEN** a host whose `[signing]` names a host key is bound for verify
- **THEN** the signers bound are the host key, signing as its signer, and then the key service signer, verify-only

#### Scenario: A key service host

- **WHEN** a host whose `[signing]` names a KMS key ARN is bound for publish
- **THEN** the binding's signer is that ARN, and the signers bound are the key service signer bound to that key, and then the host key, verify-only

#### Scenario: A host that names no signer, publishing

- **WHEN** a host whose file names no `[signing]` is bound for publish
- **THEN** the binding's signer is the host's name, and the signers bound are the given host key, signing as it, and then the key service signer, verify-only, and no key is read or made in binding them

#### Scenario: A host that names no signer, following

- **WHEN** a host whose file names no `[signing]` is bound for follow
- **THEN** the binding's signer is the host's name, and the signers bound are the given host key, signing as it, and then the key service signer, verify-only

#### Scenario: A host that signs nothing

- **WHEN** a host whose file names no `[signing]` is bound for verify
- **THEN** both signer profiles are bound verify-only, and nothing is read, made or reached in binding them

#### Scenario: A key service host asking status

- **WHEN** a host whose `[signing]` names a KMS key ARN is bound for status
- **THEN** both signer profiles are bound verify-only, the key service profile reaching no service, and the binding names no signer

### Requirement: A host with no bindings file is bound to the given profiles

A host with no bindings file SHALL be bound, for every command that
reads one, status among them, as if its file were empty: the store, the
landing and the signer each bound to its given binding, the keeper to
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

### Requirement: Apply binds the host's signer to sign its report

`timber apply` SHALL bind the host's signer to sign, the one `[signing]`
names or the given host key where the file names none, as publish and
promote bind it (118, C.8). It SHALL sign only the report of an apply
that converged, and never a move of a channel (11, 64,
an-after-channel-moves-only-to-what-every-environment-last-reported).
Every other signer profile SHALL be bound verify-only.

#### Scenario: A host with no bindings file applies

- **WHEN** a host with no bindings file applies an environment that converges
- **THEN** its report is signed by the given host key, made on first use, and named as given in the answer

#### Scenario: Nothing converged

- **WHEN** apply is refused before the target is asked
- **THEN** nothing is signed

#### Scenario: A channel that comes after the environment

- **WHEN** a host applies `first`, which converges, and `second` comes after `first`
- **THEN** the report alone is signed, and `second`'s chain holds no new promotion

## REMOVED Requirements

### Requirement: The file names what tells the gate

**Reason**: No gate is told. A channel move is signed by whoever makes
it, and the move the policy makes is a step of main's CI job of its own
(a-channel-move-is-signed-by-whoever-makes-it,
the-core-starts-nothing-after-an-offer-or-a-landing).

**Migration**: Drop `[gate]` from the bindings file: one that writes it
is unreadable (host-bindings, "A file that writes `[gate]` is
unreadable"). Main's CI job runs `timber follow <version>` after its
publish (policy-moves, "The policy's move on a publish moves each
channel that follows each publish").

### Requirement: A file naming no teller binds the host's own publish to tell its gate

**Reason**: No gate is told, so a file has no teller to name or leave
out (a-channel-move-is-signed-by-whoever-makes-it).

**Migration**: A file with no `[gate]` binds as before, and its publish
moves no channel (host-bindings, "A laptop with nothing written
publishes and moves no channel"). The policy's move is `timber follow`
(policy-moves).

### Requirement: A laptop with nothing written publishes and moves beta

**Reason**: A publish moves no channel, on a laptop or anywhere
(publish-offers-only-what-the-verdicts-name-and-moves-nothing,
offering-is-never-trusting).

**Migration**: host-bindings, "A laptop with nothing written publishes
and moves no channel". `beta` moves at `timber follow`, signed by one of
its promoters (policy-moves, "The policy's move is signed by one of the
channel's promoters").

### Requirement: The gate table names what tells the gate after an apply

**Reason**: Apply moves no channel and tells nothing after its report
(an-after-channel-moves-only-to-what-every-environment-last-reported).

**Migration**: A channel an `after` makes moves at `timber follow` with
no version (policy-moves, "The policy's move on reports moves each
channel an after makes"); a `[gate]` table is unreadable (host-bindings,
"A file that writes `[gate]` is unreadable").

### Requirement: A gate table timber cannot read is unreadable

**Reason**: Every `[gate]` table is now unreadable, whatever it holds.

**Migration**: host-bindings, "A file that writes `[gate]` is
unreadable".
