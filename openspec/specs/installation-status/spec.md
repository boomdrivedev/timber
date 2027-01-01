# installation-status Specification

## Purpose
What `timber status` answers of a branch's installations: each
installation the policy declares, what it should run from its channel's
head and what it runs from its newest counted report, its state, what it
waits on and the versions between with their notes, with four counts of
them, the reports fetched into the host's copy and read from it where
the store does not answer (37, 41, 60, 98, 132, 134).

## Requirements

### Requirement: Status shows every installation the policy declares

Beside the channels and the record, status SHALL answer every
installation the policy declares at the branch's landed head (136), of
the component asked where status names one, in the policy seam's order,
each with its name, its component, the channel it follows, whether it
waits, and the teams it names as its approvers (41, 97, 98). Where the landed head or the
policy's installations cannot be read, the part SHALL be that answer,
the channels and the record shown as they are (58).

#### Scenario: Two installations of one component

- **WHEN** the policy declares `srv`, which moves on its own on `stable`, and `desk`, which waits on `stable` with the team `@ops` its approvers
- **THEN** status names both, `srv` on `stable` not waiting and `desk` on the channel made for it, waiting, with `@ops` its approvers

#### Scenario: One component asked

- **WHEN** status is asked for one of two declared components
- **THEN** only that component's installations are shown, and the counts are of those alone

### Requirement: A policy declaring no installation answers an empty list

Where the policy at the landed head declares no installation, the
installations' part SHALL answer an empty list with four counts of none,
the policy's own answer, never absent (58).

#### Scenario: No installation declared

- **WHEN** the policy at the landed head declares no installation
- **THEN** the installations' part answers an empty list with four counts of none

### Requirement: What an installation should run is its channel's head as status shows it

What an installation should run SHALL be the head of the chain of the
channel it follows, as the channels part of the same status answers
it: a version and its index, empty, or that chain's own answer, read
once for both parts (40, 88, rule core.50).

#### Scenario: The head the channels part shows

- **WHEN** `stable` is at 0.4.0 and `srv` follows it
- **THEN** `srv` should run 0.4.0 at the index the channels part names for `stable`'s head

#### Scenario: A chain that cannot be read

- **WHEN** the drive store answers the chain of the channel `srv` follows unreadable with its words
- **THEN** what `srv` should run carries that answer verbatim, and its state is unread naming it

### Requirement: What an installation runs is its newest counted report

What an installation runs SHALL be its newest counted report among the
reports the drive store holds of that installation and component, with its
version, its index, the time the target says it converged, the apply's
moment, the claim's digest and its signer (43, 91, 98). It SHALL never
be asked of a target or of the store (60). Where no report counts, it
SHALL be absent naming the installation, saying so where the policy lets
no signer claim one of it (58).

#### Scenario: Two reports, the later counted

- **WHEN** `srv` reported 0.3.0 from an apply at 10:00 and 0.4.0 from an apply at 11:00, both by a signer whose kinds hold `report`
- **THEN** `srv` runs 0.4.0, with the converged time its report names, and the fake target records no call

#### Scenario: A report by a signer that may not report

- **WHEN** the only report of `srv` is signed by a signer whose kinds lack `report`
- **THEN** what `srv` runs is absent naming `srv`, and its state is unread with that reason

#### Scenario: A policy that lets no signer report

- **WHEN** the policy lists no signer with `report` among its kinds
- **THEN** what each installation runs is absent, saying the policy lets no signer claim a report

#### Scenario: A later report by another installation's signer

- **WHEN** `mac`, which names `production`, reported `production` at 0.3.0, and `job`, which names `staging` alone, later reported `production` at 0.4.0
- **THEN** `production` runs 0.3.0, by `mac`

### Requirement: An installation that has not reported is shown as no fault

Where the drive store, read from its source, holds no report of an
installation that a signer may report, what it runs SHALL be absent on one
line, saying that there is no report yet. Status and the page SHALL show its
state as `no report yet`, or `nothing is live yet` where its channel is empty,
and never as `unreadable`. A version may be live with no report, so only an
empty channel SHALL say that nothing is.

