# Design

## Context

See proposal.md for why. The design rests on three accepted claims:
`timber-binds-the-registry-of-the-checkouts-drive@172500e05fa2`, its
outcome points 3, 4 and 5;
`a-published-version-stays-where-it-was-published@34e1ca977684`, its
readers and its later attestation; and
`an-outside-registry-is-reached-with-the-callers-own-credential@3432175d8f90`,
point "A job", whose refusal naming the registry the registry profile
already gives.

What stands on the branch (main at `88c6fcd7`):

- **One store per binding.** `bindings::bind_in` picks the file's
  `[store]`, else the given layout at `<data>/timber/layout`
  (`profiles::store::given`), for every drive alike. A registry is bound
  for the checkout's repository, under `<root>/<owner>/<name>`. The
  binding's `store: Source` is `profiles::store::named`'s text:
  `registry <host>/<root>` or `layout <path>`. `timber policy` binds an
  `Unopened` store named `unbound`, which answers every act with one
  error.
- **A drive's account.** Outside a job, `Accounts::naming` finds the
  first `host.toml` that names the drive, and `local` never matches. In a
  job, every drive but `local` syncs by the job's identity. publish,
  rebuild, promote, follow, apply and policy call `Client::reach` in
  binding. push, `push --left`, prune, verify, sync and status do not.
- **The job's trade.** `job.rs`'s `JobTokens::trade` posts
  `/ci/v1/sync-token`, and decodes the 200 answer into
  `Traded { token, store, expires_at }`. serde ignores a field it does
  not know there. The trade runs inside weir's sync, through `Tokens`,
  and nothing of its answer reaches the binding.
- **An attached host's sign-in** is weir's. `AttachedTokens` decodes
  `calls/host` answers with `deny_unknown_fields`, and no answer names a
  registry.
- **The record.** `timber_seams::Publish` carries `index: Digest` and
  `store: Source`. The live drive store writes the store's text into
  `v1.Published.store` and the `publishes.store` column. It reads it back
  as `Source(Store, <text>)`, and drops the row's `repository`.
  `DriveStore::published(component)` answers every publish of a
  component. No lookup by version exists.
- **The readers.** `check::Judging::read` reads `seams.store`. With
  `Subject::Named` it first resolves the version's name there, and with
  `Subject::At` it reads a given index. promote, follow, `after`
  (follow on reports), `--signed`, apply and verify all read the one
  bound store. `promotion::mirror` attaches each chain claim beside its
  index, and `repair::follow` moves the channel's name, both in the bound
  store. apply attaches its report there. Each target gets a store of
  its own from `profiles::target::bound`'s closure, the same `[store]`.
  The GitHub release target's `running` resolves the latest release's
  tag in it.
- **The fakes.** `Fakes` binds one `FakeStore`, and every fake answers
  as `Source(Store, "fake")`. `FakeWorld` records each publish with
  that store.

## Goals / Non-Goals

**Goals:**

- A job's command for an account's drive writes only to the registry
  that the cloud's answer to its trade names. It writes nothing where
  the account names none, or where the cloud says nothing of one.
- Each version is read, its later claims attached, and its channel's
  name moved, in the store that its record names, whatever the drive
  binds now.
- An existing record reads as it was written. No schema, event, table
  or protocol of the serving process changes.

**Non-Goals:**

- An attached host learning its registry: the cloud's `calls/host`
  version and weir come first.
