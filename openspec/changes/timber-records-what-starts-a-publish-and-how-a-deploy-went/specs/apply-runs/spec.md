# Spec Delta

## Purpose

The runs of `timber apply`: under which start each one works, what it records of
its begin and its end in timber's store, and when it ends itself, so everyone on
the drive can read how a deploy went.

## ADDED Requirements

### Requirement: An apply runs only under a start that counts

`timber apply` SHALL hand the target a version only under a start that counts by
the crate `timber-starts`, and SHALL hold no rule of its own
(`a-start-counts-only-where-timbers-rule-makes-it`,
`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run`).
Under any other start it SHALL read no key, change nothing and write no end, and
SHALL say why.

#### Scenario: A start that a move replaced

- **WHEN** `timber apply live --start <id>` names a start that a later start replaced before a run began
- **THEN** the apply says which start replaced it, exits 0, and the fake target records no call

#### Scenario: A start of another installation

- **WHEN** the start named is of `live` of `web`, and the apply is of `live` of `site`
- **THEN** the apply is refused naming both, exits 1, and records no begin

#### Scenario: A start that the store does not hold

- **WHEN** no event of the store has the start's id
- **THEN** the apply is absent naming the id, exits 4, and records no begin

### Requirement: A host's apply writes its own start

On a host with no start given, `timber apply` SHALL ask the rule at the present
time, whatever the installation's binding, and SHALL write the start that the rule
makes, `by` the command line. Where the rule makes none, it SHALL write none, say
why and exit 0.

#### Scenario: A version to put live

- **WHEN** `live` runs `0.3.0`, its channel names `0.4.0`, and `timber apply live` runs on a host
- **THEN** the store holds a start of `0.4.0` at try 1 `by` `command-line`, then its begin

#### Scenario: A run that goes on elsewhere

- **WHEN** another computer's run holds a start of `live`
- **THEN** `timber apply live` says so with that start and when it lapses, exits 0, and writes no event

#### Scenario: A deploy that was refused

- **WHEN** the newest start of `live` ended `refused`, and nothing changed since
- **THEN** `timber apply live` gives the refusal's words, names `--again`, exits 0, and writes no event

### Requirement: A host goes on only once the cloud took what it wrote

Where the store has the cloud, a host SHALL wait up to 30 seconds for the cloud to
take its start, and then its begin, before it reads whether each counts. Where the
cloud took it not, the apply SHALL be unreadable with the sync's words and change
nothing. A store with no backend SHALL be its own order.

#### Scenario: The cloud is away

- **WHEN** the store's sync is not connected, and the start is not taken in 30 seconds
- **THEN** the apply is unreadable with the sync's words, exits 3, and the fake target records no call

#### Scenario: The cloud's own start came first

- **WHEN** the cloud's start of the same version stands before the host's in the store's order
- **THEN** the host's start does not count, and the apply says that the cloud's start is out, exits 0 and writes no begin

#### Scenario: A drive with no cloud

- **WHEN** the store has no backend
- **THEN** the start and the begin count at once, and the apply goes on

### Requirement: An event that this timber does not know stops the apply

Where the events of the installation hold one whose name this timber doesn't know,
`timber apply` SHALL be unreadable just before it, naming the event and that a
later timber than its own version knows it, and SHALL write no start, no begin and
no lapse. One whose schema lets a reader pass over it SHALL be left out with one
warning.

#### Scenario: A later timber's event

- **WHEN** the store holds an event of `live` whose name this timber doesn't know
- **THEN** `timber apply live` exits 3 naming the event and this timber's version, and the store holds no new event

#### Scenario: One that may be passed over

- **WHEN** that event's schema marks it as one that a reader may pass over
- **THEN** the apply goes on without it, with one warning that names it

### Requirement: A job writes no start

In a CI job `timber apply` SHALL write no start. With none given it SHALL apply
nothing, say that the cloud starts each apply of a job, and exit 0.