#### Scenario: Before the first deploy

- **WHEN** `beta` holds 0.1.0, and no report of `srv`, which follows it, is held
- **THEN** status shows `srv` as `no report yet on lib/beta`, and beneath it one line, that the store holds no report yet of what `srv` runs

### Requirement: A report counts without reaching a signer

A report SHALL count only through a signer the policy's answer for a
layout lists as one that may claim a report of its installation, told by
the signer profiles bound verify-only, none of which reaches a key
service (116, rule core.7, 60, C.7). Status SHALL tell the reports
newest first and stop at the first that counts. A report whose signer
cannot be told before one counts SHALL make what the installation runs
unreadable naming what could not be told, never passed over (rule
core.42).

#### Scenario: A report only a key service could tell

- **WHEN** `srv`'s newest report carries a P-256 signature and the policy lists its signer by a KMS key ARN
- **THEN** what `srv` runs is unreadable naming the key, saying status reaches no key service, and no request reaches KMS

#### Scenario: An older report that cannot be told

- **WHEN** `srv`'s newest report counts through a host key and an older one carries a signature only a key service could tell
- **THEN** `srv` runs the newest report's version, and the older one is never told

#### Scenario: A listing this host cannot read, for another installation

- **WHEN** the policy lists a signer that no bound signer profile reads, naming `production` alone, `staging`'s newest report counts through a host key, and the drive store holds a report of `production`
- **THEN** `staging` runs that report's version, and what `production` runs is unreadable naming the listing

### Requirement: Each installation's state

An installation SHALL be unread, carrying the reason, where what it
should run or what it runs is not answered; behind where its newest
counted report names another index than its channel's head (rule
core.4); waiting where it waits and the channel its own is bound to is
at another index than its own; and running what it should otherwise
(98). A waiting installation that is behind SHALL be behind.

#### Scenario: Behind

- **WHEN** `stable` is at 0.4.0 and `srv`'s newest counted report names 0.3.0
- **THEN** `srv` is behind

#### Scenario: Waiting on a person

- **WHEN** `desk` waits on `stable`, its own channel is at 0.3.0, `stable` is at 0.4.0, and `desk`'s newest counted report names 0.3.0
- **THEN** `desk` is waiting, naming `stable` at 0.4.0 and its approvers `@ops`

### Requirement: An empty channel is unread and an after is never waiting

An installation whose channel is empty SHALL be unread, saying that its
channel is empty, and that nothing is live yet where no report of it is held;
and one that comes
after others SHALL never be waiting on a person, since its channel
moves on reports (37, 98).

#### Scenario: An empty channel

- **WHEN** `srv` follows a channel whose chain holds no promotion
- **THEN** `srv` is unread, saying on one line that nothing is live yet and its channel is empty, and is counted among those that cannot be read

#### Scenario: After another, its channel apart from the one it is bound to

- **WHEN** `second` comes after `first`, runs its channel's head, and the channel its own is bound to is at another index
- **THEN** `second` is running what it should, never waiting

### Requirement: What an installation waits on

Beside its state, status SHALL answer what an installation's channel
moves on: for one that waits, the teams it names as its approvers, or
any member that may claim a promotion where it names none, and the
channel its own is
bound to with that channel's head; for one that comes after others, the
installations its channel comes after; and nothing for one that moves on
its own (37, 41, 97, 132).

#### Scenario: An installation after another

- **WHEN** `second` comes after `first`
- **THEN** `second` names `first` as what its channel moves on, and is never waiting on a person

### Requirement: The versions between what an installation runs and what it should

Beside an installation that is behind, status SHALL answer the versions
between what it runs and what it should, ahead where what it should run
is higher by semantic precedence and back where it is lower (23, 134):
the component's tags the landed head reaches above the lower and at or
below the higher, releases only, with the higher where it is a
prerelease, in ascending order, each by version and its tag's revision.

#### Scenario: Two versions ahead

