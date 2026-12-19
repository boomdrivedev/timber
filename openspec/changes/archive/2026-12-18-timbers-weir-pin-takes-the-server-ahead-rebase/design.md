# Design

## Context

See proposal.md, Why. timber takes weir's crates `weir-resident`,
`weir-schema`, `weir-instance`, `weir-attach` and `weir-bounded` at one
revision, and LiveStore's crates at the revision that weir's workspace
names (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`).
weir's workspace names `fc59ceea` of afterthought's livestore-contrib at
both revisions, so LiveStore's pin does not move.

## Decisions

### 1. The pin moves alone, with each change the build needs

timber takes `c85d94c1` and changes its code only where weir's API
changed. Adopting the new design of drives is timber's own change, and
this change does not make it:

| weir at `c85d94c1` | timber |
|---|---|
| `store::LOCAL` and `DriveId::is_local` are gone | `open::LOCAL` is `"local"`, and `open::is_local` reads it |
| `Opening::new` takes `Folders` and `Build`, and a schema not yet built | `open::folders` and `open::build`, and `open::schema` gives the builder |
| `weir_attach::Drive` holds `stores` | each test's `host.toml` lists the store `timber` |
| `CloudSync` holds `last_answer` | each test's value gives `None` |

### 2. timber keeps `local` from every sync

weir now takes every drive's backend by one rule
(`a-drive-is-the-same-with-or-without-the-cloud`), and names no drive
`local`. timber keeps its own rule that the drive `local` never syncs
(`timber-takes-its-drive-from-drive-timber-drive-or-local`): it reads no
`host.toml` for `local`, and a job opens `local` with no sync. This
departs from `a-drive-is-the-same-with-or-without-the-cloud` as timber
departs from it at `966eb7f1`, until timber takes drives by the new
design.

- Not taken: let `local` sync by weir's rule. A `host.toml` that names a
  drive `local` would then sync timber's local store, which no
  requirement of timber's asks for.

### 3. timber's state folder is both of its folders

`open::folders` gives weir timber's state folder as the data folder and
as the state folder. weir opens a store where it lies, and makes a new
one in one of the two, so every store, synced or not, stays in
`stores/timber_<drive>/` of timber's state folder, as the requirement
"A drive's store is a folder of timber's state" says. This departs
from `a-history-that-only-its-host-holds-lives-in-the-data-folder`,
which asks for a store with no backend in the data folder, as timber
departs from it at `966eb7f1`.

- Not taken: timber's data folder, `$XDG_DATA_HOME/timber`, for a new
  store with no backend. It moves where new stores lie, which every
  reader of a store's folder in timber, the serving process and the
  words that name the folder, would have to follow. That is timber's own
  change.

### 4. timber's build names its store's tables

`open::build` is `Build::new(REVISION, BUILD)`, the two parts of the
line that `timber --version` prints
(`timbers-binary-names-its-revision-and-its-build`). weir adds the table
`build` with that name to the store's schema, so a store that another
build of timber filled is built again from its log at its opening
(`every-copy-of-a-stores-tables-names-the-build-that-filled-them`). A
build of a checkout with no `.git` names the revision `unknown`, which
weir takes.

### 5. timber reads `host.toml` as weir reads it

`Accounts::naming` finds the first account's `host.toml` for which
`Attachment::syncs("timber", drive)` holds, weir's one reading of
whether the file syncs a store. timber's reading of a synced drive, the
one that starts the serving process, is then the same as weir's
backend, and timber keeps no second reading of the file.

- Not taken: keep timber's reading of a drive the file names. A drive
  named with no store `timber` would start the serving process for a
  store that weir gives no backend.

## The versions that timber writes

Each version of timber's store, and of what timber sends the cloud,
at both pins:

| what | at `966eb7f1` | at `c85d94c1` |
|---|---|---|
| timber's store `timber`: versions of its events, and those it speaks | 1, 2 and 3 | 1, 2 and 3 |
| the events timber commits | `v1.Published`, `v1.Promoted`, `v1.Reported`, `v3.Declared`, `v3.Refused`, `v3.PolicySigned` | the same |
| a job's trade of its identity for a sync token | `/ci/v1/sync-token` | the same |
| a host's calls to the cloud's Worker, through `weir-attach` | version 1, `/host/v1/<call>` | version 3, `/host/v3/<call>` |

timber's events are timber's own Rust, written by weir's generator from
the published schema set that timber's shell pins, and
`cli:schema-generated` finds them byte for byte at `c85d94c1`. weir
moves its host's calls to version 3, the newest of the published set
that weir pins, which a test of weir's holds stable
(`each-tool-offers-only-schema-versions-the-cloud-speaks`).

## Risks

- [A `host.toml` with no `stores`] flume's attach at weir `47487cc3`
  writes no `stores`, so an attached host's `timber_<drive>` has no
  backend until its `host.toml` lists `timber`. Its events wait on the
  host and sync from the first once it does
  (`a-drive-joins-the-cloud-by-turning-on-its-sync`). A job's sync reads
  no `host.toml`.
