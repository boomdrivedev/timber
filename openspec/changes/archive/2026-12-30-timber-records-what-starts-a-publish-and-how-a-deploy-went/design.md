# Design

## Context

See `proposal.md` for why, and for the two things that this change comes after.
Today `timber-core`'s `apply` checks the head, asks the target, applies, signs a
report and answers. It records a report or a refusal, and nothing for an answer of
unreadable or absent. The drive store's tables pass over `ApplyStarted`, and
nothing keeps two computers apart. The accepted narrative
`how-timbers-command-line-starts-and-runs-an-apply@0ea7206b1e32` draws the command
as it is to be.

The rules that bind the design:

| Rule | What it asks here |
|---|---|
| `each-run-of-an-apply-records-its-begin-and-its-end-under-its-start@8ac53c13a155` | a begin before a change, one end on each way out |
| `a-start-counts-only-where-timbers-rule-makes-it@141254fac35e` | a host waits until the cloud took its start |
| `one-apply-of-an-installation-runs-at-a-time@568aefc2686b` | the first begin counts; one hour; whose clock decides a lapse |
| `a-refused-apply-starts-again-only-on-a-new-fact@0cece64880aa` | an ask names the ended start |
| `timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run@b630e1926f0a` | no case of the rule is written here |
| `timber-records-a-report-before-it-attaches-it@138b591e69d1` | the end stands with the report, before the attach |
| `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc` | the target is asked what runs first |
| `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person` | no start is out while a person is asked |

## Goals / Non-Goals

**Goals:**

- One place in the code records a run's end, so no way out can miss it.
- An apply on a drive with no cloud works alone, by the same steps.

**Non-Goals:**

- Any case of the rule. One that is wrong is mended in `timber-starts`.
- A start of an installation other than the one that the command names.

## Decisions

1. **One function holds the run.** `timber-core` gets the module `runs`. It takes
   the start, records the begin, calls the apply as it is and turns its answer into
   one end. The apply's own steps gain no write but the report's, which carries the
   end.
   - Not taken: a write at each `return` of the apply. A new way out would miss its
     end, and no test would see it.
2. **The order on a host.**

   ```mermaid
   flowchart TB
     lapse["with no cloud: write a lapse that is due"] --> rule["ask the rule"]
     rule -->|nothing| why["say why: exit 0, 1, 3 or 4"]
     rule -->|start| person{"at a terminal?"}
     person -->|yes| question["checks and question"]
     question -->|no| declined["nothing written"]
     question -->|yes| again["ask the rule again"]
     person -->|no| write["write the start"]
     again --> write
     write -->|"does not count"| why
     write -->|counts| begin["write the begin"]
     begin -->|"does not count"| why
     begin -->|counts| apply["check, read keys, apply, report"]
     apply --> finish["the end"]
   ```

   A job and a launch enter at the begin, with the start that they were given. At
   a terminal a given start is asked about first too, and a no leaves it out for the
   next run of it.
   - Not taken: the question under the start. A person who goes to lunch would hold
     the installation until the wait ends, and a no would need an end.
3. **The exit of an apply that applies nothing says whether the version is live.** A
   scheduler that runs `timber apply` each hour shows red for as long as it is not.

   | Exit | Where |
   |---|---|
   | 0 | the version is there, another run or start is at work on it, or the channel names none |
   | 1 | the last run ended refused, or the target answers with something else: only a person's ask or a new fact starts it |
   | 3 | a later start is still to come, or the target can't be read |
   | 4 | the store's policy does not declare the installation or has it follow another channel, or a job has no start |

   A start of another installation is a wrong argument, so it is refused.
4. **The run applies the head as it reads it after its begin**, not the index of its
   start. The checks of a move judge the chain's head alone, and an older version
   put live on purpose would need a second path through them. `ApplyFinished` names
   the index that the run put there, so the rule reads the right version.
5. **The core hands the rule each event as the store holds it.** The seam's answer
   holds an event's name, its fields as JSON and whether a reader may pass over it,
   and `timber-starts` reads them by `Event::read`. The core names the branch. No
   seam holds a generated type, so a new pin of the published set changes neither
   the seams nor the core. An event that the crate doesn't know stops the apply just
   before it, and one that may be passed over is one warning
   (`each-event-is-critical-unless-its-schema-marks-it-skippable`).
