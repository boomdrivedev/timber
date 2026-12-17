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
audience, and send it as the bearer of `POST <origin>/ci/v1/sync-token`
with the body `{ "store": "timber_<drive>" }`, taking the answer's token,
store and end as the store's sync token. timber SHALL trade only where
the sync holds no token or the one it holds is due, and SHALL ask a new
identity token for each trade.

#### Scenario: A trade given

- **WHEN** in a job of drive `d1`, the sync of `timber_d1` asks a token, and the cloud answers 200 with a token, `timber_d1` and an end fifteen minutes later
- **THEN** the job's token endpoint was asked once, with the cloud's origin as its audience; the cloud was sent its token as the bearer and the body `{ "store": "timber_d1" }`; and the sync holds the cloud's token for `timber_d1` until that end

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
be read from its source before its first act on it. `publish`,
`rebuild`, `promote`, `follow`, `apply` and `policy` SHALL wait so
before they read or write anything else. The cloud's refusal of the
trade SHALL end the wait at once. A wait that ends so, or runs out,
SHALL be unreadable naming the store with the sync's words.

#### Scenario: The cloud refuses a job's publish

- **WHEN** in a job of drive `d1`, the cloud answers the trade 404 with `{ "refused": "store", "words": "No drive of yours holds this repository." }`, and `timber publish` runs
- **THEN** it exits 3 naming `timber_d1` and printing `No drive of yours holds this repository.` verbatim, and the repository holds no new tag and the bound store no new name

#### Scenario: A read on a new runner

- **WHEN** in a job, the chain of `beta` is read from a new store `timber_d1` whose sync is not connected at the read, and connects with nothing waiting within the wait
- **THEN** the chain is answered as read from the source, and not as never read

### Requirement: A job's write waits until its object takes it

In a job, each write to the store SHALL answer only once the store's
object has taken its events, waiting up to 60 seconds. The cloud's
refusal of a push SHALL end the wait at once, and the write SHALL be
unreadable naming the store, the event and the cloud's reason; past the
wait, unreadable naming the store with the sync's words.

#### Scenario: A push the cloud refuses

- **WHEN** in a job, a `Promoted` event is committed to `timber_d1` and the cloud refuses its push for a reason
- **THEN** the append is unreadable naming `timber_d1`, `v1.Promoted` and the cloud's reason, before the wait runs out

#### Scenario: A push taken

- **WHEN** in a job, a `Published` event is committed to `timber_d1`, and its sync counts one event waiting and then none
- **THEN** the record answers once none waits, and not before

### Requirement: A job's trade names its drive's registry

A trade's 200 answer SHALL be read for `registry`. It is the drive's path
in its account's registry, a registry host followed by a root's path, or
`null` where the account names none. An answer with no `registry`, or
with another value, SHALL be kept as the cloud naming no registry, with
the value. The job SHALL keep the newest answer's registry, and no
answer's registry SHALL stop the store's sync
(`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: A registry named

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": "registry.timber.dev/acme/shop"`
- **THEN** the job's registry is `registry.timber.dev/acme/shop`, and the store syncs with the token

#### Scenario: An account that names none

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": null`
- **THEN** the job's drive has no registry, and the store syncs with the token

#### Scenario: A cloud that names nothing

- **WHEN** the stand-in cloud answers a trade 200 with a token and no `registry`
- **THEN** the job's registry is the cloud naming none, and the store syncs with the token

#### Scenario: A registry of no form

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": "https://ghcr.io"`
- **THEN** the job's registry is the cloud naming none, with that value, and the store syncs with the token
