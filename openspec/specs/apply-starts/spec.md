# apply-starts Specification

## Purpose
timber's rule of when an installation's apply starts: one crate,
`timber-starts`, that answers from the events of timber's store for one
installation on one channel and the time, alike in timber's binary, the
cloud and the page
(`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run`).
Each scenario is one test of the crate's table of cases,
`crates/timber-starts/tests/rule/cases.rs`, but for the build for the web, which
`starts:lint` holds, and what a caller does, which each caller's own tests hold.
Where a scenario names no installation and channel, they are staging and `beta`,
and A, B and C are versions.

## Requirements

### Requirement: The rule answers from the events and the time

`timber-starts` SHALL take one installation, one channel, the events of
timber's store in its order, and the time. It SHALL answer a start, with its
version, its try, its wait's end, the start it replaces and the ask it
carries, or nothing, with why. It SHALL take from its caller the time at
which the store took each begin, never an event's `at`. It SHALL read no
file, network or clock and start no process, and SHALL build for
`wasm32-unknown-unknown`.

#### Scenario: Events that hold no fact of the rule (timber-records-each-apply-start-in-its-own-store)

- **WHEN** the events hold a policy that declares staging on `beta`, and `beta`'s move to A, and beside them a `Published`, `Refused`, `PolicySigned`, `PolicyLanded`, `SignedPolicyOffered` and `RunCarried`
- **THEN** the rule answers at 10:00 as it answers without them: a start of A at try 1 whose wait ends at 10:15

#### Scenario: An event that the rule cannot read

- **WHEN** an event has a name that the crate does not know, or lacks a field of its form that the rule reads
- **THEN** the event is refused by its name, and is not passed over

#### Scenario: What the caller does at an unknown event (each-event-is-critical-unless-its-schema-marks-it-skippable)

- **WHEN** the store holds an event that the crate does not know
- **THEN** the caller leaves it out before it asks, with one warning, where the event's schema says `x-skippable: true`. At any other it stops just before the event, writes no start, begin or lapse, and names the version of timber that knows it

#### Scenario: The build for the web (timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run)

- **WHEN** `starts:lint` runs
- **THEN** Clippy checks the crate for the machine and for `wasm32-unknown-unknown`

### Requirement: The newest policy of the governing branch declares the installation

The rule SHALL read the newest policy of the branch that its caller names,
the one whose policy governs the channel
(`the-policy-is-read-from-a-landed-revision`), and SHALL answer nothing where
that policy does not declare the installation on the channel. What else the
policy says of a gate, a wait, an address or agents' acts, and what runs the
apply, SHALL change no answer.

#### Scenario: A policy of another branch

- **WHEN** main's policy declares staging on `beta`, a newer policy of `bolt/a` declares production alone, and `beta` moves to A
- **THEN** for main the rule answers a start of A for staging, and nothing for production

#### Scenario: A newer policy stands in place of the older (timber-records-each-apply-start-in-its-own-store)

- **WHEN** an older policy declares staging on `beta` and production on `stable`, a newer one staging alone, and both channels move to A
- **THEN** the rule answers a start of A at try 1 for staging, and nothing for production, which the newest policy does not declare

#### Scenario: A policy with a gate, waits, addresses and rules for agents' acts (timber-records-each-apply-start-in-its-own-store)

- **WHEN** the policy holds a gate that requires a suite and a soak, a change of `stable`'s approvers that waits, staging's address and its rules for agents' acts, and `beta` moves to A
- **THEN** the rule answers as for a policy with none of them: a start of A at try 1

#### Scenario: Installations of each binding, and those that want none (timber-records-each-apply-start-in-its-own-store)

- **WHEN** an older policy alone declares retired on `beta`, the newest declares quiet on a channel that never moved, and kind, scheduled and unbound on `beta`, whose `runs` name a kind, a schedule and nothing, and `beta` moves to A
- **THEN** the rule answers nothing for quiet and for retired, and a start of A at try 1 for each of kind, scheduled and unbound

#### Scenario: An installation that left the policy (timber-records-each-apply-start-in-its-own-store)

- **WHEN** a start of B at try 1 from 10:00 is out for staging, and a newer policy declares production alone
- **THEN** the rule answers nothing for staging at 10:15

### Requirement: An installation wants a start of its channel's version

The rule SHALL answer a start where the channel's last promotion names a
version other than the one that the installation last ran, by its last report
or its last converged end, or where it ran none. It SHALL answer nothing where
the channel names no version or closed, and where the installation runs the
channel's version.

#### Scenario: A version that the installation does not run (timber-records-each-apply-start-in-its-own-store)

- **WHEN** production on `stable` never reported and `stable` moves to A, or staging reported A and `beta` moves to B, at 10:00
- **THEN** the rule answers a start of A for production, and one of B for staging, each at try 1 with its wait's end at 10:15