#### Scenario: A job with no start

- **WHEN** `timber apply live` runs in a CI job with no `--start`
- **THEN** it says that the cloud starts each apply, exits 0, and the store holds no new event

### Requirement: A run records its begin before anything is changed

A run SHALL make its id, a UUID version 7, and record its begin under its start
before it reads a key, tells a tool or hands the target anything. It SHALL go on
only where its own begin counts (`one-apply-of-an-installation-runs-at-a-time`).
Where the begin can't be recorded or does not count, it SHALL change nothing and
write no end.

#### Scenario: Two runs under one start

- **WHEN** two runs record a begin under one start
- **THEN** the first in the store's order applies, and the other says which run holds the start, touches no target and writes no end

#### Scenario: A begin that the store does not take

- **WHEN** the drive store answers the begin unreadable with `disk full`
- **THEN** the apply is unreadable with `disk full`, and the fake target records no call

### Requirement: A run puts live the head as it checks it

A run whose begin counts SHALL read its channel's chain after the begin and judge
and apply its head, as each apply does. Its end SHALL name the index that it put
live, also where the channel moved after the start was made.

#### Scenario: A move while the run begins

- **WHEN** a start names `0.4.0`, the run's begin counts, and the channel moves to `0.5.0` before the run reads the chain
- **THEN** the run applies `0.5.0`, its end is `converged` with the index of `0.5.0`, and it names the start of `0.4.0`

### Requirement: A start names a channel that its installation follows

A run whose start names a channel that its installation doesn't follow by the
landed policy SHALL change nothing, and its end SHALL be `absent`, naming the
channel.

#### Scenario: A channel that the policy left

- **WHEN** a start of `live` names `beta`, and the landed policy binds `live` to `stable` once the run began
- **THEN** no key is read, the fake target records no call, and the run's end is `absent` naming `beta`

### Requirement: A run records one end on each way out

A run whose begin counts SHALL record one end: `converged` with the index, or
`refused`, `unreadable` or `absent` with the source and its words, verbatim
(`absent-refused-and-unreadable-are-three-answers`). An error of a check, a key,
the target or the report SHALL each be such an end.

#### Scenario: A key that cannot be read

- **WHEN** the store of the installation's keys can't be read
- **THEN** the store holds the begin and an end `unreadable` with those words under the start, and no report

#### Scenario: A version that converged

- **WHEN** the target reports the index applied
- **THEN** the store holds the report and then an end `converged` naming that index, both of one commit

#### Scenario: A move that its policy refuses

- **WHEN** the head lacks a claim that its channel requires
- **THEN** the store holds the refusal and an end `refused` with the same source and words, both of one commit

#### Scenario: A report that the registry does not take

- **WHEN** the target converged, the report is recorded, and the registry refuses to hold it beside the index
- **THEN** the end is `converged`, and the answer gives the registry's words for the report

### Requirement: An end holds no key

