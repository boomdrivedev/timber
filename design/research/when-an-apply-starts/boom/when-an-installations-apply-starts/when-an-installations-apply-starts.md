This narrative explains when an installation's apply starts, for any operator's repositories. One rule of timber's decides each start, on a host and in the cloud. Each start, each run's begin and end, each lapse and each ask to try again is an event of timber's store. The narrative `how-timber-applies-an-environment` explains what an apply does once it starts.

## What a member sees

Where an installation does not run its channel's version, Operation says why. A run that could not read something is tried again on a longer wait each time, and the page gives the next try. A refused run waits for a member, and the inbox asks them to try again or to leave it. A person who applies by hand while a CI run goes on is told so, and nothing applies. (`operation-says-why-an-installation-does-not-run-its-channels-version`)

![Operation, the inbox and a host's terminal: an installation that could not apply, one that was refused, and an apply that waits for another](what-a-member-sees.svg)

## The life of a deploy

A move of a channel makes each installation that follows it want the new version. A start begins a run, and the run ends in one of three ways. A run that converged is done. A run that could not read something waits, and then starts again. A run that was refused waits for something new: a move, a new fact or an ask. (`a-refused-apply-starts-again-only-on-a-new-fact`, `an-apply-that-could-not-read-is-tried-again-on-a-longer-wait`)

```mermaid
flowchart LR
  move["channel moves"] --> start["start"]
  start --> run["run"]
  run -->|converged| done["done"]
  run -->|"could not read"| wait["wait, longer each try"]
  wait --> start
  run -->|refused| hold["wait for a new fact or an ask"]
  hold --> start
```

Five things always hold:

1. A start counts only where timber's rule makes it. (`a-start-counts-only-where-timbers-rule-makes-it`)
2. One apply of an installation runs at a time. (`one-apply-of-an-installation-runs-at-a-time`)
3. Every run's end is recorded, and ends only the start that it names. (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`)
4. A refusal is never tried again by a timer. (`a-refused-apply-starts-again-only-on-a-new-fact`)
5. What could not be read is tried again, on a longer wait each time. (`an-apply-that-could-not-read-is-tried-again-on-a-longer-wait`)

## The rule

The rule takes one installation's events from timber's store, in the store's order, and the time. It answers nothing, with why, or a start, and it says which starts and begins count. Its facts are the installation's entry in the newest policy, the version that its channel names, what the installation last ran, and its starts with their runs, lapses and asks. The rule holds no clock and reads nothing else. (`timber-records-each-apply-start-in-its-own-store`)

```text
head   = the version its channel names
ran    = the version its last report, or its last converged end, names
start  = its newest start that counts, with its run

if head == ran:                          nothing: it runs its channel's version
if start is out:
   if its run's begin counts:            nothing: one apply at a time
   if start.version == head:             nothing: its run waits its turn
   otherwise:                            start head at try 1, in start's place
if start ended refused or absent,
   and no new fact came after it:        nothing: the inbox asks a member
if start ended unreadable or lapsed,
   and its wait has not ended:           nothing
otherwise:                               start head, at try 1 for a new version
                                         or a new fact, else at start.try + 1
```

A start is out from when it is made until its run ends, a lapse ends it, or a move replaces it. The wait of try n is 15 minutes × 2^(n−1), and never more than 4 hours. A new fact is a move of the channel, a change of the installation's or its channel's entry in the policy, a signed move of one of its credentials, or an ask. (`a-changed-credential-reaches-a-waiting-installation-by-a-signed-move`)

## The record

Five events of timber's store are the one record of when an apply starts. They join version 4 of timber's schema. Every runner and reader reads them in the store's order, and no other store keeps a start. A run's end gives converged or one of timber's three answers, with the source's own words. (`timber-records-each-apply-start-in-its-own-store`, `absent-refused-and-unreadable-are-three-answers`)

| Event | Written by | Says |
|---|---|---|
| `v4.ApplyStarted` | a host, or the cloud's object | the installation, the version, the try, when its wait ends, its id, the start that it replaces, who made it |
| `v4.ApplyBegan` | the run | the start that it runs |
| `v4.ApplyEnded` | the run | the start that it ran; converged, refused, unreadable or absent; the source's words |
| `v4.ApplyLapsed` | the cloud's object | a start that no run began by its wait's end, or whose run passed one hour |
| `v4.ApplyAsked` | a member | the ended start to try again |

```json
{ "installation": "production", "start": "019b2f1e-7c40-7a11-9e2d-3b5f6a7c8d90",
  "answer": "unreadable", "source": { "seam": "target", "profile": "alchemy" },
  "words": "cannot read cloudflare-sites from the installation's store" }
```

## A start's life

A start is made, its run begins, and the run ends. A move replaces a start whose run has not begun. A start lapses where no run begins by its wait's end, or where its run passes one hour. A run applies only once its begin counts. (`one-apply-of-an-installation-runs-at-a-time`)

```mermaid
stateDiagram-v2
  [*] --> made
  made --> begun: a begin that counts
  made --> replaced: a move, before begin
  made --> lapsed: the wait ends
  begun --> ended: the run's end
  begun --> lapsed: one hour
  ended --> [*]
  replaced --> [*]
  lapsed --> [*]
```

## The store's order decides

The store takes each start and each begin that its writer may write, and refuses none for the rule's sake. The rule, over the store's order, decides which ones count, so every reader agrees. A writer acts only on what counts. The cloud's object orders the store, so its own start counts at once or not at all. A host and a run wait until the cloud takes their event, and then read where it stands. On a drive with no cloud, the host's own store is the order. (`a-start-counts-only-where-timbers-rule-makes-it`, `a-refused-push-waits-on-its-copy-and-is-shown`)

```mermaid
sequenceDiagram
  participant R as runner of the rule
  participant S as timber's store
  participant A as run
  R->>S: start
  S-->>R: the order: it counts, or another start is out
  R->>A: begin, naming the start
  A->>S: run's begin
  S-->>A: the order: it counts, or another run holds a start
  A->>A: apply
  A->>S: report, then run's end, in one push
  S-->>R: the rule runs again
```

## Where it runs

The rule is one crate of timber's, `timber-starts`. timber's binary runs it natively before each apply on a host. The cloud runs it as WebAssembly in the drive's TimberStore object, the object that holds timber's store, and the page runs it to say why. The object writes the cloud's starts and each lapse, and starts each CI job with the start's id. For a kind, it asks the broker to offer the launch, naming the start. (`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run`, `an-apply-runs-wherever-the-operator-binds-it`)

```mermaid
flowchart LR
  crate["timber-starts"] -->|native| bin["timber binary on a host"]
  crate -->|WebAssembly| obj["TimberStore object"]
  crate -->|WebAssembly| page["the drive's page"]
  bin -->|"start, begin, end"| store[("timber's store")]
  obj -->|"start, lapse"| store
  obj -->|"dispatch, start's id"| job["timber.yml job"]
  obj -->|"offer, start's id"| broker["broker"]
  job -->|"begin, end, report"| store
```

The dispatch names the start in the workflow's `start` input, and the job ends within 60 minutes (`every-merge-and-each-deploy-runs-one-timber-workflow`):

```yaml
on:
  workflow_dispatch:
    inputs:
      start: {}
jobs:
  timber:
    timeout-minutes: 60
```

## Each delivery is at least once

Each link of this path delivers at least once: the object's alarm, the dispatch's tries, GitHub's workflow dispatch and a run's sync to the store. None of them delivers exactly once. So each step reads the start's id, and a second job of one start finds that its begin does not count and applies nothing. The cloud learns what runs from timber's own events, never from the forge's record of a run. (`one-apply-of-an-installation-runs-at-a-time`, `a-forges-entry-of-a-deploy-decides-nothing`)

## A host by hand

timber's command line runs the same rule for the installation that it applies, whatever its binding. It writes its start, waits until the cloud takes it, and applies only where the start counts. While another start is out, it says whose start it waits for. `--again` writes a start that carries the person's ask. An apply that cannot read a credential changes nothing, and its end says so. (`a-start-counts-only-where-timbers-rule-makes-it`, `an-apply-that-cannot-read-its-credential-changes-nothing`)

```console
$ timber apply production
nothing: production's apply of 2.4.0 runs in CI, began 14:03. One apply at a time.
$ timber apply production-eu --again
start 2.4.0 on production-eu, try 1, on your ask, after its refusal at 14:02
applied 2.4.0 on production-eu; report signed beside sha256:9f2c…
```
