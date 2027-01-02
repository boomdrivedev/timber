# drive-store Specification

## Purpose
timber's store for each drive: where every publish, promotion, apply
report and refusal of a drive is kept as an event, made with weir as
every tool's store is, on one host with no cloud and synced through the
cloud with one.

## Requirements

### Requirement: timber's store is built from the published schema set the shell pins

timber's store SHALL be built from `stores/timber` of one commit of `boomdrivedev/schemas` that `devenv.yaml` pins, as the cloud publishes it, every version byte for byte; the shell SHALL name its folder in `TIMBER_PUBLISHED_SCHEMAS`, and the repository SHALL keep no schema of its own (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`, `weir-pins-the-published-schemas-as-an-input-of-its-shell`).

#### Scenario: The schema's folder

- **WHEN** the repository is listed, and `stores/timber` of the folder `TIMBER_PUBLISHED_SCHEMAS` names is read
- **THEN** the repository holds no `schema/`, and the pinned folder holds one version, `v1`, which weir's generator reads with no refusal

### Requirement: The committed Rust is what weir writes from the schema

The Rust of timber's events SHALL be what weir's generator writes from
`stores/timber` of the pinned schema set, and a task tagged
`check-static` SHALL fail, naming each file, where the committed Rust
differs from it, is missing or names no version, running no test and
writing nothing in the tree
(`each-stores-events-have-one-schema-and-one-generator`). So no version
changes in timber's tree but by a move of the pin.

#### Scenario: A schema changed and its Rust not

- **WHEN** one byte of the committed Rust is changed
- **THEN** the task fails naming the generated file that differs

### Requirement: The store opens as the cloud speaks it

timber SHALL open each store speaking each event of the pinned schema
set, and keep no list of events of its own, with the generated check, so
a commit of an event that the set does not hold, or that fails its check,
is refused whole on the host before the store takes it
(`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`,
`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: An event its check refuses

- **WHEN** a `Refused` event whose `words` are empty is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The spoken versions

- **WHEN** the events timber speaks are read beside the events of the generated Rust
- **THEN** they are the same

### Requirement: The store reads each event in its newest form alone

timber SHALL read an event in the form of the pinned schema set alone, and
SHALL refuse an event of any other form as one that the set does not hold
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@f1f4d796bb82`).

#### Scenario: An event in an older form

- **WHEN** an event of a version that the pinned set does not hold is read
- **THEN** it is refused as any event that the set does not hold, and nothing says which form it had before

### Requirement: A command's drive is the named one, else its repository's, else the default

Outside a GitHub Actions job, a command SHALL take its drive from
`--drive`, else `TIMBER_DRIVE`, each an id or a name, else the drive that
keeps the repository of its checkout's remote, else the computer's default,
by weir's one reading of the `host.toml` files in flume's configuration
folder
(`timber-takes-the-named-drive-else-its-repositorys-else-the-default`).
What weir's rule refuses SHALL refuse the command.

#### Scenario: A repository that a drive keeps

- **WHEN** a `host.toml` lists `acme/app` in the drive `d1` alone, and `timber publish` runs in a checkout whose remote is `acme/app`, with no drive named
- **THEN** its publish is recorded in the store `timber_d1`, and nothing is recorded in `timber_local`

#### Scenario: Two drives that keep the repository

- **WHEN** the `host.toml` files list `acme/app` in `d1` and in `d2`, and `timber publish` runs there with no drive named
- **THEN** it is refused naming `d1` and `d2`, and no store is opened

#### Scenario: A repository that no drive keeps

- **WHEN** no drive keeps the checkout's repository, and the computer's own `host.toml` names the default drive `d4`
- **THEN** the command takes `d4`

#### Scenario: No default drive

- **WHEN** a `host.toml` is there, no drive keeps the checkout's repository, and no default drive is named
- **THEN** the command is refused saying so

#### Scenario: A drive of no drive's form

- **WHEN** `timber status --drive 'a b'` runs
- **THEN** it is refused naming the drive, and no store is opened

### Requirement: A command says which drive it takes and what gave it

Outside a GitHub Actions job, a command that takes a drive SHALL say in one
line on standard error which drive it is, and whether `--drive`,
`TIMBER_DRIVE`, the repository or the default gave it.

#### Scenario: The repository's drive said

- **WHEN** `timber publish --json` takes the drive `d1`, which keeps `acme/app`
- **THEN** standard error says that `d1` keeps `acme/app`, and standard output is one JSON document

### Requirement: A computer with no host.toml, and a job, keep local

Where nothing names a drive and the computer has no `host.toml`, a
command's drive SHALL be `local`. In a GitHub Actions job, it SHALL be
`--drive`, else `TIMBER_DRIVE`, else `local`, and no `host.toml` is read.

#### Scenario: No host.toml

- **WHEN** `timber publish` runs with no drive named on a computer with no `host.toml`
- **THEN** its publish is recorded in the store `timber_local`

#### Scenario: No drive named in a job

- **WHEN** a command runs in a GitHub Actions job with no `--drive` and no `TIMBER_DRIVE`
- **THEN** its drive is `local`, whatever a `host.toml` on the runner lists

### Requirement: An unreadable host.toml gives no drive

A `host.toml` that does not read and may hold the drive that a command
asks for SHALL make the command unreadable, naming the file.

#### Scenario: A broken host.toml

- **WHEN** the computer's own `host.toml` does not read, and `timber publish` runs with no drive named
- **THEN** it is unreadable naming the file, and no store is opened

### Requirement: A command never begins a history again beside local's