6. **The time at which a begin was taken** is no field of an event. On a drive with
   no cloud the host gives the rule the begin's `at`, since it is the store's one
   writer. On a drive with the cloud it gives none, and a lapse is only what the
   cloud wrote. Which starts and begins count never depends on it.
7. **The table `starts` holds the five events as rows.** Which start is the newest
   that counts depends on policies and moves too, which a materializer doesn't see,
   so `timber status` asks the rule.
8. **A run's end carries what ends with it.** The seam has two methods of its own:
   one records any of the five events and answers whether the store holds it or it
   waits for the cloud, the other answers the events. An end's record carries its
   report or its refusal, so the drive store commits both in one push. A write that
   the store can't make is made again, after 1, 2, 4 and up to 30 seconds, until the
   run's hour is over, since no end counts then. Before each write the run reads
   whether the store holds its end, since a write can be taken and its answer lost.
   An end that waits for the cloud is waited for as a start is, and then said.
   A person can end timber then, since only the record is open: the first line says
   what is live and what Ctrl-C leaves. The run holds the installation until its
   lapse, and each later call names that time.
   - Not taken: five more cases of `Record`. That one answers nothing of the cloud's
     taking, which each of these must.
9. **The hour is kept by the command**, since the core reads no clock. The adapter's
   programs run in one process group, which the command ends. The clock is
   `CLOCK_BOOTTIME` on Linux and `CLOCK_MONOTONIC` on macOS, each of which counts
   sleep. At a terminal that group is the one in front, so the person's keys reach
   the program, and the terminal goes back to timber at its end. No signal to
   timber's own group reaches it, so a small program waits on a pipe that timber
   alone holds open, and ends the group where the pipe closes with no word that the
   group is over. The system closes it however timber ended. The core's own git,
   which asks the shared history, is started by the command in the same way: the
   binding hands the core how a git is run.
10. **A wait of 30 seconds for the cloud.** The store's sync is a socket that is open
    already, so a healthy one answers in under a second. A start that the cloud
    takes later lapses at its wait's end, and nobody acts on it. The host waits as
    long for the first read of the events, so it never asks the rule over an old
    copy, and for a given start that the copy lacks, since a launch can come first.
11. **The question reads no key and asks no target.** It takes what runs from the
    store's newest report, and says that the version is the first where there is
    none. A move that the run itself meets asks once more, and a no there ends the
    run `refused`, since the run has begun.
12. **An ask is judged before it is written.** `--again` hands the rule the ask in
    memory and records it only where a start follows, after the person's yes. So an
    ask that starts nothing leaves no event. An ask counts after a converged end too:
    it names the start that it follows, so a second ask of one start counts no more,
    and the channel's head is judged by the policy and the approvals of that moment.
    An installation whose deploys came before timber recorded starts has a report and
    no start, so there is none to ask for again. Where no start is due either, the
    ask is refused, writes nothing and says to move the channel or wait for the next
    version, and under a pattern to name the version by a move or start the preview
    from its bolt, since a start alone says which channel is meant.
    - Not taken: an ask that names its own id as its `start`. The field is the start
      to try again, so the id of none is a false word in a record that stays.
    - Not taken: a plain apply that starts such an installation by itself. Each
      installation would go out again with nobody asking, over what somebody changed
      on purpose.
13. **A given start can name the component.** Where the command names none, `--start`
    takes it from the start. A start of another installation is refused with no
    begin. An error of the policy that the run meets after its begin is its end.
