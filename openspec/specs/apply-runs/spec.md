# apply-runs Specification

## Purpose
The runs of `timber apply`: under which start each one works, what it records of
its begin and its end in timber's store, and when it ends itself, so everyone on
the drive can read how a deploy went.

## Requirements

### Requirement: An apply runs only under a start that counts

`timber apply` SHALL hand the target a version only under a start that counts by
the crate `timber-starts`, and SHALL hold no rule of its own
(`a-start-counts-only-where-timbers-rule-makes-it`,
`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run`).
Under any other start it SHALL read no key, change nothing and say why.

#### Scenario: A start that a move replaced

- **WHEN** `timber apply live --start <id>` names a start that a later start replaced before a run began
- **THEN** the apply says which start replaced it, exits 0, and the fake target records no call

#### Scenario: A start of another installation

- **WHEN** the start named is of `live` of `web`, and the apply is of `live` of `site`
- **THEN** the apply is refused naming both, exits 1, and records no begin

#### Scenario: A start that the store does not hold

- **WHEN** no event of the store has the start's id
- **THEN** the apply is absent naming the id, exits 4, and records no begin

### Requirement: A given start that is refused before its run ends with the refusal

Where an apply is refused or absent under a start that it was given, before a run
began, it SHALL record a begin and at once an end with that answer and its words
(`a-refused-apply-starts-again-only-on-a-new-fact`). It SHALL record neither for a
start of another installation, or for one that has a run, is over or was replaced.

#### Scenario: A policy that places the installation elsewhere

- **WHEN** the start of `live` is given to an apply by a branch whose policy may not reach `live`
- **THEN** the store holds a begin, the refusal and an end `refused` with its words, and the rule makes no other start until a new fact

#### Scenario: A start that counts for the cloud alone

- **WHEN** the policy that this apply goes by declares no `live`, and the start that the cloud made of it is given
- **THEN** the store holds a begin and an end `absent` under that start, and the fake target records no call

#### Scenario: A build in AWS that applies the installation

- **WHEN** the policy names `codebuild` for `live`, and `timber apply live --start <id>` runs on a host
- **THEN** it exits 1, and the start's end is `refused` with the same words

### Requirement: A job leaves a start to the computer that the policy names

In a CI job, an apply under a start that waits for its run SHALL change nothing where
the newest policy gives its installation's `runs` a kind, a schedule or a preview,
since a person can start the workflow by hand with any start
(`an-apply-runs-wherever-the-operator-binds-it`). It SHALL write no event, so the
start still waits for its computer
(`a-refused-apply-starts-again-only-on-a-new-fact`). It SHALL say what deploys the
installation and the command that runs the start there, and exit 0.

#### Scenario: A kind's start, given to a job by hand

- **WHEN** the policy names `runs = { kind = "timber/apply" }` for `live`, and a job runs `timber apply live --start <id>` with a start that waits
- **THEN** it prints `nothing:` with `timber/apply` and that command, exits 0, reads no key and writes no event, and the computer that takes the start runs it

#### Scenario: An installation that GitHub deploys

- **WHEN** the policy names `runs = { ci = "github-actions" }` for `live`, or no `runs`
- **THEN** the job runs the start as any other

### Requirement: An apply that a waiting start turns away names the way out

Where a start of the installation waits for its run, `timber apply <installation>`
and the same with `--again` SHALL name that start, until when it waits, and
`timber apply <installation> --start <id>`, which runs it now.

#### Scenario: A start that no computer took

- **WHEN** the cloud's start of `live` waits until 14:15, and a person runs `timber apply live` at 14:05
- **THEN** the answer names 14:15 and `timber apply live --start` with the start's id, and the store holds no new event

### Requirement: A host's apply writes its own start

On a host with no start given, `timber apply` SHALL ask the rule at the present
time, whatever the installation's binding, and SHALL write the start that the rule
makes, `by` the command line. Where the rule makes none, it SHALL write none and
say why.

#### Scenario: A version to put live

- **WHEN** `live` runs `0.3.0`, its channel names `0.4.0`, and `timber apply live` runs on a host
- **THEN** the store holds a start of `0.4.0` at try 1 `by` `command-line`, then its begin

#### Scenario: A run that goes on elsewhere

- **WHEN** another computer's run holds a start of `live`
- **THEN** `timber apply live` says so with that start and when it lapses, exits 0, and writes no event

#### Scenario: A deploy that was refused

