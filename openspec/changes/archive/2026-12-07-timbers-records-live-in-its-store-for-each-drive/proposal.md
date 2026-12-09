# Proposal

## Why

timber keeps its records in four places: each channel's chain in a git
ref or in the store's attached claims, as the host's `[ledger]` binds
it; the versions a host published in files under the repository's
common git directory; and a copy of each environment's reports beside
them. No other host and no page reads one set of them. The decision
`timbers-records-are-events-of-its-store-for-each-drive` makes each
publish, promotion, apply report and refusal an event of timber's store
for the drive, made with weir as flume's, sluice's and boom's are: on
one host with no cloud the drive `local`, and with the cloud synced
through it. The narrative `timber-deploys-the-cloud` draws Operation and
timber's console pages from that store
(`operation-draws-each-repositorys-channels-from-timbers-store`). The
ledger is the chain of promotion claims the gate signs, held as events
of that store; the gate alone appends, and the registry's claims and
names are written again from the chain
(`the-ledger-is-a-signed-chain-held-behind-a-seam`). A promotion is in
the ledger before the channel reads as moved, and nothing removes or
rewrites an entry of it
(`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved`).

Sources: `timbers-records-are-events-of-its-store-for-each-drive@56688a0fb4fd`,
`timber-deploys-the-cloud@6b62236d423c`,
`the-ledger-is-a-signed-chain-held-behind-a-seam@3f47e5ecadf4` and
`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved@63a6e1d663f3`.

## What Changes

- **timber's store for each drive.** timber opens the store `timber`
  for a drive through weir-resident, `timber_<drive>` under timber's
  state folder (`a-tool-opens-its-store-for-a-drive-through-weir-resident`,
  `a-store-of-a-drive-is-named-by-its-store-and-its-drive`). A command
  names its drive with `--drive`, else `TIMBER_DRIVE`, else `local`, as
  boom does (`boom-takes-its-drive-from-drive-boom-drive-or-local`). The
  store syncs while an account's `host.toml` names its drive, and has no
  backend otherwise (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).
- **One schema in timber's repository.** `schema/v1/` holds four
  events in weir's form, `Published`, `Promoted`, `Reported` and
  `Refused`, each with its permission
  (`a-stores-schema-holds-one-file-for-each-event-with-its-permission`).
  The Rust is what weir's generator writes, and a `check-static` task
  holds it to the schema, as flume's gate does
  (`flumes-gate-checks-flume-events-generated-rust-with-events-schema-generated`).
  timber lists the versions it opens its store as the cloud speaks
  apart from those its schema holds
  (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).
- **The serving process leads the store.** The host's one serving
  process leads timber's store for each drive asked of it and syncs it.
  A command asks it, or opens the store alone with no backend where
  none answers; only a write to a drive that `host.toml` names starts
  it, and a read starts none, as boom host does
  (`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`).
- **The keeper keeps every record.** The keeper, the seam the core
  reaches the ledger through, keeps each channel's chain as `Promoted`
  events, each carrying its promotion claim whole, and also records each
  publish, each report and each refusal, and answers them back. Its one
  profile is timber's store for the drive.
- **BREAKING: no git ref and no store attachment holds a chain.** The
  git ref ledger and the store ledger profiles go, with `[ledger]` in
  the host's bindings file and the flake module's `ledger` options. A
  file that names `[ledger]` is unreadable naming it.
- **BREAKING: no record is a file of the repository's common git
  directory.** The host's record of published versions, the kept
  chains and the copy of the reports go. Status, the page, the gate and
  apply read the drive's store through the keeper.
- **Refusals are recorded.** Each refusal of a publish, of the gate's
  judgment, of a promotion and of an apply is a `Refused` event naming
  the act, what it was about and the refusing source's words verbatim.
- **Rebuild writes publishes and reports.** `timber rebuild` records,
  for each landed version and each report that the registry and git
  hold and the store lacks, its event. It appends no promotion: the
  gate alone appends. A refusal is kept in the store alone.
- **The gate brings a chain the store lacks.** Before its first append
  to a channel whose chain the drive's store holds none of while the
  channel's name in the registry names an index, the gate appends the
  chain walked back from that name through the attached promotion
  claims, each counted through a promoter the channel's policy names,
  as signed and in order. A host's chains from before this change, and
  a host copy of `local` that was lost, come back so.