#### Scenario: An installation that runs its channel's version (timber-records-each-apply-start-in-its-own-store)

- **WHEN** staging reported A, and `beta` moves to A
- **THEN** the rule answers nothing: staging runs its channel's version

#### Scenario: A move back to an earlier version (timber-records-each-apply-start-in-its-own-store)

- **WHEN** `beta` moved to B and then to C, staging reported C, and at 10:00 `beta` moves back to B
- **THEN** the rule answers a start of B at try 1 whose wait ends at 10:15

#### Scenario: A promotion back names the channel's version (a-channels-head-is-read-from-its-chain)

- **WHEN** staging never reported, and `beta` moves to A, then to B, then back to A
- **THEN** the rule answers a start of A at try 1

#### Scenario: The last of two reports (timber-records-each-apply-start-in-its-own-store)

- **WHEN** staging reported A and then B, and `beta` names B
- **THEN** the rule answers nothing: staging runs its channel's version

#### Scenario: A report of the channel's version (timber-records-each-apply-start-in-its-own-store)

- **WHEN** staging reported A, a start of C is out for `beta`'s C, and staging reports C
- **THEN** the rule answers nothing: staging runs its channel's version

#### Scenario: A report that names another version (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start)

- **WHEN** staging reported A, a start of C is out for `beta`'s C with no begin, and a report names B
- **THEN** the report ends no start, C's start stays out, and the rule answers nothing: its run has not begun

#### Scenario: A channel that closed (each-bolt-moves-an-alpha-channel-of-its-own)

- **WHEN** a start is out for `alpha/a`, and `alpha/a` closes
- **THEN** the rule answers nothing: the channel closed. Once `alpha/a` moves again, to a version that staging reported before the close, it answers a start of that version at try 1

### Requirement: Each channel of a pattern has its own start

An installation that follows a pattern such as `alpha/*` SHALL have its own
starts, tries, runs and reports for each channel of it
(`each-bolt-moves-an-alpha-channel-of-its-own`). An installation that follows
one channel SHALL have one start at a time, whichever channel it followed when
the start was made. A start, its end and its refusal SHALL hold back only a
start for their own channel, but for a run that goes on.

#### Scenario: Two channels of a pattern (each-bolt-moves-an-alpha-channel-of-its-own)

- **WHEN** staging follows `alpha/*`, a start is out for each of `alpha/a` and `alpha/b`, and `alpha/b` moves to C
- **THEN** for `alpha/a` the rule answers nothing, its own start still out, and for `alpha/b` a start of C at try 1 that replaces `alpha/b`'s

#### Scenario: A run on the channel that the installation left (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** a run of staging's start on `beta` goes on, and a newer policy declares staging on `stable`
- **THEN** the rule answers nothing for `stable`, a run going on, and nothing for `beta`, which staging does not follow

#### Scenario: An end on the channel that the installation left (a-refused-apply-starts-again-only-on-a-new-fact)

- **WHEN** staging's start of B on `beta` is out, a newer policy declares staging on `stable`, which names B too, and then a run of that start begins and, by 10:10, ends refused, absent or unreadable, or lapses
- **THEN** the rule answers at 10:10 for `stable` a start of B at try 1 whose wait ends at 10:25 and that replaces none, and nothing more once a run of that start ends refused

### Requirement: One start is out at a time, and a move replaces one whose run has not begun

A start SHALL be out from when it is made until its run ends, it lapses, or
another start replaces it. While a start of the channel's version on that channel
is out, or an out start's run goes on, the rule SHALL answer nothing. A move of
the channel, or of the installation to another channel, SHALL replace an out
start whose run has not begun by a start of the channel's version at try 1, at
once, naming the start it replaces.

#### Scenario: A policy read while a start of the channel's version is out (timber-records-each-apply-start-in-its-own-store)

- **WHEN** staging reported A, a start of `beta`'s B is out, and a newer policy declares staging on `beta` again
- **THEN** the rule answers nothing, and makes no second start of B

#### Scenario: A move while a start is out (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** B's start at try 1 from 10:00 lapsed at 10:15 with no begin, B's start at try 2 from 10:15 waits until 10:45 with no begin, and at 10:20 `beta` moves to C
- **THEN** the rule answers at 10:20 a start of C at try 1 whose wait ends at 10:35, which replaces B's start at try 2

#### Scenario: A start on the channel that the installation left (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** staging's start of B on `beta` is out with no begin, a newer policy declares staging on `stable`, and `stable` names C, or names B too
- **THEN** the rule answers at once a start of `stable`'s version at try 1, which replaces the start on `beta`, and a begin of the replaced start does not count

