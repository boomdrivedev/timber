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

   A job and a launch enter at the begin, with the start that they were given.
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
5. **The core hands the rule the events as the pinned set gives them.** The seam's
   answer holds the generated types of `timber-verify`, which `timber-starts` takes
   too, so nothing is translated between them.
6. **The time at which a begin was taken** is no field of an event. On a drive with
   no cloud the host gives the rule the begin's `at`, since it is the store's one
   writer. On a drive with the cloud it gives none, and a lapse is only what the
   cloud wrote. Which starts and begins count never depends on it.
7. **The table `starts` holds the five events as rows.** Which start is the newest
   that counts depends on policies and moves too, which a materializer doesn't see,
   so `timber status` asks the rule.
8. **A converged run is one record.** `Record::Report` and `Record::Refusal` carry
   the end of their run, so the drive store commits both in one push.
9. **The hour is kept by the command**, since the core reads no clock. The adapter's
   programs run in one process group, which the command ends. The clock is
   `CLOCK_BOOTTIME` on Linux and `CLOCK_MONOTONIC` on macOS, each of which counts
   sleep.
10. **A wait of 30 seconds for the cloud.** The store's sync is a socket that is open
    already, so a healthy one answers in under a second. A start that the cloud
    takes later lapses at its wait's end, and nobody acts on it.

## Risks / Trade-offs

- [A target changed by hand runs another version than its newest report says] → The
  rule reads events and makes no start, so `timber apply` names both versions and
  changes nothing. Today it would put the channel's version back. A move of the
  channel starts an apply.
- [The action hands no start] → A job without one applies nothing and says why, so
  the action's release comes before timber's.
- [The change `timber-has-the-kinds-publish-and-apply` says that an apply with no
  file gives no `start`] → `start` is the same member with the same id in both.
  Task 1.2 changes that one sentence, once it stands in the specs.
- [A host that can't reach the cloud can't deploy] → It follows from the rule. The
  answer gives the sync's words, so the person sees what to mend.

## Migration Plan

timber is released with this change once the cloud writes starts and takes the four
events, and once the action hands on the dispatch's `start`. Going back is the
version before: it passes over the events, which stay in the store.
