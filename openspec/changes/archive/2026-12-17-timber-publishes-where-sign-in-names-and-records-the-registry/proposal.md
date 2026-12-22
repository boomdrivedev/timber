# Proposal

## Why

An account now names one registry for all its drives, and each drive
publishes under its own path in it. A job learns that registry only
from the cloud at sign-in, and no variable, workflow or file names it
(`timber-binds-the-registry-of-the-checkouts-drive@172500e05fa2`). An
owner can name another registry at any time, so one drive's versions
can sit in two registries. Each version stays where it was published,
and its publish record is the one place that names that registry
(`a-published-version-stays-where-it-was-published@34e1ca977684`).
Today every command binds the store that the host's file names, for
every drive. Every reader reads a version from that store, and each
later claim is attached there.

Sources: `a-published-version-stays-where-it-was-published@34e1ca977684`,
`timber-binds-the-registry-of-the-checkouts-drive@172500e05fa2`,
`an-outside-registry-is-reached-with-the-callers-own-credential@3432175d8f90`.

## What Changes

- **An account's drive in a job publishes to the registry that its
  sign-in names.** The cloud's 200 answer to a job's trade at
  `/ci/v1/sync-token` names the drive's registry, `<host>/<path>`, or
  says that the drive has none. publish, rebuild, push,
  `push --left` and prune bind that registry for an account's drive
  in a job. Each of them reaches its store in binding to make the
  trade. Where the account names no registry, the publish is refused,
  naming the drive and the account's setting. Where the answer says
  nothing of a registry, the publish is unreadable, naming the cloud.
- **The host's file names a store only for drives of no account.**
  `[store]`, and the given layout in its place, bind the drive `local`
  and, outside a job, a drive that no account's `host.toml` names. For
  an account's drive, the file's `[store]` is not read. timber reads no
  registry variable.
- **An attached host binds no registry for an account's drive yet.**
  The host's sign-in is weir's, and its answer names no registry. So
  outside a job, the commands that write an account's drive's registry
  are unreadable, naming the drive. Nothing is written to any registry.
- **The publish record names where the version went.** The `store` of
  each `Published` event is already the binding's name of the store,
  `registry <host>/<root>` or `layout <path>`, beside the index's
  digest. It now names the sign-in's registry for an account's drive.
  No schema changes.
- **Each reader reads a version in the store its record names.** A
  channel's move asked, signed or made by the policy, an apply, the
  targets an apply hands a version to (the GitHub release target among
  them), and verify each take the version's record in the drive's store.
  They open the store that the record names for the checkout's
  repository, and read the version's index there. They never read it
  from the account's current registry. Where the drive's store holds no
  record of the version, a drive of no account reads the bound store as
  before. An account's drive answers absent, naming the version.
- **A store that no longer serves the version refuses the move.** A
  channel's move, and an apply, to a version whose recorded store
  answers its index absent is refused and recorded, naming that store
  and the index.
- **A later claim goes only beside its digest, in the version's
  store.** A promotion's claim, and an installation's report, are
  attached beside the index they are about, in the store that the
  version's record names. The channel's name is moved in the store of
  the version it names. Where that store takes no write, its refusal,
  naming it, is the answer. Nothing is written to another store.
- The site's stores and self-hosting pages say where a drive's store
  comes from and where a version is read. The choices in this change
  stay in its design, and serve the accepted registry claims.

Out of scope, each waiting on another change:

- The cloud's answer that names the registry: boomdrive-cloud's change
  `the-account-names-its-registry-and-sign-in-gives-it`, held for now.
  This change reads the form that its design names. Until the cloud
  gives that form, a job's publish for an account's drive is
  unreadable, naming the cloud.
- An attached host's registry: the host's sign-in answer is decoded by
  weir from the published `calls/host` schema, which refuses a field it
  does not know. It needs a `calls/host` version from the cloud that
  names the registry, and weir handing it to the tool. A later timber
  change takes it from there.
- timber's own workflows. `ci.yml`'s publish job runs timber v0.16.1
  and writes `[store] registry` from the variable `TIMBER_REGISTRY`. The
  chore that moves its pin to a release of this change drops the
  variable and the table. That chore waits on that release and on the
  cloud's change in production. `sluice.yml`'s push passes `registry` to
  timber-action's push step. Dropping that input is timber-action's
  change.
- A follow between drives, and a follower's own credential: the cloud's
  and headwater's. timber has no such follow yet.
- Consumer layouts. `timber sync` and the serving process read other
  repositories' artifact names, which no record of the drive names.
  They keep reading through the host's file's store or the given
  layout.
- Credentials. A registry's credential is still the host's, reached at
  use. In a job, the job's workflow gives the job's own token for its
  forge's registry. A registry that refuses is answered in its own
  words, naming it.

## Capabilities

### New Capabilities

- `version-stores`: where a drive's version is read and where a later
  claim about it is written. That is the store that its publish record
  names, opened for the checkout's repository. It also covers what a
  reader answers where the drive's store holds no record, or where the
  recorded store does not serve the version.

### Modified Capabilities

- `host-bindings`: the file's `[store]` and the given layout bind only
  a drive of no account. An account's drive binds its sign-in's
  registry in a job and no registry on an attached host. timber reads
  no registry variable.
- `ci-job-sync`: the job's trade answer names its drive's registry, or
  says that the drive has none.
- `drive-store`: a `Published` event names the store that the version
  was published to, as its binding names it.
- `host-record`: the same, for the host's record of each publish.
- `move-checks`: a check finds the version by its record, and reads its
  index in the recorded store.
- `promotion`: a promotion finds its version by its record, and moves
  the channel's name in the store of the version it moves to.
- `installation-apply`: apply hands the target the version's recorded
  store with the verified version.
- `github-release-target`: apply reads the index, the notes and the
  assets in the version's recorded store. current finds the latest
  release's version by its record.
- `attestation-verification`: verify finds the version by its record.

## Impact

- Code:
  - `crates/timber/src/profiles/drive_store/drive/job.rs`: the
    answer's registry.
  - `crates/timber/src/bindings/mod.rs`: which store each command binds
    for which drive.
  - `crates/timber/src/profiles/store/mod.rs`: opening a recorded
    store.
  - `crates/timber-seams`: a `Stores` seam, a field of `Seams`, the
    store on `Verified`, and two `Why`s.
  - `crates/timber-core`: a `stored` module, and its use in `check`,
    `promotion`, `follow`, `after`, `apply` and `verify`.
  - `crates/timber/src/profiles/target/`: each target reads by
    `Verified`'s store.
  - `crates/timber-fakes`: named fake stores.
  - `crates/timber-conformance`: a world with two stores.
- No event, schema, table or protocol of the serving process changes.
- Site: `guides/integrations/stores.mdx`, `guides/self-hosting.mdx`.
  Nix: the `settings.store` option's description in
  `nix/modules/options.nix`.
- Boom: no claim. The design cites the accepted registry claims:
  `timber-binds-the-registry-of-the-checkouts-drive@172500e05fa2`,
  `a-published-version-stays-where-it-was-published@34e1ca977684` and
  `a-change-of-registry-takes-effect-at-the-next-publish@e9edcb58c069`.
- Landing order: a timber release of this change fails each job's
  publish for an account's drive until the cloud's answer names the
  registry. So the cloud's change goes to production before any
  workflow pins that release.