- **WHEN** the newest start of `live` ended `refused`, and nothing changed since
- **THEN** `timber apply live` gives the refusal's words, names `--again`, exits 1, and writes no event

### Requirement: The exit of an apply that applies nothing says whether the version is there

An apply that applies nothing, but for an ask with no start held, SHALL exit 0
where the installation runs its channel's version, another run or start is at work
on it, or the channel names no version or is closed. Otherwise it SHALL exit 1
where only an ask or a new fact starts the next deploy, 3 where a later start is
still to come or what runs can't be read, and 4 where the store's policy does not
declare the installation or has it follow another channel.

#### Scenario: A try that waits

- **WHEN** the newest start of `live` ended `unreadable`, and its wait ends at 14:15
- **THEN** `timber apply live` at 14:05 exits 3, names 14:15 and `--again`, and writes no event

#### Scenario: A policy of the store without the installation

- **WHEN** the policy that the store holds does not declare `live`
- **THEN** `timber apply live` exits 4 and says that the next publish records the policy

#### Scenario: A start that lapsed before the begin

- **WHEN** the cloud lapses the start between the apply's read of it and the run's begin
- **THEN** the apply hands the target nothing, exits 3 and says when the next try starts

### Requirement: One run of an installation goes on, whichever branch it runs by

An apply SHALL begin no run, write no start and hand the target nothing while a run
of the same component and installation goes on by the policy of any branch
(`one-apply-of-an-installation-runs-at-a-time`). Each channel of an installation
that follows a pattern SHALL be an installation of its own. A run by another
branch's policy SHALL count for one hour from its begin.

#### Scenario: A run by a bolt's policy

- **WHEN** a run of `live` by the policy of `bolt/x` goes on, and `timber apply live` runs for `main`
- **THEN** the apply names that run, exits 0, and the store holds no new start

#### Scenario: Two runs that begin at once

- **WHEN** a run by the policy of `bolt/x` begins after this apply wrote its start and before its own begin
- **THEN** the target is handed nothing, and this apply's run ends `unreadable` naming the other run

### Requirement: An apply reads a renamed repository's events under each of its names

An apply SHALL hand the drive store the names that the repository's own record
holds before it asks the rule, and the rule SHALL read an event under an earlier
name as the repository's own.

#### Scenario: A repository with a new name

- **WHEN** the policy and the channel's moves were recorded under `acme/old`, and the repository is `acme/app` now
- **THEN** `timber apply live` starts the deploy that is due

### Requirement: A host goes on only once the cloud took what it wrote

Where the store has the cloud, a host SHALL wait up to 30 seconds for the cloud to
take its start, and then its begin, before it reads whether each counts. Where the
cloud took it not, the apply SHALL be unreadable with the sync's words and change
nothing, and a begin SHALL get its end, `unreadable`. A store with no backend SHALL
be its own order.

#### Scenario: The cloud is away

- **WHEN** the store's sync is not connected, and the start is not taken in 30 seconds
- **THEN** the apply is unreadable with the sync's words, exits 3, and the fake target records no call

#### Scenario: A begin that the cloud takes late

- **WHEN** the cloud does not take the begin in 30 seconds, and takes what this computer wrote later
- **THEN** the run's end `unreadable` stands after its begin, no run holds the installation, and the next try waits as after any other

#### Scenario: The cloud's own start came first

- **WHEN** the cloud's start of the same version stands before the host's in the store's order
- **THEN** the host's start does not count, and the apply says that the cloud's start is out, exits 0 and writes no begin

#### Scenario: A launch that comes before its start

- **WHEN** a launch names a start that the computer's copy takes from the cloud within 30 seconds
- **THEN** the apply waits for it and runs under it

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
nothing, exit 4, and say that the cloud starts each apply of a job and that
timber's action and workflow are to be updated.

#### Scenario: A job with no start

- **WHEN** `timber apply live` runs in a CI job with no `--start`
- **THEN** it exits 4 naming `--start` and `timber init actions --force`, and the store holds no new event

### Requirement: A run records its begin before anything is changed

A run SHALL make its id, a UUID version 7, and record its begin under its start
before it reads a key, tells a tool or hands the target anything. It SHALL go on
only where its own begin counts (`one-apply-of-an-installation-runs-at-a-time`).
Where the begin can't be recorded or does not count, it SHALL change nothing and
write no end. Where the write of the begin fails, it SHALL first read whether the
store holds it.

#### Scenario: Two runs under one start