- **A moved repository's chains are read across its roots.** The keeper
  reads a channel's chain across the roots the record of claimed
  versions names, oldest first, and appends under the bound root, so a
  move appends nothing and the chain goes on from its head.
- **Status shows the store's sync.** Status answers the drive's store's
  sync health beside the channels: a refused push waits on the copy and
  is shown (`a-refused-push-waits-on-its-copy-and-is-shown`).

Out of scope, each waiting on a later change:

- The cloud's side: boomdrive-cloud's pin of timber's store, its store
  class, its permissions and the mark that speaks version 1
  (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`),
  and the object's check that a pushed `Promoted` follows the chain's
  head. Until the cloud speaks version 1, a synced store's events wait
  on the host's copy. A release of timber waits on that mark
  (`each-tool-offers-only-schema-versions-the-cloud-speaks`), and so
  does timber's gate check of its listed versions against the cloud's
  pin.
- Who names the drive to timber: flume's and the gate job's passing of
  `--drive`, and a landing that names its drive, are changes of flume,
  sluice and the job's binding.
- The publish's signed link to its landing
  (`every-publish-signs-a-link-to-its-landing`): a `Published` event
  carries no link until the change that signs it.
- Operation, timber's console pages and the inbox items of a refusal:
  boomdrive-cloud's.

## Capabilities

### New Capabilities

- `drive-store`: timber's store for each drive: its schema and events,
  its naming and folder, its drive, its leader and its sync, what each
  event holds, and how a read of it says where it was read.

### Modified Capabilities

- `seam-contracts`: the keeper's contract records and answers
  publishes, reports and refusals beside the chains, and says how a
  chain was read from the store.
- `seam-fakes`: the fake keeper keeps publishes, reports and refusals.
- `conformance-suite`: the keeper's group holds the records, and runs
  over timber's store for a drive.
- `store-ledger`: removed; no store attachment holds a chain.
- `git-ref-ledger`: removed; no git ref holds a chain.
- `host-record`: the record of published versions is the drive's
  `Published` events, and rebuild writes events.
- `environment-reports`: a report is recorded in the store before it is
  attached, and the newest report is read from the store.
- `environment-status`: status reads the reports from the drive's
  store, with no copy of its own.
- `channel-status`: what status keeps and reads, and the store's sync
  beside the channels.
- `promotion`: a channel is read from the store on a second machine,
  a refused promotion is recorded, and the gate brings a chain the
  store lacks.
- `publishing`: a refused publish is recorded, and a moved repository's
  chains are read across its roots.
- `environment-apply`: a refused apply is recorded.
- `host-bindings`: `[ledger]` goes; the keeper is the drive's store.
- `host-bindings-module`: the module's `ledger` options go.
- `command-line`: `--drive`, and promote and status bound with no
  ledger.
- `serving-process`: the serving process leads the stores and ends only
  when no event waits to sync.
- `herdr-plugin`: the pane's scratch host keeps its promotions in the
  drive's store.

## Impact

- Code: `timber-seams` (the keeper's interface and its record types),
  `timber-core` (publish, promotion, gate, apply, status, rebuild and
  carry through the keeper; `published.rs` and `reports.rs` go),
  `timber-fakes` and `timber-conformance` (the keeper's group), and
  `timber` (the drive store profile, the generated events, the serving
  process's lead, `--drive`, the bindings; the git ref and store ledger
  profiles go).
- Dependencies: `weir-resident` and `weir-schema` at weir's main, and
  LiveStore's Rust crates at the source and revision weir's workspace
  names (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`).
- Files: `schema/v1/`, the moon task `cli:schema-generated`, the flake
  module's options and tests, the herdr plugin's documents, the site's
  pages on ledgers, stores and self-hosting.
- Hosts: a host's chains in `refs/timber/ledger/` or in a store's
  attached claims, and its record under the common git directory, are
  read by no command after this change; `timber rebuild` writes the
  versions and reports the registry and git hold into the drive's
  store, and the gate brings each channel's chain at its next act on
  it.
