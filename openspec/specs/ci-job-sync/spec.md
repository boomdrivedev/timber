# ci-job-sync Specification

## Purpose
How a GitHub Actions job reaches its drive's timber store: the trade of
the job's identity token for a short-lived sync token at the cloud, the
cloud's refusal of it, and how a job's command holds its store and waits
for its source and its push, with no `host.toml` and no host key.

## Requirements

### Requirement: A job syncs its drive's store by its identity

In a job, a process where `GITHUB_ACTIONS` is `true`, the store of a
drive other than `local` SHALL sync with its object at the cloud's
address, as the principal `job:gh-repo-<GITHUB_REPOSITORY_ID>`, with the
sync tokens that timber trades for the job's identity token. timber
SHALL read no `host.toml`, read and make no host key, and keep each token
in its memory alone
(`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`).

#### Scenario: A job on a runner that holds a host.toml

- **WHEN** in a job whose repository id is `7`, an account's `host.toml` names the drive `d1`, and the store `timber_d1` is opened
- **THEN** its backend is the cloud's object at the cloud's address, synced as `job:gh-repo-7` with the tokens timber trades, and not the object that `host.toml` names

#### Scenario: The drive local in a job

- **WHEN** in a job, `timber_local` is opened and a publish is recorded in it
- **THEN** the store has no backend, and no identity token is asked and no trade is made

#### Scenario: No token on disk

- **WHEN** in a job, `timber_d1` syncs with a token that timber traded
- **THEN** no file under timber's state folder or the job's home holds the token or the identity token

### Requirement: The cloud's address is TIMBER_CLOUD, else timber's cloud

In a job, the cloud's address SHALL be the origin of `TIMBER_CLOUD`,
else `https://app.timber.dev`. Where the drive is not `local`, an address
that is not an `https` origin, or an `http` origin on a loopback host,
SHALL refuse the command naming `TIMBER_CLOUD` and the address before
anything is read.

#### Scenario: No TIMBER_CLOUD

- **WHEN** in a job that sets no `TIMBER_CLOUD`, the store `timber_d1` is opened
- **THEN** its backend is the cloud's object at `https://app.timber.dev`

#### Scenario: An address over plain http

- **WHEN** in a job, `TIMBER_CLOUD` is `http://cloud.example` and `timber status --drive d1` runs
- **THEN** it is refused naming `TIMBER_CLOUD` and `http://cloud.example`, and no store is opened

### Requirement: Each trade asks a new identity token for the cloud's address

Each trade SHALL ask the job's ID token with the cloud's origin as its
audience, and send it as the bearer of `POST <origin>/ci/v2/sync-token`
with the body `{ "store": "timber_<drive>" }`, taking the answer's token,
store and end as the store's sync token. timber SHALL trade only where
the sync holds no token or the one it holds is due, and SHALL ask a new
identity token for each trade.

#### Scenario: A trade given

- **WHEN** in a job of drive `d1`, the sync of `timber_d1` asks a token, and the cloud answers 200 with a token, `timber_d1` and an end fifteen minutes later
- **THEN** the job's token endpoint was asked once, with the cloud's origin as its audience; the cloud was sent its token as the bearer of `POST /ci/v2/sync-token` and the body `{ "store": "timber_d1" }`; and the sync holds the cloud's token for `timber_d1` until that end

#### Scenario: Two trades

- **WHEN** a job's sync trades, and trades again once its token is due
- **THEN** the job's token endpoint was asked twice, and each trade sent the identity token of its own ask

### Requirement: The cloud's refusal of a trade is kept with its words

An answer to a trade, other than 200, whose body is `{ refused, words }`
SHALL be the cloud's refusal, naming its status, its check and its words
verbatim, which the store's sync keeps as its token refusal. Any other
failure of a trade SHALL fail its own connection alone
(`a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour`).

#### Scenario: A repository the drive does not hold

- **WHEN** the cloud answers a trade 404 with `{ "refused": "store", "words": "No drive of yours holds this repository." }`
- **THEN** the store's sync keeps a token refusal that names `404`, `store` and `No drive of yours holds this repository.` verbatim

#### Scenario: The cloud busy

- **WHEN** the cloud answers a trade 503
- **THEN** the store's sync keeps no token refusal, and its last error names the answer

### Requirement: A job that gives no identity token reaches no store

In a job where `ACTIONS_ID_TOKEN_REQUEST_URL` or
`ACTIONS_ID_TOKEN_REQUEST_TOKEN` is not set, as in a job without the
`id-token: write` permission, each act on the store of a drive other
than `local` SHALL be unreadable naming the store and the setting not
set, and no store SHALL be opened.

#### Scenario: A job without the permission

- **WHEN** in a job that sets no `ACTIONS_ID_TOKEN_REQUEST_URL`, the chain of `beta` is read from `timber_d1`
- **THEN** it is unreadable naming `timber_d1` and `ACTIONS_ID_TOKEN_REQUEST_URL`, and the folder `stores/timber_d1/` is not made