Outside a GitHub Actions job, a publish, a promote, a follow or an apply
whose drive `--drive` does not name SHALL be refused, recording nothing,
where that drive's store holds no publish of the repository and the store
of `local` holds one, under its name or an earlier name that `host.toml`
gives. A store that does not read SHALL answer why.

#### Scenario: A history in local

- **WHEN** `local` holds a version of `acme/app`, the drive `d1` keeps `acme/app` now and holds none, and `timber publish` runs with no drive named
- **THEN** it is refused, and no store `timber_d1` is made

#### Scenario: A drive that holds a version

- **WHEN** `local` and `d1` each hold a version of `acme/app`, and `timber publish` runs with no drive named
- **THEN** its publish is recorded in the store `timber_d1`

### Requirement: The refusal of a second history gives each way on

The refusal SHALL give `--drive local` to go on there, the drive's own name
to begin in it, and, for a drive of no account, `timber rebuild --drive
<drive>`, which records there first what the store and git hold.

#### Scenario: The ways on from local

- **WHEN** a publish is refused since `local` holds the history, and its drive `d1` is of no account
- **THEN** the words name `--drive local`, `--drive d1` and `timber rebuild --drive d1`

### Requirement: A drive's store is a folder of timber's state

The store of a drive SHALL be named `timber_` and the drive's id, and
kept in `stores/timber_<drive>/` of timber's state folder,
`$XDG_STATE_HOME/timber`, else `~/.local/state/timber`
(`a-store-of-a-drive-is-named-by-its-store-and-its-drive`,
`a-tool-opens-its-store-for-a-drive-through-weir-resident`). The
store SHALL keep its events across an opening.

#### Scenario: A store opened again

- **WHEN** a publish is recorded in the store of `local`, and a later command opens it
- **THEN** the store is the folder `stores/timber_local/` of timber's state folder, and the later command reads the publish

#### Scenario: A drive's id that holds an underscore

- **WHEN** a publish is recorded in the store of the drive `team_a-1`
- **THEN** the store is named `timber_team_a-1`, the drive's id whole after the first underscore

### Requirement: A drive's store syncs while an account's host.toml names it