- **WHEN** tags 0.2.0, 0.3.0 and 0.4.0 are landed, `stable` is at 0.4.0, and `srv` runs 0.2.0
- **THEN** `srv`'s between is ahead with 0.3.0 and 0.4.0

#### Scenario: Back

- **WHEN** `stable` was moved back to 0.2.0 and `srv` still runs 0.4.0
- **THEN** `srv`'s between is back with 0.3.0 and 0.4.0, the versions whose changes it leaves

#### Scenario: A version the channel skipped

- **WHEN** `stable` moved from 0.2.0 straight to 0.4.0, and `srv` runs 0.2.0
- **THEN** `srv`'s between holds 0.3.0's notes as well as 0.4.0's

#### Scenario: Prereleases between

- **WHEN** tags 0.3.0, 0.4.0-rc.1 and 0.4.0 are landed, `srv` runs 0.3.0, and its channel is at 0.4.0
- **THEN** `srv`'s between holds 0.4.0 alone

### Requirement: Each version between carries its notes

Each version between SHALL carry its notes rendered from the landed
history as the channels' changelog renders them, once per status and
asking no store (21, 60, 134). An installation that is not behind SHALL
answer no versions between.

#### Scenario: The notes of the versions between

- **WHEN** `srv` is behind by 0.3.0 and 0.4.0, and `stable`'s changelog holds 0.4.0
- **THEN** each version between carries its notes, 0.4.0's byte for byte the changelog's, and the store records no call for them

#### Scenario: Not behind

- **WHEN** `srv` runs what it should, waits, or cannot be read
- **THEN** status answers no versions between for it

### Requirement: Each version between is its own answer

A version between whose notes cannot be rendered SHALL be that
version's unreadable answer, every other version shown (rule core.19).
Tags that cannot be read, or a version that does not parse as a
semantic version, SHALL make the versions between unreadable naming it,
never empty. The installation's state, what it should run and what it
runs SHALL be shown as they are.

#### Scenario: One version's notes cannot be rendered

- **WHEN** one version between is tagged at a revision whose notes' template the version rule's tool cannot read
- **THEN** that version's notes are unreadable naming the template with the tool's words, the other versions' notes are shown, and status exits 0

#### Scenario: A commit the history no longer holds

- **WHEN** a commit between what `srv` runs and what it should is no longer in the local history
- **THEN** the versions between are unreadable naming the tags the head reaches, with git's words naming the commit, and `srv`'s state, what it should run and what it runs are shown as they are

### Requirement: The four counts are of the installations shown

The installations' part SHALL carry how many of the installations it
lists run what they should, how many are behind, how many wait on a
person and how many cannot be read, each installation in exactly one
count, beside the list (132).

#### Scenario: One of each

- **WHEN** four installations are shown, one running what it should, one behind, one waiting and one unread
- **THEN** the part's counts are one, one, one and one

### Requirement: The installations on the command line

`timber status` SHALL print the four counts under `installations`, then
each installation on its own line with its state, what it should run and
what it runs with when it converged, saying where the reports were read
as last fetched, and the notes of each version between indented beneath
it; `--json` SHALL carry the part in the one answer form (57).

#### Scenario: An installation behind, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json` while `srv` is behind by two versions
- **THEN** the text prints `srv` behind with both versions and their notes indented beneath, and the JSON carries the same part, counts and versions, value for value

### Requirement: The drive store answers the reports as it last read them

Where the drive store answers an installation's reports as last read, status
SHALL answer what the installation runs from them, saying when they were
read and carrying the drive store's words verbatim. Reports the drive store
cannot read SHALL make what the installation runs unreadable with its
words, and status SHALL exit 0 (58, 59, 60).

#### Scenario: The store's sync cut off

- **WHEN** the drive store answers `srv`'s reports as last read at a moment with the words `connection refused`
- **THEN** status shows `srv` running what its newest counted report names, saying it was read at that moment with `connection refused`, nothing refused

#### Scenario: Reports that cannot be read

