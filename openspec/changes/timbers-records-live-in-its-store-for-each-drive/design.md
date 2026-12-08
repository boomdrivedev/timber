# Design

## Context

See proposal.md for why. The design builds three accepted claims:

- `timbers-records-are-events-of-its-store-for-each-drive`: each
  publish, promotion, apply report and refusal of a drive is an event of
  timber's store for it.
- `the-ledger-is-a-signed-chain-held-behind-a-seam@3f47e5ecadf4`: the
  ledger is the chain of promotion claims the gate signs, each naming
  its predecessor's digest, held as events of that store. The gate alone
  appends, so it serializes promotions; a fork is reported, never
  chosen; the same claims are attached in the registry to the versions
  they move to, and the registry is written again from the chain where
  it disagrees; the core names no git in its ledger code; a host with no
  cloud holds the chain in the drive `local`.
- `a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved@63a6e1d663f3`:
  a promotion is in the ledger before the channel reads as moved, and
  nothing removes, edits, compacts or prunes an entry of it; a wrong
  move is undone by a promotion back. It supersedes
  `a-database-ledger-appends-and-moves-the-head-in-one-transaction`.

The family's stores are made as
`a-tool-opens-its-store-for-a-drive-through-weir-resident` says, and
boom, flume and sluice already open theirs so.

What timber holds today, and where:

| Record | Today | Read by |
|---|---|---|
| A channel's chain | `refs/timber/ledger/` (git ref profile) or the promotion claims attached in the registry (store profile), as `[ledger]` binds | the gate, promote, status, apply |
| A chain as last read | `timber/ledger/` under the common git directory (store profile) | status |
| The versions a host published | `timber/published/` files under the common git directory (`timber-core/src/published.rs`) | status, rebuild |
| Each environment's reports | attached beside each index in the registry; a copy in `timber/reports/` (`timber-core/src/reports.rs`) | status, the gate, apply |
| A refusal | nowhere | none |

The core reaches the chain through one interface, the `Ledger` trait of
`timber-seams` (the keeper of the specs). The core writes the record
and the reports' copy itself, as files.

How the family's tools open a store, at weir's main:

- `weir_resident::store::open(Opening::new(state, name, drive, schema, spoken), &tasks, stop)`
  opens `<state>/stores/<name>_<drive>/`, holds `leader.lock` with a
  non-blocking try (a second opening is `OpenError::Held`), keeps
  `client-id`, and commits all or none after weir's check of each event:
  its size, its version among the spoken ones, its generated check, and
  its maker where the store has a backend. The check runs on a store
  with no backend too, so the drive `local` needs its version listed.
- `opening.attached = Some(Attached { host_toml, tokens })` gives the
  cloud's backend; weir's `backend_of` gives one only where that
  `host.toml` names the drive.
- `OpenStore::health()` answers the sync: `connected`, `waiting`, the
  last error with its time, the cloud's push refusal.
- No tool maps a repository to a drive: the caller names it. boom takes
  `--drive`, else `BOOM_DRIVE`, else `local`; flume passes
  `--drive <place's drive>` to sluice.
- boom host leads boom's stores; a command asks it, or opens the store
  alone with no backend where none answers, retrying up to 30 seconds
  for a store another command holds; only a write to a drive that
  `host.toml` names starts boom host.
- flume lists `SPOKEN` and `MAKERS` apart from its schema's versions,
  and its gate checks its generated Rust with the `check-static` task
  `events:schema-generated`, an example program that runs
  `weir_schema::check`.

## Goals / Non-Goals

**Goals:**

- Every publish, promotion, report and refusal of a drive is one event
  of `timber_<drive>`, and every reader of timber's records reads them
  there through the keeper.
- The keeper keeps the same contract to the core: append after the
  head, a fork refused, a chain as last read says when.
- timber on one host with no cloud keeps working as it does, with
  `timber_local`.

**Non-Goals:**

- The cloud's pin, store class, permissions and spoken mark, and the
  object's check of a pushed `Promoted` against the chain's head.
- Who passes `--drive` to timber: flume, sluice and the gate's job.
- The publish's signed link (`every-publish-signs-a-link-to-its-landing`).
- Reading the old files and refs after this change: `timber rebuild` and
  the gate's walk of the claims attached in the registry bring back what
  they held.