### Requirement: A job's command holds its store alone

In a job, a command SHALL open its drive's store alone, with the job's
sync, for its own length, and SHALL neither ask nor start the serving
process. It SHALL wait its turn for a store that another command holds,
as a command that opens a store alone waits.

#### Scenario: A write in a job

- **WHEN** in a job, no serving process answers, and a promotion is appended to `beta` in `timber_d1`
- **THEN** the command holds `timber_d1` alone with the job's sync, and no serving process is started or asked

### Requirement: A job's command reaches its store before it acts

In a job, a command SHALL wait up to 60 seconds for its drive's store to
be read from its source, its copy caught up, before its first act on it:
`publish`, `rebuild`, `promote`, `follow`, `apply` and `policy` before
they read or write anything else. The cloud's refusal of the trade SHALL
end the wait at once. A wait that ends so, or runs out, SHALL be
unreadable naming the store with the sync's words, never absent.

#### Scenario: The cloud refuses a job's publish

- **WHEN** in a job of drive `d1`, the cloud answers the trade 404 with `{ "refused": "store", "words": "No drive of yours holds this repository." }`, and `timber publish` runs
- **THEN** it exits 3 naming `timber_d1` and printing `No drive of yours holds this repository.` verbatim, and the repository holds no new tag and the bound store no new name

#### Scenario: A read on a new runner

- **WHEN** in a job, a first job moved `beta` in `timber_d1`, and a second job on a new runner reads the chain of `beta` from its new store `timber_d1`, whose sync connects with nothing waiting before its first pull has had the object's answer, and whose copy takes the move within the wait
- **THEN** the chain is answered as read from the source once the copy has caught up, holding the first job's move, and never absent or empty before it

#### Scenario: A new runner's copy still behind past the wait

- **WHEN** in a job, a first job moved `beta` in `timber_d1`, and a second job's new store `timber_d1` connects with nothing waiting and its first pull has no answer for the whole wait
- **THEN** the read of `beta` is unreadable naming `timber_d1` and saying that its copy has not caught up with its object, and never absent

### Requirement: A job's store is as last read while its own event is on its way

The wait before a job's first act SHALL count as a read of the store from
its source, and its moment SHALL be kept. A later read, while an event of
the job's own waits to go, SHALL be answered as last read at the newest
such moment with the sync's words, and SHALL NOT be unreadable.

#### Scenario: A read after a first write that the object is slow to take

- **WHEN** a job has reached `timber_d1`, its first act writes an event that the object has not taken when the write's wait runs out, and the job then reads the store
- **THEN** the read is as last read at the moment that the job reached the store, saying that `timber_d1` holds 1 events that its object has not taken

### Requirement: A job's write waits until its object takes it

In a job, each write to the store SHALL answer only once the store's
object has taken its events, waiting up to 60 seconds. The cloud's
refusal of a push SHALL end the wait at once, and the write SHALL be
unreadable naming the store, the event and the cloud's reason; past the
wait, unreadable naming the store with the sync's words. The sync SHALL
go on for the command's whole length, also while the command waits or
does something else.

#### Scenario: A push taken after the wait

- **WHEN** in a job, the object takes the end of a deploy only after the write's wait ran out, while the apply sleeps between two looks at its store
- **THEN** the next look reads the store from its source, and the object holds the end

#### Scenario: A push the cloud refuses

- **WHEN** in a job, a `Promoted` event is committed to `timber_d1` and the cloud refuses its push for a reason
- **THEN** the append is unreadable naming `timber_d1`, `v1.Promoted` and the cloud's reason, before the wait runs out

#### Scenario: A push taken

- **WHEN** in a job, a `Published` event is committed to `timber_d1`, and its sync counts one event waiting and then none
- **THEN** the record answers once none waits, and not before

### Requirement: A job's trade names its drive's registry

