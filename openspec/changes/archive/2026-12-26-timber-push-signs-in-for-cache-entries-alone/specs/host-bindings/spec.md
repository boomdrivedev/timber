## ADDED Requirements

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

## MODIFIED Requirements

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
is not hosted, every store's credential SHALL be the host's Docker
configuration's.

#### Scenario: A hosted publish

- **WHEN** a job of the drive `d1` publishes, and its trade answer's `registry` is `{ "name": "registry.timber.dev/acme", "path": "shop", "hosted": true }`
- **THEN** publish binds `registry.timber.dev/acme/shop` and signs in there with the job's identity token for the job's cloud origin

#### Scenario: A record at the hosted registry

- **WHEN** a job's apply of the same drive reads a version whose record names `registry registry.timber.dev/acme/shop`
- **THEN** the store the record names signs in with the job's identity token, as the bound store does

#### Scenario: An outside registry

- **WHEN** a job's trade answer's `registry` is `{ "name": "ghcr.io/acme-inc", "path": "shop", "hosted": false }`
- **THEN** no store of the binding signs in as the job, and each reaches its credential through the Docker configuration

## REMOVED Requirements

### Requirement: An attached host binds no registry for an account's drive

**Reason**: The host's sign-in names the drive's registry.

**Migration**: None. The commands that answered unreadable bind the
registry that the cloud names.