#### Scenario: A move while a run goes on (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** a begin of B's start counts, no end names it, and `beta` moves to C
- **THEN** the rule answers nothing: one apply at a time, and B's start stays out

### Requirement: Which starts, begins and ends count

The rule SHALL say of each start, begin, end, lapse and ask whether it counts,
by the events before it alone. A start SHALL count only where the rule makes it
at the start's own `at`. A begin SHALL count only for a start that counts and
is out with no run, and an end only for the run that holds its start. An event
of another installation than its start's SHALL count for nothing.

#### Scenario: A host's start after the cloud's (a-start-counts-only-where-timbers-rule-makes-it)

- **WHEN** the cloud's start of B is out, and a host's start of B is taken after it
- **THEN** the host's start does not count, nor does a begin that names it, and the cloud's start stays out

#### Scenario: A start that the rule does not make (a-start-counts-only-where-timbers-rule-makes-it)

- **WHEN** a start names another version than the channel's, or a start at try 2 is made one minute before the wait of try 1 ends, or one at try 3 follows try 1
- **THEN** none of them counts

#### Scenario: A second begin of one start (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** a begin of B's start counts, and a second begin of it is taken after
- **THEN** the second begin does not count, and the start lapses one hour after the first was taken

#### Scenario: Two runs under one start (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start)

- **WHEN** two runs begin under one start, and the second ends refused
- **THEN** that end counts for nothing, and the first run goes on

#### Scenario: A begin of a start that a move replaced (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** a start of C replaced B's start, whose run had not begun, and a begin that names B's start is taken after
- **THEN** that begin does not count

#### Scenario: An event that names another installation than its start's (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start)

- **WHEN** a begin, a lapse and an end name staging's start and the installation production
- **THEN** none of them counts, and staging's start stays as it was

### Requirement: A start lapses at its wait's end, or one hour after its run's begin

Where a start is out, the rule SHALL say when it lapses: at its wait's end with
no run, and one hour after its run's begin was taken with one. It SHALL name no
time where its caller gives none for the begin. A lapse SHALL count only while
its start is out, and only where it names the run that holds the start, or none
where none does.

#### Scenario: A start that no run began (an-apply-that-could-not-read-is-tried-again-on-a-longer-wait)

- **WHEN** a start of B at try 1 from 10:00 has no begin
- **THEN** the rule answers at 10:10 nothing, the start lapsing at 10:15, and with its lapse, at 10:15, a start of B at try 2 whose wait ends at 10:45

#### Scenario: A run past one hour (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** the begin of B's start at try 1 from 10:00 has the `at` 10:01, its caller says that it was taken at 10:05, and no end names the start
- **THEN** the rule answers at 10:30 nothing, the start lapsing at 11:05, and with its lapse, at 11:05, a start of B at try 2 whose wait ends at 11:35

#### Scenario: An end after the lapse (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** a start of B lapsed, and its run then ends converged, with and without its report of B
- **THEN** the end counts for nothing. With the report the rule answers nothing, since staging runs B, and without it a start of B at try 2

#### Scenario: A lapse of a start that is over (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** a lapse names a start whose run ended refused, or one that lapsed already
- **THEN** that lapse counts for nothing

#### Scenario: A lapse that is wrong about the run (one-apply-of-an-installation-runs-at-a-time)

- **WHEN** a run holds a start, and a lapse of the start names no run
- **THEN** the lapse counts for nothing, and the run goes on

### Requirement: A refused or absent end starts again only on a new fact

A start whose run ended refused or absent SHALL end, and the rule SHALL answer
nothing until a new fact: a move of the channel, a change of the
installation's or its channel's entry in a newer policy, a signed move of one
of its credentials, or an ask. A fact that came after the run's begin SHALL be
new, since the run did not see it. On a new fact the rule SHALL answer a start
at try 1, at once, that replaces none.

#### Scenario: A start whose apply timber refused (a-refused-apply-starts-again-only-on-a-new-fact)

- **WHEN** B's start at try 1 from 10:00 has a begin that counts, and its run ends refused, or ends absent
- **THEN** the rule answers nothing at 10:15 and at 14:15

#### Scenario: A newer policy that changes no entry (a-refused-apply-starts-again-only-on-a-new-fact)

- **WHEN** B's run ended refused, and a newer policy declares staging and `beta` as before, with or without another installation
- **THEN** the rule answers nothing

#### Scenario: A newer policy that changes an entry (a-refused-apply-starts-again-only-on-a-new-fact)

- **WHEN** B's run ended refused, and at 10:10 a newer policy changes staging's `runs`, or `beta`'s gate
- **THEN** the rule answers at 10:10 a start of B at try 1 whose wait ends at 10:25

#### Scenario: A policy that changed beside the run

- **WHEN** a newer policy changes staging's `runs` after the begin of a run that then ends refused, or before that begin
- **THEN** in the first case the rule answers a start of B at try 1, and in the second nothing, since the run read that policy