A trade's 200 answer SHALL be read for `registry`: an object of the
registry's `name`, the drive's `path` in it and `hosted`, and no other
field, whose `<name>/<path>` is a registry host and a root's path; or
`null` where the drive has none. An answer with no `registry`, or
another value, SHALL be kept as the cloud naming no registry, with the
value. The job SHALL keep the newest answer's, and no answer's registry
SHALL stop the store's sync
(`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: A registry named

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": { "name": "ghcr.io/acme-inc", "path": "shop", "hosted": false }`
- **THEN** the job's registry is `ghcr.io/acme-inc/shop`, not hosted, and the store syncs with the token

#### Scenario: An account that names none

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": null`
- **THEN** the job's drive has no registry, and the store syncs with the token

#### Scenario: A cloud that names nothing

- **WHEN** the stand-in cloud answers a trade 200 with a token and no `registry`
- **THEN** the job's registry is the cloud naming none, and the store syncs with the token

#### Scenario: A registry of no form

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": "registry.timber.dev/acme/shop"`, a string, or an object that lacks `hosted`, holds a field more, or whose `name` is `https://ghcr.io`
- **THEN** the job's registry is the cloud naming none, with that value, and the store syncs with the token

#### Scenario: The cloud's own registry

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": { "name": "registry.timber.dev/acme", "path": "shop", "hosted": true }`
- **THEN** the job's registry is `registry.timber.dev/acme/shop`, hosted, and the store syncs with the token

### Requirement: A job's publish to its sign-in's registry is proven on staging, by hand

A test tagged `check-sign-in-registry` SHALL push a policy and the
workflow `timber init actions` writes, its job trading at staging's
cloud, to the default branch of a repository registered with a staging
drive. It SHALL pass only where the push's run publishes, the
publish's answer names the store `registry <name>/<path>` that the
drive's account names, and that registry serves the version's index. No
gate task SHALL run it (`no-gate-check-needs-a-persons-sign-in`).

#### Scenario: A push on staging

- **WHEN** `moon run command:sign-in-registry` runs naming a repository registered with a staging drive whose account names `ghcr.io/acme-inc`, the drive's path `shop`
- **THEN** the push's run concludes success; the publish's answer names the store `registry ghcr.io/acme-inc/shop` and a version's index; `ghcr.io/acme-inc/shop/<owner>/<name>` serves that index; and a commit that removes the files the test added is pushed

#### Scenario: A sign-in that names another registry

- **WHEN** the test runs, and the drive's account names a registry other than the one the test is told
- **THEN** it fails naming both registries, and prints the push's run

### Requirement: The sign-in check refuses to run without its settings

The check SHALL read its settings from the host's `devenv.local.nix`:
`TIMBER_TOOLS_SIGN_IN_REPOSITORY`, the repository; `TIMBER_TOOLS_SIGN_IN_REGISTRY`,
the drive's registry as the sign-in names it, `<name>/<path>`; and
`TIMBER_TOOLS_SIGN_IN_TOKEN`, the file of a token that may push to the
repository and run its actions. It SHALL refuse to run without one,
naming each that is missing, and where the repository sets no
`TIMBER_DRIVE`, naming it.

#### Scenario: Run without the settings

- **WHEN** `moon run command:sign-in-registry` runs with none of the three settings
- **THEN** it fails naming `TIMBER_TOOLS_SIGN_IN_REPOSITORY`, `TIMBER_TOOLS_SIGN_IN_REGISTRY` and `TIMBER_TOOLS_SIGN_IN_TOKEN`, and nothing reaches GitHub

#### Scenario: A repository with no drive

- **WHEN** the three settings are named, and the repository sets no variable `TIMBER_DRIVE`
- **THEN** it fails naming the repository and `TIMBER_DRIVE`, and pushes nothing

### Requirement: A job's publish to the hosted registry is proven on staging, by hand

A test tagged `check-sign-in-hosted-registry` SHALL push a policy and
the workflow `timber init actions` writes, its job trading at staging's
cloud and its step's `registry` input under the hosted registry's host,
to the default branch of a repository registered with a staging drive
whose account keeps the cloud's own registry. It SHALL pass only where
the publish's answer names that registry's store and an index. No gate
task SHALL run it (`no-gate-check-needs-a-persons-sign-in`).

#### Scenario: A push to the hosted registry on staging

- **WHEN** `moon run command:sign-in-hosted-registry` runs naming a repository registered with a staging drive whose sign-in names `registry.example.com/acme` and the path `shop`, hosted
- **THEN** the push's run concludes success, the publish's answer names the store `registry registry.example.com/acme/shop` and a version's index, and a commit that removes the files the test added is pushed

#### Scenario: A publish that lands elsewhere

- **WHEN** the test runs, and the publish's answer names a store other than the one the test is told, or the run fails
- **THEN** it fails naming the store it was told and the store or the failure the run answered, and prints the push's run

### Requirement: The hosted check refuses to run without its settings

The hosted check SHALL read its settings from the host's
`devenv.local.nix`: `TIMBER_TOOLS_HOSTED_REPOSITORY`, the repository;
`TIMBER_TOOLS_HOSTED_REGISTRY`, the drive's registry as the sign-in
names it, `<name>/<path>`; and `TIMBER_TOOLS_HOSTED_TOKEN`, the file of
a token that may push to the repository and run its actions. It SHALL
refuse to run without one, naming each that is missing, and where the
repository sets no `TIMBER_DRIVE`, naming it.

#### Scenario: Run without the hosted settings

- **WHEN** `moon run command:sign-in-hosted-registry` runs with none of the three settings
- **THEN** it fails naming `TIMBER_TOOLS_HOSTED_REPOSITORY`, `TIMBER_TOOLS_HOSTED_REGISTRY` and `TIMBER_TOOLS_HOSTED_TOKEN`, and nothing reaches GitHub

#### Scenario: A hosted repository with no drive

- **WHEN** the three settings are named, and the repository sets no variable `TIMBER_DRIVE`
- **THEN** it fails naming the repository and `TIMBER_DRIVE`, and pushes nothing