Outside a GitHub Actions job, a drive's store SHALL sync with its
object while an account's `host.toml` in flume's configuration folder
names the drive and lists the store `timber`, the first account in id
order whose file reads and does, and SHALL have no backend otherwise
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive`). In a
job, it SHALL sync as the capability `ci-job-sync` says, and read no
`host.toml`. The drive `local` SHALL never sync.

#### Scenario: A host with no host.toml

- **WHEN** a host holds no account's `host.toml` and a publish is recorded for the drive `d1`
- **THEN** the store `timber_d1` opens with no backend and opens no connection

#### Scenario: A host.toml that names the drive

- **WHEN** an account's `host.toml` names the drive `d1` and lists the store `timber` among its stores, and the serving process leads `timber_d1`
- **THEN** the store's backend is the cloud at that file's `cloud_origin`

#### Scenario: A host.toml that names the drive and not the store

- **WHEN** an account's `host.toml` names the drive `d1` and lists no store `timber` among its stores, and `timber_d1` is opened
- **THEN** the store opens with no backend and opens no connection

#### Scenario: A host.toml in a job

- **WHEN** in a GitHub Actions job, an account's `host.toml` names the drive `d1`, and `timber_d1` is opened
- **THEN** the store's backend is not the cloud at that file's `cloud_origin`, and the file is not read

### Requirement: The serving process leads timber's stores

The host's one serving process SHALL lead timber's store for each drive
that a command asks of it, and sync it. Outside a GitHub Actions job, a
command SHALL ask the serving process for each act on a store, and SHALL
open the store alone, with no backend, only where no serving process
answers
(`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`),
and for its own length at most. In a job, a command SHALL hold the store
as `ci-job-sync` says.

#### Scenario: Two commands and the serving process

- **WHEN** the serving process runs, and two commands record a publish each in `timber_local` at once
- **THEN** both are recorded through the serving process, and neither command opens the store

#### Scenario: No serving process

- **WHEN** no serving process answers and `timber status` runs
- **THEN** status opens the store alone with no backend, and starts no serving process

#### Scenario: A serving process in a job

- **WHEN** in a GitHub Actions job a serving process answers, and `timber status --drive d1` reads the chain of `beta`
- **THEN** status does not ask the serving process, and opens `timber_d1` alone with the job's sync

### Requirement: A command holds no store while it waits on a person

Outside a job, before it waits on a person, a command SHALL let go of the
store it holds alone and of its socket to the serving process, and its
next act SHALL take a way to the store again as its first did: the
serving process where it answers then, else the store alone
(`a-tool-holds-no-store-or-connection-while-it-waits-on-a-person`).

#### Scenario: A command that waits on a person

- **WHEN** no serving process answers, `timber apply` holds `timber_local` alone, and its target's apply waits on the person at the terminal
- **THEN** the apply lets the store go before the wait, a second command reads `timber_local` at once meanwhile, and the apply opens the store again to record its report

#### Scenario: The serving process ends during the wait

- **WHEN** `timber apply` asks the serving process, and the serving process ends idle while the apply waits on the person
- **THEN** the apply's report is recorded through a way to the store taken after the wait

### Requirement: A command that opens the store alone waits its turn

A command that opens a store alone SHALL wait up to 30 seconds for the
store that another command holds, and then answer unreadable naming the
store. The record of a publish SHALL wait up to two minutes, since its
version is out already. Only a write to a drive that a `host.toml` names, with the store
`timber` among the drive's stores, SHALL start the serving process,
which then leads the store; a read SHALL start none, but one that had an
older process end, as `serving-process` says.

#### Scenario: A store held past the wait

- **WHEN** one command holds `timber_local` alone for longer than 30 seconds and a second command asks it
- **THEN** the second answers unreadable naming `timber_local`

#### Scenario: A publish's record waits longer

- **WHEN** another command holds `timber_local` past an ordinary act's wait as a publish records its version, and then lets it go
- **THEN** the publish's record is kept, where another act would have been answered unreadable

#### Scenario: A write to a synced drive

- **WHEN** no serving process answers, an account's `host.toml` names `d1` and lists the store `timber` among its stores, and a publish is recorded for `d1`
- **THEN** the serving process is started, and it records the publish and syncs `timber_d1`

### Requirement: Each publish is a Published event

A publish whose version's name moved to its index SHALL be one
`Published` event naming the repository, the component, the version, its
tag, the revision, the branch, the index's digest, the store the
version was published to, as its binding names it, where the index
names notes, the last release tag and the commits they were rendered
from, and the publish's link, its envelope whole as signed with its
digest. It SHALL hold no artifact's bytes and no credential.

#### Scenario: A publish recorded

- **WHEN** `0.2.0` of `lib` is published by the host signing as `main` from revision `4f2a9c1` on `main`
- **THEN** the store holds one `Published` event naming `lib`, `0.2.0`, its tag, `4f2a9c1`, `main`, the index's digest and the store, and a link whose envelope verifies under `main` and is byte for byte the link attached to `0.2.0`'s index

#### Scenario: A job's publish names its sign-in's registry

- **WHEN** a GitHub Actions job of the drive `d1`, whose trade answer names `localhost:5000/acme/shop`, publishes `0.2.0` of `lib`
- **THEN** the `Published` event names the store `registry localhost:5000/acme/shop` beside `0.2.0`'s index's digest

### Requirement: Each promotion is a Promoted event carrying its claim

Each promotion a move appends, the policy's (`timber follow`) or a
person's (`timber promote`), SHALL be one `Promoted` event naming the
repository, the channel and its component, and carrying the promotion's
envelope whole, as signed, with its digest and the digest of the claim
it names as predecessor, so a verify checks its signature as before.
A channel's chain SHALL be the order of its `Promoted` events.

#### Scenario: A promotion's event

- **WHEN** the host signing as `desk` promotes `stable` of `lib` to `0.2.0`
- **THEN** the store holds one `Promoted` event naming `stable` of `lib`, whose envelope verifies under `desk` and is byte for byte the claim attached to `0.2.0`'s index

#### Scenario: The policy's move's event

- **WHEN** `timber follow 0.2.0` signing as `main` moves `beta` of `lib`
- **THEN** the store holds one `Promoted` event naming `beta` of `lib`, whose envelope verifies under `main` and names `ci` as its asker's kind and the publish as its cause

### Requirement: Each report is a Reported event carrying its claim

Each report an apply signs SHALL be one `Reported` event naming the
repository, the installation, its component and its channel, the index
the report is about, and carrying the report's envelope whole, as
signed, with its digest.

#### Scenario: A report's event

- **WHEN** apply converges `srv` on `0.4.0`'s index and signs its report
- **THEN** the store holds one `Reported` event naming `srv`, the index, and the report's envelope as signed

### Requirement: An event names its repository by its remote

Each event SHALL name its repository as the owner and name of its
landing's remote, lowercased, the name the serving process gives it
(one-serving-process-answers-a-host). A landing with no remote, or a
remote that names no owner and name, SHALL make each act on the store
unreadable naming the landing's remote.

#### Scenario: Two repositories in one drive

- **WHEN** `acme/app` and `acme/site` each promote `beta` in the drive `local`
- **THEN** each chain of `beta` holds its own repository's claim alone

#### Scenario: A landing with no remote

- **WHEN** the landing a checkout is bound to has no remote, and status reads the chain of `beta`
- **THEN** the chain is unreadable naming the landing's remote, and no store is opened

### Requirement: The store holds records and digests alone

The store SHALL hold no artifact's bytes but a version's notes' text, and
no credential. The artifacts and the claims beside them SHALL stay in the
store the host binds.

#### Scenario: The events of a publish and a promotion

- **WHEN** a version with two artifacts is published and promoted
- **THEN** the `Published` event names each artifact's digest, no event holds an artifact's bytes, and each claim beside each artifact is still in the bound store

### Requirement: No event of the store is removed or rewritten

timber SHALL never remove or rewrite an event of its store, and its
tables SHALL keep a row for each event, so a chain reads every
promotion appended to it, a move back among them
(`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved`).

#### Scenario: A promotion back

- **WHEN** `stable` is promoted to `0.2.0` and then back to `0.1.0`
- **THEN** the store holds both `Promoted` events, and `stable`'s chain answers both in order

### Requirement: A read says whether it was read from the source

A store with no backend SHALL answer as read from the source. A synced
store SHALL answer from the source only while its sync is connected, no
event waits to go, and its copy has caught up with its object; else as
last read, with the moment it was last read so and its sync's words, and
unreadable with those words where it was never read so
(`a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up`).

#### Scenario: The drive local

- **WHEN** the chain of `beta` is read from `timber_local`
- **THEN** it is answered as read from the source

#### Scenario: A copy behind its object

- **WHEN** `timber_d1`'s sync is connected with nothing waiting, and its copy holds the object's events up to event 1 while the object's head was event 3 when the sync connected
- **THEN** a read of `beta` is not answered from the source, and its words say that the copy of `timber_d1` has not caught up with its object

#### Scenario: A synced store cut off

- **WHEN** `timber_d1` was read from the source at a moment, then its sync loses its connection, and the chain of `beta` is read
- **THEN** the chain is answered as last read at that moment, with the sync's words

### Requirement: Status shows the store's sync

Status SHALL answer the sync of the drive's store beside its channels:
no backend, or whether it is connected, how many events wait to go, its
last error, and the cloud's refusal of a push with the event and the
reason, never an argument (`a-refused-push-waits-on-its-copy-and-is-shown`).

#### Scenario: A push the cloud refuses

- **WHEN** the cloud refuses a push of `v1.Refused` for a reason
- **THEN** status shows the store connected, the events that wait, and the refusal naming `v1.Refused` and the reason

### Requirement: Each refused act is a Refused event

Each refusal that a publish, a move, an apply or a signed policy's
record answers SHALL be one `v1.Refused` event naming the repository,
the act (`publish`, `promote`, `apply` or `policy`), and the branch, the
revision, the component, version, channel, installation and index where
the act names them, the refusing source by its seam's own name, its
words, the offer it refuses or null where it refuses none, and the
moment. An answer absent or unreadable SHALL record none.

#### Scenario: A publish refused

- **WHEN** a publish is refused because an output no verdict names, with the landing's words
- **THEN** the store holds one `v1.Refused` event of the act `publish` naming the revision, the source and its words

#### Scenario: The policy's move refused

- **WHEN** `timber follow` judges a version for `beta` whose artifact lacks a claim each version requires
- **THEN** the store holds one `v1.Refused` event of the act `promote` naming `beta`, the component, the version, the artifact and the claim found wanting

#### Scenario: An apply unreadable

- **WHEN** apply cannot reach `srv`'s target
- **THEN** no `Refused` event is recorded

#### Scenario: A signed policy refused

- **WHEN** `timber policy --signed` is given a signed policy that a signer who is no counted approver signed
- **THEN** the store holds one `v1.Refused` event of the act `policy` naming the branch, the revision the signed policy names and the refusal's words

### Requirement: The policy event takes the publish's permission

The `Declared` event SHALL name `timber.publish` in `x-permission`, the
permission of the `Published` event,
since the publish of a landing records both, and no other act records a
policy.

#### Scenario: The event's permission

- **WHEN** `v1/Declared.schema.json` and `v1/Published.schema.json` of the pinned set are read
- **THEN** each names `timber.publish` in `x-permission`

### Requirement: Each policy event is a row of the policies table

The store's tables SHALL keep a row of `policies` for each `Declared`
event, by its sequence, naming the repository, the branch, the
revision, the installations, the channels, what starts a publish and the changes that wait as
the event holds them, and the moment, so a branch's newest policy event is its row of the
greatest sequence.

#### Scenario: Two policies of one repository

- **WHEN** two policies that differ are recorded for `acme/app` in `timber_local`
- **THEN** `policies` holds two rows of `acme/app`, the second's sequence the greater, each as its event holds it

### Requirement: A Published event's link may be left out

The `Published` event's `link` SHALL NOT be required, so a publish with
no link, as a rebuild of an index that carries none records it, is
written with none. A `link` that is there SHALL name both its digest and
its envelope (`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: A publish with no link