#### Scenario: No ask and no new fact (a-refused-apply-starts-again-only-on-a-new-fact)

- **WHEN** B's run ended refused at 10:05, and nothing follows
- **THEN** the rule answers nothing at any time after

#### Scenario: A move after a refusal (a-refused-apply-starts-again-only-on-a-new-fact)

- **WHEN** B's run ended refused, and at 10:10 `beta` moves to C
- **THEN** the rule answers at 10:10 a start of C at try 1 whose wait ends at 10:25

#### Scenario: An ask after a refusal (a-refused-apply-starts-again-only-on-a-new-fact)

- **WHEN** B's run ended refused, and at 10:10 an ask names B's ended start
- **THEN** the rule answers at 10:10 a start of B at try 1 whose wait ends at 10:25, which carries the ask

### Requirement: An unreadable end or a lapse is tried again on a longer wait

A start whose run ended unreadable, or that lapsed, SHALL keep its wait, and
once the wait ends the rule SHALL answer the try after it, which names it as
the start it replaces. The wait of try n SHALL be 15 minutes times 2 to the
power of n − 1, and never more than 4 hours. A new fact SHALL start the
installation at once, at try 1.

#### Scenario: An unreadable end (an-apply-that-could-not-read-is-tried-again-on-a-longer-wait)

- **WHEN** B's start at try 1 from 10:00 has a begin that counts, and its run ends unreadable
- **THEN** the rule answers at 10:10 nothing, its wait ending at 10:15, and at 10:15 a start of B at try 2 whose wait ends at 10:45

#### Scenario: The longest wait (an-apply-that-could-not-read-is-tried-again-on-a-longer-wait)

- **WHEN** B's start at try 1 from 10:00 lapses at its wait's end, and so does each start after it, up to try 6
- **THEN** B's starts at tries 1 to 6 count, and wait 15, 30, 60, 120, 240 and 240 minutes

#### Scenario: An ask while it waits (an-apply-that-could-not-read-is-tried-again-on-a-longer-wait)

- **WHEN** B's run ended unreadable, and at 10:10 an ask names B's start
- **THEN** the rule answers at 10:10 a start of B at try 1 whose wait ends at 10:25

#### Scenario: A move while it waits (an-apply-that-could-not-read-is-tried-again-on-a-longer-wait)

- **WHEN** B's run ended unreadable, and at 10:10 `beta` moves to C
- **THEN** the rule answers at 10:10 a start of C at try 1 whose wait ends at 10:25

### Requirement: An ask counts for the newest start once it lapsed or ended

An ask SHALL count only where it names the installation's newest start that
counts, and that start lapsed or ended, whatever its answer, a converged one
too. The first ask for a start SHALL stand, and a second SHALL count for
nothing. An ask of a person at a computer, which names no member, SHALL count
as a member's does. After an ask, what the installation last ran SHALL hold no
start back until it reports or converges again.

#### Scenario: An ask for a start that is out

- **WHEN** a start of B is out, and an ask names it
- **THEN** the ask counts for nothing, and the rule answers nothing

#### Scenario: An ask for an older start

- **WHEN** B's start at try 1 and then its start at try 2 lapsed, and an ask names the first
- **THEN** the ask counts for nothing, and the rule waits for try 2's wait to end

#### Scenario: An ask after a converged end

- **WHEN** staging runs `beta`'s B by a converged end, and at 10:10 an ask names that start
- **THEN** the rule answers a start of B at try 1 that carries the ask. Where its run ends unreadable, a try 2 follows at the wait's end, and where it converges, nothing

#### Scenario: A second ask for one start

- **WHEN** two asks name one ended start, the second before or after the start that the first led to
- **THEN** the second counts for nothing, and the start carries the first

#### Scenario: An ask at a computer

- **WHEN** B's run ended refused, and an ask whose `member` is null names its start
- **THEN** the rule answers a start of B at try 1 that carries the ask

### Requirement: An ask names itself where no start is held

Where the store holds no start of the installation that counts, as where every
deploy of it came before timber recorded starts, an ask that names its own id as
its `start` SHALL count, the first of them alone. Under a pattern it SHALL count
for nothing, since a start alone says which channel is meant.

#### Scenario: An ask with no start held

- **WHEN** staging runs `beta`'s B by a report, no start of it is held, and at 10:10 an ask names its own id as its start
- **THEN** the rule answers a start of B at try 1 that carries the ask, a second such ask counts for nothing, and once the start's run converged the rule answers nothing

#### Scenario: An ask with no start held, under a pattern

- **WHEN** staging follows `alpha/*`, runs `alpha/a`'s B by a report with no start held, and an ask names its own id
- **THEN** the ask counts for nothing