The end SHALL hold no key's value. Once the target is handed a key, an answer of
the target SHALL be recorded with how its program ended and none of the program's
words, which stay in the run's output
(`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A target's program that repeats its key

- **WHEN** the program of `live`'s target is handed a key, writes it to its output and exits 3
- **THEN** the store's end `unreadable` holds no key and names exit code 3, and the run's own answer gives the program's words

### Requirement: An apply that never had a start records no run

An apply that ends before it has a start, since the policy or the store can't be
read or the policy declares no such installation, SHALL give that answer with its
own exit code and record no begin and no end.

#### Scenario: An installation that the policy lacks

- **WHEN** `timber apply prod` runs on a host, and the landed policy declares no `prod`
- **THEN** it is absent, exits 4, and the store holds no start and no run

### Requirement: The question of an apply comes before its start

At a terminal, `timber apply` SHALL make its checks and ask its question before it
writes the start, so no start is out while a person thinks. The question SHALL
read no key and ask no target: it SHALL take what runs from the newest report that
the store holds. After a yes it SHALL
ask the rule again. A no SHALL write no event. A check that fails there SHALL ask
nothing, and the run SHALL meet it again and record it as its end.

#### Scenario: A person who says no

- **WHEN** a person answers no
- **THEN** the store holds no start, no begin and no end

#### Scenario: A refusal at a terminal

- **WHEN** the head lacks a claim that its channel requires, and `timber apply live` runs at a terminal
- **THEN** no question is asked, and the store holds a start, a begin and an end `refused`

#### Scenario: A move after the yes

- **WHEN** the channel moves to `0.5.0` after a yes to `0.4.0` and before the target is handed a version
- **THEN** `0.4.0` is not applied, and the person is asked about `0.5.0`

### Requirement: The question under a given start comes before the begin

At a terminal, an apply under a start that it was given SHALL ask the same
question before it records its begin, so no run holds the start while a person
thinks. A no SHALL write no event and leave the start as it is.

#### Scenario: A person who says no to a given start

- **WHEN** `timber apply live --start <id>` runs at a terminal, and a person answers no
- **THEN** no key is read, the store holds no begin and no end, and the start still waits for its run

### Requirement: An installation that runs its version is only kept up to date

Where the rule makes no start since the installation runs its channel's version,
`timber apply` SHALL still attach a report that the registry lacks and bring up to
date a target that keeps the version's moves, with no start and no run. Where the
target says that it runs another version, the command SHALL apply nothing and say
so.

#### Scenario: A report that was not attached

- **WHEN** `live`'s newest report names the head, and the registry lacks it beside the index
- **THEN** `timber apply live` attaches it byte for byte, and the store holds no new event

#### Scenario: A target changed by hand

- **WHEN** the store's newest report names `0.4.0`, the channel's version, and the target answers `0.3.0`
- **THEN** the apply names both versions, exits 0, and hands the target nothing

### Requirement: An end that cannot be recorded undoes nothing

Where the store does not take a run's end, the apply SHALL keep what the target
did, give its own answer and say that the end is not recorded, with the store's
words (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated`). The next
run SHALL ask the target what runs before it hands it a version.

#### Scenario: The store is away at the end

- **WHEN** the target converged and the store answers the end unreadable
- **THEN** the answer names the version that runs, and says that its end is not recorded and why

### Requirement: A host's run ends itself one hour after its begin

On a host, a run SHALL end its adapter's program, and each program that it
started, one hour after the begin, by a clock that counts the time a computer
sleeps (`one-apply-of-an-installation-runs-at-a-time`). It SHALL then sign no
report and record an end `unreadable` that names the hour.

#### Scenario: A target that never answers

- **WHEN** the target's program still runs one hour after the begin
- **THEN** the program and what it started are ended, the apply exits 3 naming the hour, and the store holds no report

#### Scenario: A program that reads what runs

- **WHEN** the target took the version, and the hour ends the program that reads what it runs then
- **THEN** the apply signs no report, and its end is `unreadable` and names the hour

#### Scenario: A computer that slept

- **WHEN** the computer sleeps for 50 minutes of a run, and the program works for 10 more
- **THEN** the run is ended one hour after its begin

### Requirement: A computer with no cloud writes the lapse

On a drive with no cloud, `timber apply` SHALL write the lapse of the
installation's start that is past its wait with no begin, or one hour past its
begin with no end, before it asks the rule for a start. On a drive with the cloud
no command SHALL write a lapse.

#### Scenario: A run whose computer went away

- **WHEN** a begin of a store with no backend is two hours old with no end, and `timber apply live` runs
- **THEN** the store holds a lapse that names the start and the run, then a start at try 2

#### Scenario: The same on a drive with the cloud

- **WHEN** the same begin is of a store with the cloud, which holds no lapse of it
- **THEN** the command writes no lapse and no start, and says that a run goes on