- **WHEN** a store holds a `Published` event that names no `link`, and the publishes are asked
- **THEN** the event passes its check, and the drive store answers its publish with no link

#### Scenario: A link with no digest

- **WHEN** a `Published` event whose `link` names an envelope and no digest is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

### Requirement: A Published event names each output

Each `Published` event SHALL name each output of the version, in the order
its index names them, by the artifact's name in its ecosystem, its digest
and that ecosystem, as the index says them, and none where the version has
none. The notes are no output.

#### Scenario: A version with two outputs

- **WHEN** a version whose index names the file `cli`, the npm package `lib` and its notes is published
- **THEN** the event names the two outputs in that order, each with its digest and its ecosystem, and the notes under `notes` alone

### Requirement: A Published event carries the notes

Where the index names notes, the `Published` event SHALL carry the last
release tag, the commits the notes were rendered from, the digest of their
artifact, and their text, and `null` where it names none
(`a-versions-notes-are-rendered-by-the-version-rules-tool`). A secret, and a
path of a person's computer, SHALL stand in the text as weir's stand-in for
it (`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A path in the notes

- **WHEN** a version whose notes name `/Users/alice/app` is recorded
- **THEN** the text holds `<path>` in its place, and the publish is held

### Requirement: Long notes are cut after a line's end

The notes' text SHALL hold at most 65,536 UTF-16 code units. A longer text
SHALL be held as the whole lines that fit, with `cut` true, and `cut` SHALL
be left out where the text is whole. No version SHALL be refused for the
length of its notes.

#### Scenario: Notes longer than the store keeps

- **WHEN** a version whose notes are 70 lines of 1,000 characters each is recorded
- **THEN** the event holds the first 65 lines with `cut` true, and the digest of the whole

#### Scenario: Notes whose first line is too long

- **WHEN** a version whose notes are one line longer than 65,536 characters is recorded
- **THEN** the event holds an empty text with `cut` true, and the digest of the whole

### Requirement: The publishes table keeps each link

The store's tables SHALL keep, in the row of `publishes` for each
`Published` event, the link's digest and its envelope as the event holds
them, or none where it holds no link, so a reader checks a version's
publish from timber's store alone.

#### Scenario: A publish's row

- **WHEN** a publish with its link and a publish with none are recorded in `timber_local`
- **THEN** `publishes` holds two rows, the first naming the link's digest and its envelope as its event holds them, the second naming neither

### Requirement: Each policy a landing declares is a Declared event of its installations and channels

Each policy the drive store writes SHALL be one `v1.Declared` event
naming the repository, the branch, the landed revision, the moment, each
installation and each channel in force
(`timbers-records-are-events-of-its-store-for-each-drive`), in the policy
file's own keys (`names-use-the-domains-terms`). A part that the policy
gives none of SHALL be left out, but for a channel's `after` and an
installation's `agents`, which are always there. It SHALL hold no envelope
and no target's settings.

#### Scenario: A policy recorded

- **WHEN** a publish of revision `4f2a9c1` on `main` in a repository that declares no component hands the drive store a policy whose `production` follows `stable` and is applied by `{ ci = "github-actions" }`, and whose `eu` comes after `us`
- **THEN** the store holds one `v1.Declared` event naming `4f2a9c1`, `main`, `production` of `repository` following `stable` with `runs` `{ "ci": "github-actions" }`, and the channel `eu` of `repository` promoting from `us` and coming after `us`, and no envelope and no target

#### Scenario: An installation that names nothing that runs its apply

- **WHEN** a policy whose `site` follows `beta` and writes no `runs` is recorded
- **THEN** its `v1.Declared` event names `site` following `beta` and holds no `runs` for it

#### Scenario: An installation's rules for agents' acts

- **WHEN** a policy whose `production` has an agent's act wait for a yes of `@release`, which grants 30 minutes, is recorded
- **THEN** its `v1.Declared` event names `production` with `agents` `{ "policy": "manual", "approvers": ["@release"], "access": "30m" }`

#### Scenario: A channel whose followers see an installation

- **WHEN** a policy whose `stable` writes `followers_see = ["production"]` is recorded
- **THEN** its `v1.Declared` event names `stable` with `followers_see` `["production"]`

#### Scenario: An installation at its address

- **WHEN** a policy whose `production` follows `stable` at the address `https://acme.example` is recorded
- **THEN** its `v1.Declared` event names `production` following `stable` with `address` `"https://acme.example"`

#### Scenario: An installation the policy gives no address

- **WHEN** a policy whose `site` follows `beta` and gives no address is recorded
- **THEN** its `v1.Declared` event names `site` following `beta` and holds no `address` for it

### Requirement: A Declared event says what starts the publish

A `Declared` event SHALL hold what the policy's `[publish]` names as
`publish`, whose `runs` is the file's own, one of `ci`, `kind` and
`schedule` (`a-publish-names-what-runs-it-as-an-apply-does`). Where the
policy names nothing it SHALL hold no `publish`. timber SHALL start nothing
by it.

#### Scenario: Each form of runs

- **WHEN** policies are recorded whose `[publish]` names in turn `{ ci = "github-actions" }`, `{ kind = "timber/publish" }` and `{ schedule = "launchd" }`
- **THEN** each `v1.Declared` event holds `publish` with that one key and name in `runs`, and the drive store answers each as recorded

#### Scenario: A policy that names nothing

- **WHEN** a policy with no `[publish]` is recorded
- **THEN** its `v1.Declared` event holds no `publish`

#### Scenario: Two bindings

- **WHEN** the store holds a `v1.Declared` event whose `publish` has `runs` `{ "ci": "github-actions", "schedule": "launchd" }`
- **THEN** the drive store's policies are unreadable, saying that a publish's runs name not exactly one of `ci`, `kind` and `schedule`

### Requirement: A Declared event with no publish does not say what starts one

The drive store SHALL answer a `Declared` event with no `publish` as one that
does not say what starts a publish, and never as one that says that nothing
does, since an older timber wrote none whatever its policy named.

#### Scenario: A record of an older timber

- **WHEN** a branch's newest `v1.Declared` event was written by an older timber, and that branch's landing of the same policy, whose `[publish]` names `{ kind = "timber/publish" }`, is recorded
- **THEN** the older record is answered with what starts a publish not said, and one more event holds that kind

### Requirement: A Declared installation's machine stands beside ci alone

An installation's `runs` in a `Declared` event MAY name a `machine`, the
one that its CI job runs on, beside `ci`
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`).
The drive store SHALL answer it as recorded, and SHALL neither write nor
read a `machine` with no `ci` beside it.

#### Scenario: An installation whose CI job names its machine

- **WHEN** the store holds a `v1.Declared` event whose `cache` has `runs` `{ "ci": "github-actions", "machine": "macos-15" }`
- **THEN** the drive store answers `cache` as run by the CI `github-actions` on the machine `macos-15`

#### Scenario: A machine with no CI beside it

- **WHEN** the store holds a `v1.Declared` event whose `srv` has `runs` `{ "kind": "timber/apply", "machine": "macos-15" }`
- **THEN** the drive store's policies are unreadable, saying that an installation's runs name a machine with no `ci` beside it

### Requirement: A Declared event names each line of the policy that waits

Each entry of a `Declared` event's `waits` SHALL be a change of one channel
or one installation that waits for an approver's signature
(`a-changed-policy-counts-once-an-approver-signs-it`), naming the
revision that counts for it, its lines and the teams that may sign it. A
publish SHALL write no `waits`, since timber does not compare a landed
policy with the counted one yet.

#### Scenario: A channel that a merge lets move on its own

- **WHEN** a policy is recorded whose `stable` of `shop` waits with `channels.stable.policy` changed from `manual` to `auto`, which `@owners` may sign
- **THEN** its `v1.Declared` event holds in `waits` the `channel` `stable` with `changes` `[{ "key": ["channels", "stable", "policy"], "from": "manual", "to": "auto" }]` and `may_sign` `["@owners"]`, and no `installation`

#### Scenario: A policy whose waiting changes alone differ

- **WHEN** a policy is recorded that declares what its branch's newest one does, and nothing waits any more
- **THEN** the store holds one more `v1.Declared` event, with no `waits`

#### Scenario: A new installation

- **WHEN** a policy is recorded whose new installation `preview` waits
- **THEN** its `v1.Declared` event holds in `waits` the `installation` `preview` with one line, the key `["installations", "preview"]`, its whole table as `to` and no `from`

### Requirement: A line that waits gives its key and its values

Each line of a waiting change SHALL give its `key` in the policy file, from
the file's top, one name an entry, and at least one of `from`, the counted
policy's value, and `to`, the landed one's. Each SHALL be the file's own
value as JSON, or the digest of a file that the policy names.

#### Scenario: A root's file that changed

- **WHEN** a policy is recorded whose `stable` waits with another file as the `trusted_root` of the root `acme`
- **THEN** the line's `key` is `["roots", "acme", "trusted_root"]`, and its `from` and `to` are the two files' digests

### Requirement: The drive store holds what the schema of waits cannot say

The drive store SHALL write no waiting change with a null value. It SHALL
answer the policies as unreadable where an event's change names both or
neither of `channel` and `installation`, or has a line with neither `from`
nor `to`, or a null one. It SHALL answer each case of the cloud's table
`stores/timber/cases.json`, copied byte for byte, as the table says.

#### Scenario: A change of both a channel and an installation

- **WHEN** the store holds a `v1.Declared` event with a change that names `channel` and `installation`
- **THEN** the drive store's policies are unreadable, saying that a change names not exactly one of them

#### Scenario: A line with no value

- **WHEN** the store holds a `v1.Declared` event with a line that has neither `from` nor `to`
- **THEN** the drive store's policies are unreadable, saying that a line has neither

#### Scenario: A line whose value is null

- **WHEN** the drive store is given a policy with a waiting line whose `to` is null
- **THEN** it writes no event, saying that a line's value is null

### Requirement: Each event names an installation by one key

Each event that names what follows a channel SHALL name it
`installation`, `Declared` SHALL hold its list as `installations`, and
a channel's `after` SHALL list installations.

#### Scenario: A report's event names its installation

- **WHEN** apply converges `srv` and the drive store records its report
- **THEN** the store's `Reported` event names `srv` under `installation`

### Requirement: A Declared installation's address may be left out

A `Declared` event's installation SHALL NOT require `address`, so an
installation with no address is written with none. An
`address` that is there SHALL be text that starts `https://` and holds
no space, a limit both ends check
(`a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: An address over http

- **WHEN** a `Declared` event whose installation names `address` `"http://site.acme.example"` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The policies table keeps each address

- **WHEN** a policy declaring `staging` at `https://staging.acme.example` and `prod` with no address is recorded in `timber_local`
- **THEN** the row of `policies` holds the installations as the event holds them, `staging` with its `address` and `prod` with none

### Requirement: A Declared channel names its gate

Each channel of a `v1.Declared` event SHALL name its gate in the gate's
words beside `promotes_from` and `after`: `policy`, `auto` or `manual`;
`require`, each claim a move into it requires, the claims each version
requires first, each with its `kind`, its `check`, `installation`, `suite`
or `soak_time` where it names one, and its `signers` by the policy's names; and
`approvers`, each team its policy names, `@<name>`
(`a-stores-gate-records-use-the-gates-words`).

#### Scenario: A manual stable and an auto beta

- **WHEN** a policy whose acceptance requires a verdict of `set:boot` from `sluice`, whose `stable` is manual, bound to `beta`, requires a review from `qa` and names the team `@release` as its approvers, and whose `beta` writes no line, is recorded
- **THEN** its `v1.Declared` event names `beta` with `policy` `"auto"`, `require` the verdict of `set:boot` by `sluice` and no `approvers`, and `stable` with `policy` `"manual"`, `require` that verdict and then the review by `qa`, and `approvers` `["@release"]`

#### Scenario: A manual channel that names no approver

- **WHEN** a policy whose `stable` is manual and names no approvers is recorded
- **THEN** its `v1.Declared` event names `stable` with `policy` `"manual"` and no `approvers`, which reads as none named

#### Scenario: The channel a manual installation makes

- **WHEN** a policy whose installation `prod` follows `stable`, manual, naming the team `@release` as its approvers, is recorded
- **THEN** its `v1.Declared` event names `prod` following the channel `prod`, and the channel `prod`, bound to `stable`, with `policy` `"manual"` and `approvers` `["@release"]`

#### Scenario: A channel an after makes

- **WHEN** a policy whose `eu` comes after `us`, and whose signer `deployer` may claim a report, is recorded
- **THEN** its `v1.Declared` event names `eu` with `policy` `"auto"`, and in `require` a report of `us` by `deployer`

#### Scenario: The policies table keeps each channel's gate

- **WHEN** a policy declaring `beta` auto and `stable` manual naming `@release` is recorded in `timber_local`
- **THEN** the row of `policies` holds the channels as the event holds them, each with its `policy`, its `require` and its `approvers`

### Requirement: A Declared channel's gate may be left out

The `Declared` event SHALL require none of `policy`, `require` and
`approvers` of a channel, and a channel that names none SHALL read as one
with no promotion policy, no claim and no approver.

#### Scenario: A channel that names no gate

- **WHEN** a store holds a `v1.Declared` event whose channels name no `policy`, `require` or `approvers`, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each of its channels with no promotion policy, no claim and no approver

### Requirement: A Declared channel's gate holds to limits both ends check

A `v1.Declared` channel's `policy` SHALL be `auto` or `manual`, each
`kind` in its `require` the name of one of timber's claim kinds, each
check, installation and signer text of one character or more, and each
approver `@` and a name with no `@` and no white space, limits that
both ends check (`a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: A promotion policy there is not

- **WHEN** a `v1.Declared` event whose channel names `policy` `"sometimes"` is checked
- **THEN** the check refuses it naming the event, and timber's event has no word for it to write

#### Scenario: A claim kind there is not

- **WHEN** a `v1.Declared` event whose channel's `require` names the kind `"vibe"` is checked
- **THEN** the check refuses it naming the event, and timber's event has no word for it to write

#### Scenario: Every claim kind written and read back

- **WHEN** a policy whose channel requires one claim of each kind that a channel can require, a check among them, is recorded, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each claim as given

#### Scenario: An approver of no characters

- **WHEN** a `v1.Declared` event whose channel names `approvers` `[""]`, `["@"]` or `["mbr_7Q2"]` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

### Requirement: Each signed policy is a PolicySigned event carrying its claim

Each signed policy that the drive store holds SHALL be one
`v1.PolicySigned` event of the repository, the branch, the landed revision,
the policy's digest, each channel and each installation whose counted
policy it moves, and its offer, null where a person signed with timber's
command. It carries the envelope whole, as the member signed it, with its
digest. The signed policies SHALL be the `PolicySigned` events in their
order.

#### Scenario: A signed policy's event

- **WHEN** `casey` signs the policy at revision `4f2a9c1` on `main`, and it is recorded
- **THEN** the store holds one `v1.PolicySigned` event naming `4f2a9c1`, `main` and the policy's digest, whose envelope is byte for byte the one `casey` signed

#### Scenario: A signed policy that moves no installation

- **WHEN** a signed policy that moves `stable` and no installation is recorded
- **THEN** its `v1.PolicySigned` event holds `installations` empty

### Requirement: The signed policy event takes the promotion's permission

The `PolicySigned` event SHALL name `timber.promote` in `x-permission`,
the permission of the `Promoted` event. Both record what a member signed
about who moves a channel, and a host that may record a person's move may
record the signed policy that decides who signs it.

#### Scenario: The event's permission

- **WHEN** `v1/PolicySigned.schema.json` and `v1/Promoted.schema.json` of the pinned set are read
- **THEN** each names `timber.promote` in `x-permission`

### Requirement: Each signed policy is a row of the signed_policies table

The store's tables SHALL keep one row of `signed_policies` for each
`PolicySigned` event, by its sequence. The row names the repository, the
branch, the revision, the policy's digest, the envelope's digest, the
envelope, the channels and the installations, as the event holds them.

#### Scenario: Two signed policies of one repository

- **WHEN** two signed policies are recorded for `acme/app` in `timber_local`
- **THEN** `signed_policies` holds two rows of `acme/app`, the second's sequence the greater, each as its event holds it

### Requirement: An event that timber does not read is no row of timber's

The store SHALL hold each event of its schema that the cloud writes and
timber reads nothing of, a closed channel, a policy's
landing, a carried run and a signed policy offered, and its materializer
SHALL write no row
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: A start of an apply committed

- **WHEN** the first example of `v1.ApplyStarted` is committed with a publish, a policy and a refusal
- **THEN** the commit is taken, and the tables hold the start's row in `starts` beside the rows of the publish, the policy and the refusal

#### Scenario: A landing of a policy committed

- **WHEN** the first example of `v1.PolicyLanded` is committed with a publish, a policy and a refusal
- **THEN** the commit is taken, and the tables hold the rows of the publish, the policy and the refusal alone

### Requirement: A command too old to start the serving process holds the store alone

A write to a synced drive where no serving process answers, by a timber
older than the newest that has run as that process, SHALL start none. It
SHALL say why on standard error, naming the newer version, and SHALL
open the store alone, so its events wait on the host for the next
serving process.

#### Scenario: A build with no version writes

- **WHEN** a serving process of 0.51.0 has run and ended, and a timber with no version records a publish for the synced drive `d1`
- **THEN** the publish is recorded in `timber_d1`, no process is started, and standard error names 0.51.0

#### Scenario: A build with no version reads

- **WHEN** in the same place, that timber reads the chain of `beta`
- **THEN** it opens the store alone and says nothing of the process

### Requirement: A command whose connection closed takes a way again

A command whose serving process has ended SHALL take a way to the store
again, as its first act did, and SHALL send again an ask that the
process did not take: one whose line it could not write, or that the
process answered by saying that it ends. Where a service manager started
that process, the command SHALL wait up to 30 seconds for the next one
and SHALL start none. Any other ask with no answer SHALL be unreadable,
and SHALL NOT be sent again.

#### Scenario: A hand-over between two acts

- **WHEN** a command has recorded a publish, a newer command then has the process end and another answers, and the first command records a promotion
- **THEN** the promotion is recorded through the new process

#### Scenario: A service manager's process between two acts

- **WHEN** in the same case the process was started with `--managed`, and the next answers three seconds after the command's ask
- **THEN** the command waits, is answered by it, and started none

#### Scenario: An ask that crosses with the end

- **WHEN** a command writes the record of a publish as the process ends, and the process says that it ends in place of an answer
- **THEN** the command sends the record to the next process, and the store holds the publish one time

#### Scenario: A killed process

- **WHEN** the process is killed after a command has written the record of a publish and before the answer
- **THEN** the command is unreadable naming the process, and sends the record to no other

### Requirement: Four commands hold the store for each act alone

Outside a job, `timber publish`, `timber follow`, `timber promote` and
`timber qualify` SHALL let go of the store, or of their socket to the
serving process, at the end of each act on it, and SHALL take a way to it
again at the next. So they SHALL hold no store while they build, sign,
call the registry or ask the landing for a check
(`a-call-that-can-wait-never-holds-a-queue`).

#### Scenario: A second command while a publish builds

- **WHEN** no serving process answers, `timber publish` has read `timber_local` and builds, signs or calls the registry, and a second command reads `timber_local`
- **THEN** the second command is answered at once, and the publish then records its version

#### Scenario: A second command while a qualify asks for a check

- **WHEN** no serving process answers, `timber qualify` has read `timber_local` and asks the landing to run a check, and a second command reads `timber_local`
- **THEN** the second command is answered at once

#### Scenario: Another promotion recorded meanwhile

- **WHEN** `timber promote` has read the head of `beta`, and another command appends a promotion to `beta` while the first signs its own
- **THEN** the first command's append is refused as not after the head, and the chain holds the other's promotion alone

#### Scenario: A job's publish

- **WHEN** `timber publish` runs in a job
- **THEN** it holds its store alone from its first act to its end

### Requirement: A recorded refusal holds no path of the computer

In every store, a `Refused` event SHALL hold a stand-in, such as
`<path>`, for each path of the computer and each secret in the refusing
source and in the words that the core hands the drive store verbatim,
since a drive that is local today sends its whole history once it joins a
cloud. The command SHALL print the words as they were said.

#### Scenario: A path in a synced store

- **WHEN** an act on the synced drive `d1` is refused with words that name `/Users/casey/app`
- **THEN** the event of `timber_d1` holds the words with `<path>` in its place, and the command prints them whole

#### Scenario: A path in a store with no sync

- **WHEN** the same act is refused on the drive `local`
- **THEN** the event of `timber_local` holds the words with `<path>` in its place, and the command prints them whole

### Requirement: A publish's record names its layout's folder

In a store with no sync, a `Published` event SHALL name a layout by its
folder as it is, with no stand-in, since each reader of the version opens
the store that the event names.

#### Scenario: A layout named with a tilde

- **WHEN** a version is published on the drive `local` with `layout = "~/.local/share/timber/layout"`, and `timber status` and `timber apply` then run in another clone of the repository
- **THEN** status names the version in that layout, and the apply reads the version from it

### Requirement: A read of an event leaves out what its schema lacks

timber SHALL read an event of its store without each property that the
event's schema lacks, and SHALL hold the rest to the schema
(`a-reader-ignores-properties-its-pinned-set-lacks`). It SHALL write no
event with such a property.

#### Scenario: A property that the schema lacks

- **WHEN** a `v1.Reported` event with a property that its schema does not hold is written, and one is read
- **THEN** the write is refused naming the property, and the read gives the event without it

### Requirement: A place is the event's number once its object took it

timber's store SHALL answer an envelope's place by the number of the event
that holds it, only while nothing of the store waits for its object and
the copy has caught up. Otherwise it SHALL answer the envelope as held
with no place yet. A store with no backend SHALL answer the number at
once.

#### Scenario: A write not yet taken

- **WHEN** a host records a promotion while its store's object cannot be reached, and its place is asked
- **THEN** it is held with no place yet, and has a place once the object took it

#### Scenario: A store with no backend

- **WHEN** a promotion is recorded in the drive `local` as the store's third event, and its place is asked
- **THEN** the place is number 3 of the store `timber` in the drive `local`

### Requirement: Each start, run, lapse and ask is an event of the published form

The drive store SHALL write a start as `v1.ApplyStarted`, a run's begin as
`v1.ApplyJobStarted`, its end as `v1.ApplyFinished`, a lapse as `v1.ApplyTimedOut`
and an ask at a computer as `v1.ApplyRetryRequested` with `member` null, each with
every field of its published form
(`timber-records-each-apply-start-in-its-own-store`).

#### Scenario: A run that could not read its key

- **WHEN** a start, its run's begin and an end `unreadable` are recorded for `live` of `site`
- **THEN** the store holds a `v1.ApplyStarted`, a `v1.ApplyJobStarted` and a `v1.ApplyFinished` whose `answer` is `{"type": "unreadable", "source": …, "words": …}`, the last two with one `run` and the start's id

#### Scenario: An ask at a computer

- **WHEN** an ask of `live` is recorded on a host
- **THEN** the store holds a `v1.ApplyRetryRequested` with its own `id`, the start that it names and `member` null

### Requirement: The table of starts keeps each of the five events

The table `starts` SHALL hold a row for each of the five events, by its sequence,
naming the repository, the component, the installation, the start and the event as
the store holds it, whoever wrote it. It SHALL say of no row that it counts, since
only the rule of when says that.

#### Scenario: The cloud's start and a host's run

- **WHEN** the cloud's start of `live` syncs to a host, and the host's run records its begin
- **THEN** `starts` holds two rows of `live`, the start's sequence the smaller

### Requirement: What ends a run together is one commit

The drive store SHALL commit the report of a converged run and its end together,
the report first, and the refusal of a refused run with its end, so no reader sees
one without the other.

#### Scenario: A commit that the store refuses

- **WHEN** the store refuses the commit of a report and its end
- **THEN** the tables hold neither, and the record answers unreadable with the store's words

### Requirement: The socket's protocol names the records of a run

The protocol of the drive store's socket SHALL have a later number once its serving
process takes the records of a start and a run and answers an installation's
events, so no command hands them to a process that can't read them.

#### Scenario: A serving process of the version before

- **WHEN** `timber apply` reads the `hello` of a serving process of the protocol before
- **THEN** it treats it as any older process, and hands it no start
