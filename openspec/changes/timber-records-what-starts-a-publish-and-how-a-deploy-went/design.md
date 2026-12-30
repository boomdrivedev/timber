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
     rule -->|nothing| why["say why, exit 0"]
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
3. **"Nothing to start" is an answer and not an error**, exit 0: a scheduler that
   runs `timber apply` each hour finds nothing most of the time, and a job whose
   start was replaced did right. A start of another installation is a wrong
   argument, so it is refused.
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
   report or its refusal, so the drive store commits both in one push. A commit that
   fails is not tried again: the answer says that the end isn't recorded, and the
   start lapses.
   - Not taken: five more cases of `Record`. That one answers nothing of the cloud's
     taking, which each of these must.
9. **The hour is kept by the command**, since the core reads no clock. The adapter's
   programs run in one process group, which the command ends. The clock is
   `CLOCK_BOOTTIME` on Linux and `CLOCK_MONOTONIC` on macOS, each of which counts
   sleep. At a terminal that group is the one in front, so the person's keys reach
   the program, and the terminal goes back to timber at its end.
10. **A wait of 30 seconds for the cloud.** The store's sync is a socket that is open
    already, so a healthy one answers in under a second. A start that the cloud
    takes later lapses at its wait's end, and nobody acts on it. The host waits as
    long for the first read of the events, so it never asks the rule over an old
    copy.
11. **The question reads no key and asks no target.** It takes what runs from the
    store's newest report, and says that the version is the first where there is
    none. A move that the run itself meets asks once more, and a no there ends the
    run `refused`, since the run has begun.
12. **An ask is judged before it is written.** `--again` hands the rule the ask in
    memory and records it only where a start follows, after the person's yes. So an
    ask that starts nothing leaves no event.
13. **A given start can name the component.** Where the command names none, `--start`
    takes it from the start. A start of another installation is refused with no
    begin. An error of the policy that the run meets after its begin is its end.
14. **A channel of a pattern is the cloud's to start.** Its installations are made
    for each branch, and a host's policy names none of them, so `timber apply` on a
    host says so and starts nothing.
15. **An installation that runs its version signs nothing.** The apply attaches the
    report that the store holds and tells a target that keeps the version's moves.
    A target that can't be read is the answer, and it is no run.
16. **An end holds no word of a program that was handed a key.** The store and the
    status show an end, and a program can write its key to its output in any form,
    so the end names how the program ended. Its words stay in the run's output.
    - Not taken: the key's value cut out of the words, which misses each other form
      of it, such as its base64.

## Risks / Trade-offs

- [A target changed by hand runs another version than its newest report says] → The
  rule reads events and makes no start, so `timber apply` names both versions and
  changes nothing. Today it would put the channel's version back. A move of the
  channel starts an apply.
- [The action hands no start] → A job without one applies nothing and says why, so
  the action's release comes before timber's.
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

timber is released with this change once the cloud writes starts and takes the four
events, and once the action hands on the dispatch's `start`. Going back is the
version before: it passes over the events, which stay in the store.
