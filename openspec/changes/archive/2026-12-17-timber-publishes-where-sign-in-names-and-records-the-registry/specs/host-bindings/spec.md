# Spec Delta

## MODIFIED Requirements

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

### Requirement: The given store is the layout in the data directory

Where the file leaves out `[store]`, the store of a drive of no account
SHALL be the layout at `$XDG_DATA_HOME/timber/layout`, or
`~/.local/share/timber/layout` (C.2).

#### Scenario: No data directory set

- **WHEN** `XDG_DATA_HOME` is unset and the file names no `[store]`
- **THEN** the store is the layout at `~/.local/share/timber/layout`

## ADDED Requirements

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
answer names (`ci-job-sync`), as `[store] registry` binds a registry.
Each SHALL reach the drive store in binding, so that its trade is made,
and SHALL read no `[store]` of the file.

#### Scenario: A job's publish

- **WHEN** a job of the drive `d1` publishes from a checkout whose `origin` is `https://github.com/Acme/Site.git`, and its trade answer names `localhost:5000/acme/shop`
- **THEN** publish puts its bytes into the repository `acme/shop/acme/site`, and records the store `registry localhost:5000/acme/shop`

#### Scenario: A job's push

- **WHEN** a job of the drive `d1` runs `timber push`, and its trade answer names `localhost:5000/acme/shop`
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

Where a job's trade answer names no registry, or one that is not a
registry host followed by a root's path, each command that binds an
account's drive to its registry SHALL answer unreadable. It SHALL name
the cloud's origin, and the value where there is one. Nothing SHALL be
built or written.

#### Scenario: A cloud before the registry

- **WHEN** a job of the drive `d1` publishes, and its trade answer holds no `registry`
- **THEN** publish answers unreadable naming the cloud's origin and that it names no registry, and nothing is built, put or tagged

### Requirement: An attached host binds no registry for an account's drive

Outside a GitHub Actions job, for a drive that an account's `host.toml`
names, publish, rebuild, push, `push --left` and prune SHALL read no
`[store]` of the file. Each SHALL answer unreadable, naming the drive and
saying that the host's sign-in names no registry. This SHALL come before
anything is built or written.

#### Scenario: A host attached to the drive's account

- **WHEN** an account's `host.toml` names the drive `d1`, the file names `[store] layout = "/srv/timber"`, and publish runs for `d1` outside a job
- **THEN** publish answers unreadable naming `d1` and the host's sign-in, and nothing is written into `/srv/timber`

### Requirement: A reader of an account's drive binds no store

For an account's drive, promote, follow, apply, verify and status SHALL
bind no store of the file, and none of the sign-in. Their bound store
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

No setting of the process SHALL name a store or a registry. A job's
registry SHALL be its trade answer's alone, and `TIMBER_REGISTRY`, or
any other variable, SHALL change no binding.

#### Scenario: A job that sets TIMBER_REGISTRY

- **WHEN** a job of the drive `d1` sets `TIMBER_REGISTRY` to `localhost:5000/other`, and its trade answer names `localhost:5000/acme/shop`
- **THEN** publish writes under `localhost:5000/acme/shop`, and nothing under `localhost:5000/other`