- A follow between drives, a follower's credential, and consumer
  layouts (`timber sync`, the serving process's pages).
- Any credential. A registry's credential is still the host's, reached
  at use.
- timber's own workflows, and timber-action's inputs.

## Decisions

### 1. The job's registry is the trade answer's `registry`

`Traded` gains `registry`, read into the job's registry, which has three
values. `Named(Registry)` holds a string that `Registry::new` takes,
`<host>/<path>`, the drive's whole path in its account's registry, such as
`registry.timber.dev/acme/shop`. `None` holds `null`: the account names no
registry. `Unnamed(Option<String>)` holds no key, or a value that is not a
registry, with the value. `JobSync` holds the newest answer's value in an
`Arc<Mutex<_>>` that `JobTokens` writes at each 200. A command binds once,
from the value after `Client::reach`, so a later trade in the same
command moves no bound store. No answer's registry fails the trade. The
store's sync stands whatever the registry.

The cloud's change `the-account-names-its-registry-and-sign-in-gives-it`
owns the answer. This is the form timber reads. The cloud's design takes
it, or this reader moves with it: one function and its tests.

- Not taken: two fields, the account's registry and the drive's path.
  timber would then hold the cloud's rule for joining them.
- Not taken: a call of its own, such as `/ci/v1/registry`. It is a
  second identity token and a second round trip for every command, and
  the claim says that the sign-in names the registry.

### 2. Which store each command binds, by its drive

A drive of no account is `local`, or, outside a job, a drive that no
account's `host.toml` names. This is `Client`'s `synced` test, and in a
job every drive but `local` is an account's.

| command | drive of no account | account's drive, in a job | account's drive, attached host |
|---|---|---|---|
| publish, rebuild, push, `push --left`, prune | the file's `[store]`, else the given layout | the answer's registry, decision 3 | unreadable, decision 3 |
| promote, follow, apply, verify, status | the file's `[store]`, else the given layout, read only where a version has no record | an empty store, `Unopened`, named `unbound` | the same |
| sync, the serving process | the file's `[store]`, else the given layout | the same | the same |
| policy | `unbound`, as today | the same | the same |

For an account's drive, the file's `[store]` is not read. A file that
binds other drives keeps working on a host that also runs an account's
drive. In a job, push, `push --left` and prune now call `Client::reach` in
binding as publish does, for an account's drive alone, so that a trade
is made. The bound `Source` of an account's drive is the answer's
registry, named as `[store] registry` names one:
`registry <host>/<path>`. So the record, the host's record and status
name it as they name the file's.

sync and the serving process read artifact names in the `artifact/` and
`upstream/` spaces of other repositories' versions. No record of the
drive names them, so they keep the host's store. That store is the
consumer's, not the drive's registry. This case is named in the claim
of decision 12.

- Not taken: every command binds the drive's registry. The readers
  would then hold the account's current registry, which
  `a-published-version-stays-where-it-was-published` forbids them to
  read a version from.
- Not taken: refuse a file that names `[store]` while an account's drive
  is bound. A host's one file binds its drives of no account too.

### 3. The answers that bind nothing

- **`None`, the account names none.** The bound store and its roots
  are `Unopened`. They answer each act refused with a new
  `Why::NoRegistry { drive }`: "the account of the drive `d1` names no
  registry; an owner names one in the account's settings". publish reads
  its root after the landing check and before anything is built, so the
  core answers the publish refused there. The refusal goes through
  `refused::recorded`, so the drive store records it as a refused
  publish. push, `push --left`, prune and rebuild meet it at their first
  store act, and write nothing.
- **`Unnamed`, the cloud names none.** The binding answers unreadable,
  naming the cloud's origin and the value where there is one, before any
  store is bound.
- **An attached host.** The binding answers unreadable naming the drive:
  "the registry of the drive `d1` is its account's, which this host's
  sign-in does not name". Nothing is opened.
- Not taken, for an attached host: bind the file's `[store]` until the
  host's sign-in names one. That is option 2 of
  `timber-binds-the-registry-of-the-checkouts-drive`, which the person
  did not take.
- Not taken, for an attached host: the given layout. The account's
  versions would sit on one host's disk, where its jobs and other hosts
  cannot read them, which is the reason option 2 was not taken.

### 4. The record keeps its `store` text

The record's `store` is already the binding's name of the store, beside
`index`. For an account's drive it is now the answer's registry, and
nothing else of the event changes. No new `Published` version is made.

- Not taken: a `Published` version with a `registry` field. That is a
  store schema version, which holds the bolt off main until every tool's
  release has shipped. The text already names the store.

### 5. A record's store is opened through a `Stores` seam

`timber-seams` gains
`trait Stores { fn open(&self, store: &Source) -> SeamResult<Box<dyn Store>>; }`,
and `Seams` gains `stores: Box<dyn Stores>`.

- **The live one,** `profiles::store::Recorded`, reads `registry <x>`
  and `layout <p>`, the forms that `named` writes. It binds each as
  `profiles::store::bind` binds a `[store]` of that key, for the
  binding's repository, with `make` false, so it makes no repository.
  Any other text answers unreadable, naming it.
- **The fakes',** `FakeStores`, map a name to a `FakeStore`, and the
  binding's own store answers as `fake`. A test adds `first` and
  `second`, each answering as its own name.
- The store is opened for the checkout's repository, as every store is
  bound. The row's `repository` stays unread.
- Not taken: read back the record's repository. A record from before a
  repository moved would open the root it left, which answers where it
  went.

### 6. A version's record is found by the core's `stored` module

`timber-core/src/stored.rs` answers
`Stored { index: Digest, name: Source, store: Box<dyn Store> }` in three
ways:

- `of_version(seams, component, version)`: the record whose version it
  is;
- `of_index(seams, component, index)`: the record whose index it is;
- `of_tag(seams, component, tag)`: the record whose tag it is.

Each reads `drive_store.published(component)` and opens the record's
store through `stores`. Where the drive store holds no record, it falls
back to the bound store: `of_version` and `of_tag` resolve the name
there, and `of_index` takes the index as given. A drive of no account
so reads as before records. An account's drive's bound store is
`unbound`, which answers that it holds nothing, so the answer is absent,
naming the name. The core needs no test of the drive's kind.

`check::Judging::read` takes the `Stored` value in place of
`seams.store`. `Subject::Named` goes through `of_version`, and
`Subject::At` through `of_index`. `apply`, `follow`, `after`,
`promotion` (asked, `--back`, `--signed`, the policy's move) and
`verify` call it there.

- Not taken: a lookup of one version in the drive store. `published`
  answers a component's list from the store's table, and the list is
  short. A lookup is a later optimisation, which changes no answer.

### 7. A recorded store that does not serve the version

Where the record's store answers the index `Absent`, the move and the
apply are refused with a new `Why::Unserved { store, index }`: "the
store `<name>` serves no `<index>`, which the version's record names".
The refusal goes through `refused::recorded`, as a refused promotion, a
refused policy's move or a refused apply. An unreadable answer stays the
store's own, which names it. verify writes nothing and answers the
store's absent, naming it. The GitHub target's current answers unread
with the store's words.

### 8. Later claims and the channel's name go to the version's store

`promotion::mirror` attaches each claim of the chain beside its
`to.index`, in `of_index(to.index)`'s store. It moves the channel's name
with `repair::follow` in the head's version's store. apply attaches its
report, and the newest report that it re-attaches, in the head's
version's store. Each failure stays where it is reported today, beside
the promotion (`Promoted.store`) or in `Applied.report`, with the
store's words, which name it. Nothing is retried in another store.

### 9. Targets read by `Verified`'s store

`Verified` gains `store: Source`, which `Verified::new` takes, and which
the core fills from the head's record. `profiles::target::bound` takes the
binding's `Stores` in place of the store closure. Each code target and
each adapter opens `stores.open(verified.store())` in `apply`, and reads
`file_artifact::index` and `bytes` there. The GitHub release target is
also built with the binding's `Client`, a clone, and its bound store.
Its `running` finds the latest release's version with `stored::of_tag`.

- Not taken: change `Target::current` and `report` to take a lookup from
  the core. That is every target's signature, for one target's need.

### 10. Two stores in the fakes and the conformance suite

`Fakes` binds `FakeStores` beside its store. `FakeWorld` gains a way to
publish into a store named other than `fake`: its record names that
store, and its bytes go there. The groups of `version-stores` run on two
named stores, and every other group keeps one.

### 11. The site and the nix option

`guides/integrations/stores.mdx` says how a store is bound: the file's
`[store]` binds a drive of no account; an account's drive in a job binds
its sign-in's registry, and on an attached host none yet; each version
is read where its record names. `guides/self-hosting.mdx`'s bindings
section says the same. Its publish workflow, which sets `TIMBER_DRIVE`,
writes no `[store]`. `nix/modules/options.nix`'s `settings.store` says
that it binds drives of no account.

### 12. The claims these decisions serve

Decisions 1, 2, 3, 5, 6, 7, 8 and 9, with the paths not taken, are
timber's construction choices. They stay in this design
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work@4d6946a8e551`).
They serve the accepted registry claims:
`timber-binds-the-registry-of-the-checkouts-drive@172500e05fa2`,
`a-published-version-stays-where-it-was-published@34e1ca977684` and
`a-change-of-registry-takes-effect-at-the-next-publish@e9edcb58c069`.

## Risks / Trade-offs

- [The cloud's change names the registry in another form] → The reader
  is one function in `job.rs` and its tests. The final report of this
  stage names the form for the planner to hand the cloud's propose.
- [A release of this change runs a job's publish before the cloud names
  the registry] → The publish is unreadable, naming the cloud, and
  writes nothing. timber's own `ci.yml` pins v0.16.1 until the chore
  that moves it, after the cloud's change is in production.
- [An attached host can no longer publish for an account's drive] →
  This is named in the proposal. No host binds one today: deneb's file
  binds nothing, and publishes run in jobs. A later change takes the
  host's sign-in.
- [A record names a layout on another host] → The reader answers
  unreadable, naming the path, which is the truth about where the
  version is.
- [Test fixtures write `registry, <x>` with a comma] → No live record
  does: `named` writes no comma. A fixture that a reader opens is
  written in `named`'s form, or answers unreadable as decision 5 says.
- [An account's drive's version from before the drive store] → It
  answers absent. `timber rebuild` records what the account's registry
  now holds.

## Migration Plan

- No data moves. Each existing record already names the store that its
  version went to, in `named`'s form.
- Order:
  1. The cloud's change goes to production.
  2. A timber release of this change follows.
  3. timber's `ci.yml` chore moves its pin and drops `[store]` and
     `TIMBER_REGISTRY`.
  4. timber-action's push step drops its `registry` input.
- Rollback: a workflow pins the release before this one. Records
  written meanwhile name the sign-in's registry, and the older release
  reads the host's store, as it did before.