## Decisions

### 1. The keeper is the one interface to timber's records, with one profile

The `Ledger` trait keeps `append` and `chain` and gains `record`
(a publish, a report or a refusal), `published`, `reports` and `sync`.
Its one profile is timber's store for the drive,
`crates/timber/src/profiles/ledger/drive/`; the fake keeper keeps the
suite's group. The git ref and store profiles, `published.rs` and
`reports.rs` go, and the core asks the keeper for every record.

One profile is enough because the ledger is held as events of timber's
store for the drive (`the-ledger-is-a-signed-chain-held-behind-a-seam`)
and so is every other record of a drive
(`timbers-records-are-events-of-its-store-for-each-drive`), read alike
by every host and by the cloud; a second place to hold a chain is the
drift the records decision's option 2 names
(`a-seam-with-one-profile-says-why-one-is-enough`). Proposed to Boom as
`timbers-keeper-is-its-store-for-the-drive-alone`, with those two as
its sources.

- Not taken: a second seam, records, beside the ledger. Each act would
  reach two interfaces bound to one store, and an append and its
  record could not share the leader's one lock.
- Not taken: the core opening the store. The core names no outside
  system (`the-core-names-no-outside-system`), and the fakes could not
  stand in for it.

The trait keeps its name, `Ledger`, and its module; the specs' word is
the keeper.

### 2. A command names its drive: `--drive`, else `TIMBER_DRIVE`, else `local`

As boom does (`boom-takes-its-drive-from-drive-boom-drive-or-local`).
The drive is checked by weir's `DriveId` before anything is read. The
drive's store syncs only where an account's `host.toml` names it, the
first account in id order whose file reads and names it, as sluice and
flume find it under `$XDG_CONFIG_HOME/flume/accounts/` (else
`~/.config/flume/accounts/`). Each command that records or reads
names the drive in its answer, and the command that names a repository
to the serving process writes the drive into the repository's entry of
the host's file, so its page reads the same store. Proposed to Boom as
`timber-takes-its-drive-from-drive-timber-drive-or-local`.

- Not taken: a key of the host's bindings file. A host serves several
  drives, and a drive is the caller's, as for boom and sluice.
- Not taken: the landing naming its drive. sluice's landing does not
  name it yet; a later change can make it the default.

### 3. The store and its schema

- Name `timber`, id `timber_<drive>`, folder
  `<state>/stores/timber_<drive>/`, where `<state>` is
  `$XDG_STATE_HOME/timber`, else `~/.local/state/timber`, the serving
  process's state folder.
- Schema at `schema/v1/` of the repository's root, as sluice's and
  boom's; one file per event and `shared.schema.json`.
- Generated Rust in `crates/timber/src/profiles/ledger/drive/events/`,
  written by `weir schema gen schema --rust <that folder>` with the
  `weir` binary built at the workspace's weir revision. The `cli`
  project's task `schema-generated`, tagged `check-fast` and
  `check-static`, runs `cargo run --quiet --locked -p timber --example
  schema-generated`, whose `check.rs` calls `weir_schema::check`; a
  unit test includes the same `check.rs`
  (`flumes-gate-checks-flume-events-generated-rust-with-events-schema-generated`).
  The code stays in five crates
  (`the-scaffold-is-sluices-and-the-binary-names-its-revision`); the
  cost is that the task compiles `timber`'s library.
- `SPOKEN` lists version 1, `MAKERS` none: a host makes every event,
  and no event names a member. A unit test holds `SPOKEN` to the
  generated versions.