- **WHEN** the drive store's reports of `srv` are faulted unreadable with the words `database disk image is malformed`
- **THEN** what `srv` runs is unreadable with those words, its state is unread, and status exits 0

### Requirement: Status shows what runs each installation's apply

Status SHALL answer, with each installation it shows, what runs its
apply as the policy's installations answer it at the landed head, a CI
service, a kind, a scheduler or a preview with its name, or nothing where the
installation names none (`an-apply-runs-wherever-the-operator-binds-it`).
It SHALL read it from the policy alone and reach nothing that it names.

#### Scenario: An installation applied by the repository's CI

- **WHEN** the policy declares `srv`, on `stable`, applied by the CI service `github-actions`
- **THEN** status answers `srv` applied by the CI service `github-actions`, and no target is asked anything

#### Scenario: An installation that names nothing

- **WHEN** the policy declares `desk`, which names nothing that runs its apply
- **THEN** status answers `desk` with nothing that runs its apply, and its state as before

### Requirement: What runs each apply on the command line

`timber status` SHALL print what runs an installation's apply on the
installation's line as `applied by`, then `ci`, `kind`, `schedule` or `preview`,
then the name, and nothing of it for an installation that names none;
`--json` SHALL carry it as the installation's `applied_by`, as the
policy's installations answer writes it, and no `applied_by` for one
that names none (57).

#### Scenario: Two installations, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json`, and the policy declares `srv` applied by the kind `timber/apply` and `desk` naming nothing
- **THEN** the text prints `applied by kind timber/apply` on `srv`'s line and nothing of it on `desk`'s, and the JSON carries `srv`'s `applied_by` as `{ "kind": "timber/apply" }` and no `applied_by` for `desk`

### Requirement: Each version status shows names each installation that runs it

Status SHALL answer, with each version of its published part, each
installation of the version's component whose newest counted report, as
the installations part answers what it runs, names the version's index,
in the installations part's order, each with the time its target says it
converged and the apply's moment that report names (43, 91, 98,
`a-follow-carries-where-the-publisher-runs-each-version`).

#### Scenario: One version on two installations

- **WHEN** `production` and `staging` each last reported `0.4.0`'s index, by a signer whose kinds hold `report`, and `0.3.0` was published before it
- **THEN** status's `0.4.0` names `production` and `staging`, each with the converged time and the apply's moment its report names, and `0.3.0` names none

#### Scenario: A version rolled back to

- **WHEN** `srv` reported `0.4.0` from an apply at 10:00 and `0.3.0` from one at 11:00
- **THEN** `0.3.0` names `srv` with the converged time of the report of 11:00, and `0.4.0` names none

### Requirement: Where a version runs is read as the installations part reads it

A version SHALL name only installations whose newest counted report the
installations part answers, so an installation whose report is absent
or unreadable SHALL be in no version's list and SHALL show its own
answer in the installations part. Where the installations part is not
answered, each version SHALL carry that answer in place of its list, and
status SHALL reach no target or signer for it (60).

#### Scenario: An installation whose report cannot be read

- **WHEN** `production` last reported `0.4.0`'s index, and `staging`'s reports are faulted unreadable
- **THEN** `0.4.0` names `production` alone, and the installations part shows `staging` unreadable with the store's words

#### Scenario: A head not landed

- **WHEN** the local branch's head is a revision the landing has not landed, and `0.4.0` was published
- **THEN** `0.4.0` is answered with its entry and notes, and where it runs carries the installations part's refusal naming the branch and the revision

### Requirement: Where each version runs on the command line

`timber status` SHALL print, beneath each published version's line and
above its notes, one line for each installation that runs it, as
`runs on` then the installation's name, then `since` and the time its
target says it converged, and nothing for a version that runs nowhere or
whose list is not answered; `--json` SHALL carry each version's `runs`
in the one answer form, a list of `installation`, `converged_at` and
`reported_at`, the moment of the apply that reported it (57).