14. **A channel of a pattern is the cloud's to start.** Its installations are made
    for each branch, and the default branch's policy names none of them, so `timber
    apply` by that branch on a host says so and starts nothing. By another branch it
    reaches that branch's own preview, on the branch's own channel.
15. **An installation that runs its version signs nothing.** The apply attaches the
    report that the store holds and tells a target that keeps the version's moves.
    A target that can't be read is the answer, and it is no run. The moves reach the
    target, so the apply reads just before that no run of the installation goes on.
16. **An end holds no word of the target's program.** The store and the status show
    an end, and a program can write its key to its output in any form, one of its
    surroundings that timber can't name too. So the end names how the program ended.
    Its words stay in the run's output.
    - Not taken: the key's value cut out of the words, which misses each other form
      of it, such as its base64.
17. **One run of an installation, asked over every branch.** The rule judges by one
    branch's policy, so a run by another's does not hold the start that this one
    makes. The core asks the rule once for each branch whose policy the store holds,
    before it writes a start, before a begin and before it keeps a target up to
    date. After its own begin it asks over the events before it: the earlier of two
    begins goes on, and the later ends `unreadable`, so its next try waits. No case
    of the rule changes. Another branch's run counts for one hour from its begin's
    own time, since the cloud lapses the starts of a channel's own branch.
18. **A renamed repository's events are its own.** The drive store answers the events
    under each name that the repository's own record holds, and the core gives the
    rule the present name in place of an earlier one, since the rule knows a
    repository by one name.

## Risks / Trade-offs

- [A target changed by hand runs another version than its newest report says] → The
  rule reads events and makes no start, so `timber apply` names both versions and
  the command `timber apply <installation> --again`, exits 1 and changes nothing.
  With no start held it names no such command, which would be refused, and says to
  move the channel or wait for the next version.
  timber never puts it back by itself.
- [Another computer's clock is wrong] → A run by another branch's policy holds the
  installation by its begin's own time. A clock that is ahead holds it longer. By
  one that is over an hour behind, the run counts as lapsed while it works, so a
  second run can begin beside it. A branch puts out its own preview alone
  (`the-policy-is-read-from-a-landed-revision`), so another branch's run of an
  installation such as `live` can hardly begin.
- [The action hands no start] → A job without one applies nothing, exits 4 and says
  what to update, so no job gets this timber before the action that hands one on.
- [A file of `--params` whose `start` is no UUID version 7 was given back as it
  stood] → It is unreadable, since no store holds such a start. The kind's launch
  gives the id that the cloud wrote.
- [A host that can't reach the cloud can't deploy] → It follows from the rule. The
  answer gives the sync's words, so the person sees what to mend.
- [An unknown event reaches timber as a bare name] → The cloud's list of a store's
  events, which gives each one's `x-skippable` and from which the least version that
  knows it is learned, is not carried by the weir that timber pins. So the answer
  names this timber's own version and says to update, not the least version. An
  unknown event stops the apply, whatever its schema says, as
  `each-event-is-critical-unless-its-schema-marks-it-skippable` asks where a flag
  can't be learned. The core already passes over one that the drive store marks,
  with its one warning.

## Migration Plan

This change does not reach main before production's cloud does all of these:

- it takes the four events `ApplyJobStarted`, `ApplyFinished`, `ApplyTimedOut` and
  `ApplyRetryRequested`;
- it writes the starts and the lapses, since on its drives no command writes a lapse;
- it reads a renamed repository's events under each name that it had.

Then these move, in this order:

1. timber's release, on the computer where the workflows are written. It alone
   writes the input `start`. The action still installs the release before it, so
   each job goes on as it did.
2. The thirteen workflows, each written again by that release with `timber init
   actions --force`, so each takes the input `start`. GitHub refuses a dispatch that
   names an input which the workflow lacks.
3. The action's release that hands on the dispatch's `start` and installs timber's
   release, both in one. An older timber refuses `--start` as an argument that it
   doesn't know.
4. The cloud's dispatches name the start, and so does each launch of a kind.

A job between the third step and the fourth is given no start and exits 4.

Each of these calls exits 0 in today's timber, and a script or a scheduler that
reads the exit meets another:

| Call | Exit |
|---|---|
| a CI job that is given no start | 4 |
| the target runs something else than the store's newest report says | 1 |
| the store's policy lacks the installation, or has it follow another channel, since no publish recorded the landed one yet | 4 |
| the last deploy ended unreadable, its cause was mended, and its wait goes on | 3 |
| the last deploy was refused, and its cause was mended with no new fact | 1 |

The last two deployed at the next call, and now `--again` does. Each answer says
what to do.

Going back is the version before: it passes over the events, which stay in the
store.