- **WHEN** two runs record a begin under one start
- **THEN** the first in the store's order applies, and the other says which run holds the start, touches no target and writes no end

#### Scenario: A begin whose write was not answered

- **WHEN** the store holds the begin, and the answer of its write is lost
- **THEN** the run goes on under that begin and records its end

#### Scenario: A begin that the store does not take

- **WHEN** the drive store answers the begin unreadable with `disk full`
- **THEN** the apply is unreadable with `disk full`, and the fake target records no call

### Requirement: A version's folder is made after the begin

An apply that makes a folder for its version SHALL make it only once its run's
begin counts and the version is judged, and before a program of the target starts.
Where it can't be made, the target SHALL be handed nothing, and the run's end SHALL
say why. An installation that is only kept up to date begins no run, so its folder
SHALL be made with none.

#### Scenario: A commit that the repository lacks

- **WHEN** the run of `live` began, and the repository does not hold the commit of its version
- **THEN** no program of the target runs, and the run's end is `unreadable` naming the commit and how to get it

#### Scenario: A version that holds a submodule

- **WHEN** the commit of the version holds the submodule `libraries/shared`
- **THEN** the run's end is `refused` naming it, and no worktree is left

### Requirement: Each open branch's preview has a run of its own

Where the default branch applies an installation that follows a pattern, each
preview SHALL go out by its own branch, under a start, a begin and an end of its
own (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`). One
that waits or fails SHALL stop no other.

#### Scenario: Two bolts, one of which fails

- **WHEN** `bolt/x` and `bolt/y` each have a version, the deploy of `bolt/x` fails, and `timber apply preview` runs on a host
- **THEN** the store holds a start and a begin for each of `alpha/x` and `alpha/y`, the end of the one is `unreadable`, and that of the other `converged`

### Requirement: A start of one preview puts out that one

Where the default branch applies an installation that follows a pattern, under a
start whose channel the pattern makes, the apply SHALL be of that channel's preview
alone, by its own branch and from its version's revision, as with `--branch`. What
hands a start on, such as a kind's launch, names no branch.

#### Scenario: A kind's launch for a bolt

- **WHEN** the file of `--params` names `preview` and a start of `alpha/x`, and `bolt/y` has a version too
- **THEN** `alpha/x` goes out under that start, and `alpha/y` is not applied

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

The end SHALL hold no key's value. Once a program of the target can run, with a key
that it was handed or a sign-in of its surroundings, an answer of the target SHALL
be recorded with how its program ended and none of the program's words, which stay
in the run's output
(`no-tool-repeats-a-secret-or-a-private-name`). What git prints as it makes the
version's folder SHALL be left out too. Where a program never started, the end SHALL
give the system's words.

#### Scenario: A target's program that is missing

- **WHEN** the program of `live`'s target is on no `PATH`
- **THEN** the store's end `unreadable` names the program and holds the system's words, since no program said them

#### Scenario: A filter that fails as a folder is made

- **WHEN** git runs a filter of the person's as it makes the version's folder, and the filter fails with words
- **THEN** the store's end names git's exit code and holds none of those words

#### Scenario: A target with no key of its own

- **WHEN** `live` names no key, and its target's program fails with words
- **THEN** the store's end names how the program ended and holds none of its words

#### Scenario: A target's program that repeats its key

- **WHEN** the program of `live`'s target is handed a key, writes it to its output and exits 3
- **THEN** the store's end `unreadable` holds no key and names exit code 3, and the run's own answer gives the program's words with `<secret>` in the place of the key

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
date a target that keeps the version's moves, with no start and no run, and only
while no run of the installation goes on. Where the target says that it runs
another version, the command SHALL apply nothing, exit 1 and name
`timber apply <installation> --again`, or, with no start held, what that command
would say.

#### Scenario: A report that was not attached

- **WHEN** `live`'s newest report names the head, and the registry lacks it beside the index
- **THEN** `timber apply live` attaches it byte for byte, and the store holds no new event

#### Scenario: A target changed by hand

- **WHEN** `live`'s newest start converged on `0.4.0`, the channel's version, and the target answers `0.3.0`
- **THEN** the apply names both versions and `timber apply live --again`, exits 1, and hands the target nothing

#### Scenario: A target changed by hand, with no start held

- **WHEN** the store's newest report names the channel's version, no start of `live` is held, and the target answers `0.3.0`
- **THEN** the apply names both versions, says to move the channel or wait for the next version, names no `--again`, and exits 1

#### Scenario: A target that can't be read

- **WHEN** the store's newest report names the channel's version, and the target does not say what it runs
- **THEN** the apply exits 3 with the target's words

### Requirement: An end is written until it is recorded

Where the store can't take a run's end, the apply SHALL say why it waits and write
the end again until it is recorded or the run's hour is over
(`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated`). Before each
write it SHALL read whether the store holds an end of the run. At the first wait,
outside a CI job, it SHALL say which version is live, where the target reported it, and that Ctrl-C leaves
only the record open.

#### Scenario: A store that comes back

- **WHEN** the target converged, and the store takes the end at the second write
- **THEN** the store holds one end of the run, `converged`, and the apply exits 0

#### Scenario: A person who does not wait

- **WHEN** a person ends timber with Ctrl-C while it tries to write the end, and `timber apply live --again` runs next
- **THEN** it records no ask, and names the run and the time until which that run holds the installation

### Requirement: An end that cannot be recorded undoes nothing

Where the end is not recorded once the run's hour is over, or the store refused it,
the apply SHALL keep what the target did, give its own answer and say that the end
is not recorded, with the store's words. The next run SHALL ask the target what
runs before it hands it a version.

#### Scenario: The store is away until the hour is over

- **WHEN** the target converged and the store answers the end unreadable until the hour is over
- **THEN** the answer names the version that runs, and says that its end is not recorded and why

### Requirement: An end that waits for the cloud is said

Where the store holds a run's end and the cloud has not taken it, the apply SHALL
wait up to 30 seconds for the cloud, and then SHALL say in its text and its JSON
that the end waits on this computer, with the sync's words. A CI job, whose copy of
the store goes with it, SHALL wait on as the next requirement says. An end
SHALL be taken as recorded only where the store is read from its source.

#### Scenario: The cloud goes away during the run

- **WHEN** the target converged, and the sync is not connected 30 seconds after the end was written
- **THEN** the answer names the version that runs and says that the end waits for the cloud

#### Scenario: An end whose write was not answered

- **WHEN** a write of the end is taken, its answer is lost, and the next look finds the end while the cloud is away
- **THEN** the apply writes no second end, waits for the cloud, and says that the end waits

### Requirement: A job hands over its run's end until 50 minutes after its begin

In a CI job, where the cloud has not taken a run's end after those 30 seconds, the
apply SHALL look again until the cloud took it or 50 minutes passed since the begin,
before GitHub ends the job, with pauses that grow from one second to 32
(`a-ci-jobs-command-answers-after-its-writes-reach-the-cloud`). It SHALL do so as
the run's last act, once the report is beside the index. It SHALL say once a minute
on standard error what was deployed and what it waits for.

#### Scenario: Ten minutes with no net

- **WHEN** a job's target converged, and the cloud answers nothing for ten minutes and then takes the end
- **THEN** the job says each minute what it waits for, says nothing of an end that is not recorded, and exits 0

#### Scenario: A deploy of 55 minutes

- **WHEN** a job's deploy ends 55 minutes after its begin, and the cloud is away
- **THEN** the job still tries for 30 seconds, and exits 5 where the end is not recorded then

#### Scenario: An end taken at the third try

- **WHEN** the store of a job can't take the end twice, and takes it at the third try
- **THEN** the store holds one end of the run, and the job exits 0

#### Scenario: A computer that keeps its copy

- **WHEN** the same cloud is away at the end of a run that is in no job
- **THEN** the apply waits no longer than 30 seconds, and says that the end waits on this computer

### Requirement: A job whose store can't take the end stops as early

In a CI job, the apply SHALL write again an end that the store can't take until 50
minutes after the run's begin, and for 30 seconds where the deploy ended later. It
SHALL say once a minute the same as while it waits for the cloud.

#### Scenario: A full disk after 55 minutes

- **WHEN** a job's deploy ends 55 minutes after its begin, and its store can't take the end
- **THEN** the job tries for 30 seconds and exits 5 with the store's words

### Requirement: A job stops waiting once its token is refused

Where the cloud refused the token of a job's sync, the apply SHALL wait for the
cloud no longer, since the sync then asks for no token for an hour
(`a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour`).

#### Scenario: A lapsed token that is refused

- **WHEN** the token of a job's sync lapses while the job hands over the end, and the cloud refuses the next one
- **THEN** the job exits 5 at its next look, with the cloud's words

### Requirement: A job stops waiting once its push is refused

Where the cloud refused a push of a job's store, the apply SHALL wait for the cloud
no longer, since another try of the same event brings nothing
(`a-refused-push-waits-on-its-copy-and-is-shown`). It SHALL name the event and the
cloud's reason.

#### Scenario: An event that the cloud refuses

- **WHEN** the cloud takes the token of a job's sync and refuses the push while the job hands over the end
- **THEN** the job exits 5 at its next look, with the event and the cloud's reason

### Requirement: A job whose run has no recorded end fails

Where a CI job's run ends and its end is not recorded, `timber apply` SHALL exit 5,
whatever its answer is. It SHALL say what was deployed; that timber's page does not
know how the deploy ended; how long timber tried; and why, in the sync's or the
store's words. The answer's form SHALL stay as it is.

#### Scenario: No net for the whole hour

- **WHEN** a job's target converged, and the cloud answers nothing for the whole hour
- **THEN** the job ends 50 minutes after the begin, names the version, the 50 minutes, the sync's words and `timber apply live --again`, and exits 5, and the version and its report stay where they are

### Requirement: A job that lost its run's end says last what to do next

What a job says of an end that is not recorded SHALL be one line, the last on
standard error, with `--json` and without, since timber's action shows that line as
why the job failed. It SHALL end with what to do next: look at what the installation
shows, and, once the run's hour is over, run the named command with `--again` at a
computer, which asks for the deploy once more.

#### Scenario: A signed record that could not be read

- **WHEN** a job's run has no recorded end, and its landing holds a signed record that can't be read
- **THEN** the line that names the record stands before the one that says what was deployed, which is the last and names `timber apply live --again`

### Requirement: A job says of its deploy what its target answered

Where a job says what was deployed, it SHALL say that the version was deployed where
the target took it or reports that it runs it, and that timber could not confirm how
the deploy ended where the target answered neither. It SHALL say that the
installation may show the version already, or, where the target was handed none, that
nothing was deployed.

#### Scenario: A report that can't be signed

- **WHEN** a job's target took the version and reports that it runs it, the report can't be signed, and the end is not recorded
- **THEN** the job says that the version was deployed, and not that the deploy did not converge

#### Scenario: A target that can't be asked what runs

- **WHEN** a job's target took the version, timber can't read what it runs, and the end is not recorded
- **THEN** the job says that the version was deployed, and that timber could not confirm that the installation runs it

### Requirement: A host's run ends itself one hour after its begin

On a host, a run SHALL end its adapter's program, and each program that it
started, one hour after the begin, by a clock that counts the time a computer
sleeps (`one-apply-of-an-installation-runs-at-a-time`). It SHALL then sign no
report and record an end `unreadable` that names the hour. What stopped the run
after its hour SHALL stand beside the hour in its own words, by the rules of
"An end holds no key".

#### Scenario: A target that never answers

- **WHEN** the target's program still runs one hour after the begin
- **THEN** the program and what it started are ended, the apply exits 3 naming the hour, and the store holds no report

#### Scenario: A program that reads what runs

- **WHEN** the target took the version, and the hour ends the program that reads what it runs then
- **THEN** the apply signs no report, and its end is `unreadable` and names the hour

#### Scenario: A remote that never answers

- **WHEN** the run asks the repository's remote for its roots after the begin, and the remote does not answer until the hour is over
- **THEN** that git and what it started are ended, the target is handed nothing, and the run's end is `unreadable` and names the hour

#### Scenario: Another cause after the hour

- **WHEN** the hour of a run is over, and a read of the run fails with `disk full`
- **THEN** the answer and the end name the hour and give `disk full` beside it

#### Scenario: A computer that slept

- **WHEN** the computer sleeps for 50 minutes of a run, and the program works for 10 more
- **THEN** the run is ended one hour after its begin

### Requirement: No program of a run outlives timber

On a host, the programs of a run SHALL end when timber ends, however timber ended,
so none works beside a later run.

#### Scenario: timber is killed

- **WHEN** timber is killed while the target's program runs
- **THEN** the program and what it started are ended

#### Scenario: timber is killed while a program with a limit runs

- **WHEN** timber is killed while a program that tells a tool of the deploy, or the registry's credential helper, runs
- **THEN** the program and what it started are ended

#### Scenario: timber is killed while its git asks a remote

- **WHEN** timber is killed while the git that asks the repository's remote for its roots runs
- **THEN** that git and what it started are ended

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