#### Scenario: A version on two installations, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json` while `production` and `staging` run `0.4.0`, converged at `2026-12-05T14:02:11Z` and `2026-12-04T09:00:00Z`
- **THEN** the text prints `runs on production since 2026-12-05T14:02:11Z` and `runs on staging since 2026-12-04T09:00:00Z` beneath `0.4.0`'s line, and the JSON carries `0.4.0`'s `runs` as `ok` with both, value for value

### Requirement: Status shows each installation's setup

Status SHALL answer, with each installation it shows, the names of its
setup as the policy's installations answer them at the landed head, in
the order of their install, or none where the installation names none
(`an-installation-applied-in-ci-names-its-setup`). It SHALL read the
setup from the policy alone, and install and reach nothing that it
names.

#### Scenario: An installation applied in CI with its setup

- **WHEN** the policy declares `srv`, on `stable`, applied by the CI service `github-actions`, with the setup `proto`
- **THEN** status answers `srv` with the setup `proto`, and no target is asked anything

#### Scenario: An installation that names no setup

- **WHEN** the policy declares `desk`, which names no setup
- **THEN** status answers `desk` naming no setup, and its state as before

### Requirement: Each setup on the command line

`timber status` SHALL print an installation's setup on its line, after
what runs its apply, as `setup` then its names in the order of their
install, separated by `, `, and nothing of it for an installation that
names none; `--json` SHALL carry it as the installation's `setup`, a
list of its names in that order, and no `setup` for one that names none
(57). timber's action reads the setup from that list.

#### Scenario: Two installations, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json`, and the policy declares `srv` applied by the CI service `github-actions` with the setup `mise` and then `proto`, and `desk` naming no setup
- **THEN** the text prints `applied by ci github-actions; setup mise, proto` at the end of `srv`'s line and nothing of a setup on `desk`'s, and the JSON carries `srv`'s `setup` as `["mise", "proto"]` and no `setup` for `desk`

### Requirement: The status shows each installation's newest start

`timber status` SHALL give, beneath each installation that has one, its newest start
that counts: its version, its try, and that it waits for a run, runs since a moment,
lapsed, or ended, with the answer and the source's words
(`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`). `--json`
SHALL carry the same as the installation's `start`. A start that converged on the
version that runs SHALL give no line.

#### Scenario: A deploy that runs

- **WHEN** a run of `live`'s start of `0.4.0` began at 14:00 and has no end
- **THEN** the line beneath `live` gives `0.4.0`, the try and that it runs since 14:00, and the JSON's `start` holds the same

#### Scenario: An installation with no start

- **WHEN** no start of `live` is held
- **THEN** its lines are as without this requirement, and the JSON's `start` is null

### Requirement: The status of a pattern shows the newest start of its channels

For an installation that follows a pattern of channels, `timber status` SHALL give
the newest start that counts of them all, with the channel that it was made for.

#### Scenario: An installation that follows a pattern

- **WHEN** `preview` follows `alpha/*`, and the cloud made a start for `alpha/x` and then one for `alpha/y`
- **THEN** the line beneath `preview` gives the start for `alpha/y` and names `alpha/y`

### Requirement: The status says what a stopped deploy waits for

For a newest start that lapsed or ended other than converged, `timber status` SHALL
give when the rule of when tries again, or, where only a new fact starts it, name
`timber apply <installation> --again`. Once a new fact came, it SHALL say that the
next try is due now. For an installation that follows a pattern, which no computer
starts, it SHALL name the next move of the start's channel in place of `--again`.

#### Scenario: A deploy that could not read its key

- **WHEN** the newest start of `live` ended `unreadable` at 14:02 with the words of its keys' store, and its wait ends at 14:15
- **THEN** the line gives `unreadable`, 14:02, those words and the next try at 14:15

#### Scenario: A deploy that was refused

- **WHEN** the newest start of `live` ended `refused`
- **THEN** the line gives the refusal's words and `timber apply live --again`, and no next try

#### Scenario: A move after a refusal

- **WHEN** the newest start of `live` ended `refused`, and its channel moved since
- **THEN** the line says that the next try is due now, and does not name `--again`