- Dependencies: `weir-resident` and `weir-schema` at weir's main
  revision, and `livestore`, `livestore-schema`, `livestore-sync` at
  the source and revision weir's `Cargo.toml` names
  (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`),
  each in the workspace's dependencies.

The events, each with `x-permission` and every integer bounded by
2^53 − 1 (`a-stores-schema-gives-only-limits-both-ends-check`):

| Event | Permission | Fields |
|---|---|---|
| `v1.Published` | `timber.publish` | `repository`, `component`, `version`, `tag`, `revision`, `branch`, `index`, `store`, `notes` (`last`, `commits`) or none, `at` |
| `v1.Promoted` | `timber.promote` | `repository`, `component`, `channel`, `index`, `digest`, `predecessor` or none, `envelope` |
| `v1.Reported` | `timber.report` | `repository`, `component`, `environment`, `channel`, `index`, `digest`, `envelope` |
| `v1.Refused` | `timber.refuse` | `repository`, `act` (`publish`, `accept`, `promote`, `apply`), `branch`, `revision`, `component`, `version`, `channel`, `environment`, `index` each or none, `source`, `words`, `at` |

`envelope` is the base64 of the envelope's canonical JSON, the bytes
whose SHA-256 is its digest (`Envelope::digest`), so it reads back
byte for byte and a verify checks its signature as before. `component`
is the declared component, or the repository's one undeclared
component as timber spells it. `repository` is the owner and name of
the landing's remote, lowercased, as the serving process names a
repository (`the-first-asker-starts-the-hosts-serving-process`).
A landing with no remote names no repository, and each act on the store
is then unreadable naming the landing's remote.

- Not taken: naming the repository by the checkout's own remote where
  the landing names none. The serving process names a repository by its
  landing's remote (`one-serving-process-answers-a-host`), and an event
  and the page that reads it must name one repository alike.

The materializers make four tables, `publishes`, `promotions`,
`reports` and `refusals`, each row with the event's sequence, so the
keeper reads a chain in commit order and a publish or report by its
key.

### 4. The serving process leads the stores; a command opens one alone where none answers

The host's one serving process leads timber's store for each drive a
command asks of it, opened with its backend, and syncs it. It listens on
`<state>/keeper.sock`, a Unix socket that speaks JSON lines, a `hello`
with the protocol's version first, as the family's residents speak
(`residents-speak-json-lines-over-a-unix-socket`), with tokio's
`UnixListener` and tokio-util's `LinesCodec`. Each line asks one of the
keeper's operations of one drive's store and repository; the serving
process runs each in the store's leader under one lock per store, so an
append's read of the head and its commit are one step.

A command's keeper connects to the socket. Where none answers, it opens
the store alone with no backend for its own length, retrying
`OpenError::Held` for up to 30 seconds. A write to a drive that a
`host.toml` names starts the serving process as the first asker does
(`the-first-asker-starts-the-hosts-serving-process`) and asks it; a read
starts none (`the-service-manager-starts-each-resident`). The serving
process does not end while an event of a store it leads waits to sync.
This follows boom
(`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`).
Proposed to Boom as
`timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers`.

- Not taken: the serving process's HTTP port. It answers `GET` alone
  on a TCP port any local process reaches; the socket has the host
  folder's permissions.
- Not taken: each command opening the store with its backend. A short
  command exits before its events reach the cloud.
- Not taken: a command reading LiveStore's state file with SQLite. It
  ties timber to LiveStore's files.

### 5. A read says where it was read

- A store with no backend is its own source: `Read::Source`.
- A synced store answers `Read::Source` while its health is connected
  and no event waits. The serving process then writes the moment to
  `<state>/read/timber_<drive>`, beside weir's folder and not in it.
- Otherwise it answers `Read::Kept { at, said }`: `at` that file's
  moment, `said` the health's last error's words, or that the store is
  not connected, or, for a command that opened a synced drive's store
  alone, that no serving process syncs it. With no such moment, the
  read is unreadable with those words.

An append, a rebuild, and the gate's and apply's reads take only
`Read::Source`, so nothing acts on a chain read as last read
(`nothing-acts-on-a-chain-read-as-last-read`). The keeper answers its
read on its own, `Ledger::read`, so the rebuild asks it before it
records anything, whatever environments the policy declares, and its
publishes and refusals are unreadable with the sync's words where the
store was never read from its source. A publish, a report and
a refusal are recorded whatever the read: they wait on the copy and
sync later (`a-refused-push-waits-on-its-copy-and-is-shown`). Proposed
to Boom as
`timbers-store-is-read-from-its-source-only-while-its-sync-is-connected-with-nothing-waiting`.

### 6. Only the gate appends, one commit at the head the leader reads

Only the gate's path calls the keeper's append
(`the-ledger-is-a-signed-chain-held-behind-a-seam`,
`only-the-gate-accepts-or-promotes`): no publish, carry or rebuild
appends a promotion. The append, in the store's leader: read the chain
from `promotions`, refuse a fork, refuse a predecessor that is not the
head (or none on an empty chain) naming the head, refuse a claim whose
own predecessor is not the one given, then commit one `Promoted`. The
gate serializes its promotions, and the leader serializes the commits
on a host. Two gates syncing one drive can still each append after one
head in the time between a pull and a push; readers then refuse the
chain as a fork, naming both
(`a-promotion-is-appended-only-after-its-predecessor-is-the-head`),
until the cloud's object checks a pushed `Promoted` against its tables.
Proposed to Boom as
`timbers-keeper-appends-a-promotion-in-one-commit-of-its-stores-leader`.

timber never removes or rewrites an event of its store, and the
`promotions` table keeps a row for each `Promoted` event, never a head
alone, so a copy that starts from the cloud's snapshot
(`compaction-moves-old-events-to-the-archive`) still reads every entry
of each chain
(`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved`). A
wrong move is undone by a promotion back, a new event.

### 7. The order of each act

- **Promotion:** append, then attach the claim beside the index, then
  move the channel's name: the promotion is in the ledger before the
  channel reads as moved
  (`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved`).
  `mirror` writes the registry again from the chain where it disagrees
  (`the-ledger-is-a-signed-chain-held-behind-a-seam`).
- **Report:** sign, record, then attach beside the index. A refused
  attach is in apply's answer; the next apply of an environment already
  running the head attaches the keeper's report again, so none is made
  twice. Proposed to Boom as `timber-records-a-report-before-it-attaches-it`.
- **Publish:** recorded where the host's entry was written, after the
  version's name moves to its index; recorded once per component and
  version.
- **Refusal:** recorded after the core's answer is made, for a refusal
  of a publish, the gate's judgment (`accept`), a promotion or an
  apply, never for absent or unreadable
  (`absent-refused-and-unreadable-are-three-answers`). A record that
  fails leaves the answer and its exit as they are, with the keeper's
  words beside it.

### 8. Rebuild records publishes and reports, and appends no promotion

`timber rebuild` records, for the landed revision's components:

- each publish, as today's entries are found (tags the branch landed,
  resolved in the bound store to that component's index);
- each report attached in the bound store beside an index of the
  component, of each environment the policy declares.

It appends no promotion: the gate alone appends. It needs the keeper
read from its source. A refusal is kept in the store alone: nothing in
the registry or git holds one. Proposed to Boom as a new version of
`every-record-is-readable-with-no-timber-process-running`: a reader
reads each record with no timber process running, a command opening the
store alone; timber rebuilds each publish and report from the store and
git; the gate brings back a chain from the claims attached in the store
at its next act on the channel; the record of claimed versions and the
refusals are kept alone.

### 9. The gate brings a chain the store lacks

Before its first append to a channel whose chain the keeper holds none
of while the channel's name in the bound store names an index, the gate
walks that name back through the promotion claims attached to each
index, by the index each moved from and the claim it follows (the walk
of the store ledger profile, moved into `timber-core`), counts each
claim through a promoter the channel's policy names, and appends them
as signed, in order, each after its predecessor, then its own
promotion. A claim that does not count, or a fork, refuses the
promotion naming it. This is the gate's own act, serialized as every
append is, and it writes the chain the registry's claims already
project, so the registry and the chain agree before the gate moves a
name. It brings back the chains a host held in `refs/timber/ledger/` or
in the registry before this change, all of whose claims are attached in
the registry, and a host copy of `local` that was lost. Proposed to Boom
as `timbers-gate-brings-a-channels-attached-chain-before-its-first-append`.

The gate walks and counts the chain before it judges, and appends it
only once its own promotion is to be appended, or the channel is at the
version already, so a promotion refused or answered absent appends none
of it. A claim counts through a signer the channel's policy names among
its promoters, as the gate's own promotion counts, whatever else that
signer may claim: a given channel's promoters are the signers that may
claim acceptance. The gate's move on a publish, its move on reports and
`timber promote` read the chain through one function.

- Not taken: rebuild appending the walked chain. The gate alone
  appends.
- Not taken: appending the walked chain as soon as it is walked. A
  promotion then refused would leave the keeper written, where a refused
  promotion writes nothing but its refusal's record.
- Not taken: leaving a channel empty in the store while its registry
  name names an index. `mirror` would then write the registry again from
  an empty chain, and the channel's history would be gone from every
  reader.

### 10. Status reads the keeper alone

Status asks the landing, the policy and the keeper, never the bound
store: chains, publishes and reports come from the drive's store. It
answers the drive, its store and its sync beside the channels.
Proposed to Boom as a new version of
`status-reads-what-an-environment-runs-from-its-reports`: status reads
what an environment runs from the newest counted report in timber's
store for the drive, never from a target or the registry, and reaches
no signer.

### 11. Bindings

`[ledger]` is unreadable, naming it and saying that each chain is kept
in timber's store for the drive. The given keeper is the drive's store
on every host. The flake module drops its `ledger` options, and its
test files drop `[ledger]`. Proposed to Boom as a new version of
`a-host-with-no-bindings-file-is-bound-to-the-givens`, whose words name
the git ref ledger.

### 12. A moved repository's chains are read across its roots

The host's bindings bind the keeper for the bound root with no roots,
and the core hands it the repository's roots as the record of claimed
versions names them, oldest first, before it reads a chain: a publish's
carry hands the record's roots and the bound one last, before it reads
the chain at either root, and a promotion, apply and status hand the
record's. The keeper reads a channel's
chain across them, each root's `Promoted` events in commit order, and
appends under the bound root alone; a root left refuses every write of
history (`a-root-left-refuses-every-write-of-history`). A carry copies
the versions, claims and names in the registry as it does, and appends
nothing to the ledger. The first promotion at the bound root names the
head left as its predecessor, so the chain goes on from it. A layout,
which places nothing by repository and keeps no record of roots, reads
the chains of its remote's owner and name alone.

- Not taken: the carry appending the root left's promotions under the
  bound root. A publish would append to the ledger, which only the gate
  does.

## Risks / Trade-offs

- [The cloud does not yet speak timber's version 1] → A synced store's
  events wait on the host's copy, and status shows the refusal; the
  drive `local` is not touched. No release of timber offers version 1
  before the cloud's mark (`each-tool-offers-only-schema-versions-the-cloud-speaks`).
- [Two hosts append after one head between a pull and a push] →
  Readers refuse the chain as a fork, naming both; the cloud's check of
  a pushed `Promoted` closes it.
- [A refusal's words past weir's size cap] → weir refuses the commit;
  the answer carries the refusal whole and the keeper's words beside it.
- [`connected` with nothing waiting is not proof the copy has every
  event the cloud holds] → LiveStore pulls live while connected; a
  chain read in the gap since another host's push is the window of
  risk 2, and the fork check holds it.
- [The `schema-generated` task compiles `timber`'s library] → moon
  caches it by its inputs, as `lint` and `typecheck` are.
- [A host's old chains, record and reports' copy are no longer read] →
  `timber rebuild` writes the publishes and reports the registry and git
  hold into the drive's store, and the gate brings each chain at its
  next act on the channel; the old files and refs stay until a person
  deletes them.
- [On a host with no cloud, the drive's store is the ledger] → Until
  the gate's next act on a channel, a lost `timber_local` shows that
  channel empty; the claims stay attached in the registry, and the gate
  brings them back. A host that keeps its state folder in its backups
  loses nothing.

## Migration Plan

1. Land the change; the binary's version stays `0.0.0` on main.
2. On each host, in each repository, run `timber rebuild` once for the
   branch, with the drive the host's work uses. Each channel's chain
   comes into the drive's store at the gate's next act on it.
3. Remove `[ledger]` from each host's bindings file, or the module's
   `ledger` setting, before the first command of the new binary.
4. Rollback: the previous binary reads its own refs and files, which
   this change leaves in place; events recorded meanwhile are not seen
   by it.
