This narrative explains when an installation's apply starts, for any operator's repositories. One rule of timber's decides each start, on a host and in the cloud. Each start, each run's begin and end, and each ask to try again is an event of timber's store. The narrative `how-timber-applies-an-environment` explains what an apply does once it starts.

## What a member sees

Where an installation does not run its channel's version, Operation says why. A run that could not read something is tried again on a longer wait each time, and the page gives the next try. A refused run waits for a member, and the inbox asks them to try again or to leave it. A person who applies by hand while a CI run goes on is refused. (`operation-says-why-an-installation-does-not-run-its-channels-version`)

![Operation, the inbox and a host's terminal: an installation that could not apply, one that was refused, and an apply refused while another runs](what-a-member-sees.svg)

## The life of a deploy

A move of a channel makes each installation that follows it want the new version. A start begins a run, and the run ends in one of three ways. A run that converged is done. A run that could not read something waits, and then starts again. A run that was refused waits for something new: a move, a new fact or a member.

```mermaid
flowchart LR
  move["channel moves"] --> start["start"]
  start --> run["run"]
  run -->|converged| done["done"]
  run -->|"could not read"| wait["wait, longer each try"]
  wait --> start
  run -->|refused| hold["wait for a new fact or a member"]
  hold --> start
```

Five things always hold:

1. One rule decides every start, wherever it runs. (`timbers-store-takes-a-start-only-where-timbers-rule-makes-it`)
2. One apply of an installation runs at a time. (`one-apply-of-an-installation-runs-at-a-time`)
3. Every run's end is recorded, and ends its own start alone. (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`)
4. A refusal is never tried again by a timer. (`a-refused-apply-starts-again-only-on-a-new-fact`)
5. What could not be read is tried again, on a longer wait each time. (`an-apply-that-could-not-read-is-tried-again-on-a-longer-wait`)

## The rule

The rule takes one installation's facts from timber's store and the time, and answers nothing, with why, or a start. Its facts are the installation's entry in the newest policy, the version that its channel names, its last report, and its starts with their runs and asks. The rule holds no clock and reads nothing else. (`timber-records-each-apply-start-in-its-own-store`)

```text
head   = the version its channel names
report = the version its last report names
start  = its newest start, with that start's run

if head == report:                       nothing: it runs its channel's version
if start is out:
   if its run has begun:                 nothing: one apply at a time
   if start.version == head:             nothing: its run waits its turn
   otherwise:                            start head at try 1, in start's place
if start ended refused or absent,
   and no new fact came after it:        nothing: the inbox asks a member
if start ended unreadable or lapsed,
   and its wait has not ended:           nothing
otherwise:                               start head, at try 1 for a new version
                                         or a new fact, else at start.try + 1
```

A start is out from when it is made until its run ends, its wait ends with no run begun, its run passes one hour, or a move replaces it. The wait of try n is 15 minutes × 2^(n−1), and never more than 4 hours. A new fact is a move of the channel, a change of the installation's own entry in the policy, a signed move of one of its credentials, or an ask. (`an-apply-that-could-not-read-is-tried-again-on-a-longer-wait`, `a-refused-apply-starts-again-only-on-a-new-fact`, `a-changed-credential-reaches-a-waiting-installation-by-a-signed-move`)

## The record

Four events of timber's store are the one record of when an apply starts. Both runners write them and read them, and no other store keeps a start. A run's end gives one of timber's three answers or converged, with the source's own words. (`timber-records-each-apply-start-in-its-own-store`, `absent-refused-and-unreadable-are-three-answers`)

| Event | Written by | Says |
|---|---|---|
| start | a runner of the rule | the installation, the version, the try, when its wait ends, its id, the start that it replaces, and who made it |
| run's begin | the run | the start that it runs |
| run's end | the run | the start that it ran; converged, refused, unreadable or absent; the source's words |
| ask | a member, or a host | the ended start to try again |

```json
{ "installation": "production", "index": "sha256:9f2c…", "try": 2,
  "wait_until": "2026-12-18T14:32:00Z", "id": "019b2f1e-…", "replaces": null, "by": "cloud" }
{ "installation": "production", "start": "019b2f1e-…", "answer": "unreadable",
  "source": { "seam": "target", "profile": "alchemy" },
  "words": "cannot read cloudflare-sites from the installation's store" }
```

## A start's life

A start is made, its run begins, and the run ends. A move replaces a start whose run has not begun. A start lapses where no run begins by its wait's end, or where its run passes one hour. (`one-apply-of-an-installation-runs-at-a-time`)

```mermaid
stateDiagram-v2
  [*] --> made
  made --> begun: the run begins
  made --> replaced: a move, before begin
  made --> lapsed: the wait ends
  begun --> ended: the run ends
  begun --> lapsed: one hour
  ended --> [*]
  replaced --> [*]
  lapsed --> [*]
```

## Who does what

A runner asks the rule and writes the start. The store takes it, or refuses it where another start is out. The run records its begin before it changes anything, applies, and records its end. The rule runs again on each event that the store takes. (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`)

```mermaid
sequenceDiagram
  participant R as runner of the rule
  participant S as timber's store
  participant A as run
  R->>S: start
  S-->>R: taken, or refused
  R->>A: begin, naming the start
  A->>S: run's begin
  A->>A: apply
  A->>S: run's end, report or refusal
  S-->>R: the rule runs again
```

## Where it runs

The rule is one crate of timber's, `timber-starts`. timber's binary runs it natively before each apply on a host. The cloud runs it as WebAssembly in the drive's TimberStore object, the object that holds timber's store. That object writes the cloud's starts, checks each start that a host pushes, and starts each CI job with the start's id. For a kind, it asks the broker to offer the launch. (`timbers-rule-of-when-is-one-crate-that-the-binary-and-the-timber-store-object-run`, `an-apply-runs-wherever-the-operator-binds-it`)

```mermaid
flowchart LR
  crate["timber-starts"] -->|native| bin["timber binary on a host"]
  crate -->|WebAssembly| obj["TimberStore object"]
  bin -->|"start, begin, end"| store[("timber's store")]
  obj -->|start| store
  obj -->|"dispatch, start's id"| job["timber.yml job"]
  obj -->|"offer"| broker["broker"]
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

Each link of this path delivers at least once: the object's alarm, the dispatch's tries, GitHub's workflow dispatch and a run's sync to the store. None of them delivers exactly once. So each step reads the start's id and does nothing for a start that already began or ended. A second job of one start finds its start begun, and applies nothing. The cloud learns what runs from timber's own events, never from the forge's record of a run. (`one-apply-of-an-installation-runs-at-a-time`, `a-forges-entry-of-a-deploy-decides-nothing`)

## A host by hand

timber's command line runs the same rule for the installation that it applies. It writes its start, waits until the cloud takes it, and applies. While another start is out, it says whose start it waits on. `--again` records an ask over a refused end. An apply that cannot read a credential changes nothing, and its end says so. (`timbers-store-takes-a-start-only-where-timbers-rule-makes-it`, `an-apply-that-cannot-read-its-credential-changes-nothing`)

```console
$ timber apply production
refused: production's apply of 2.4.0 runs in CI, began 14:03. One apply at a time.
$ timber apply github --again
asked: try github's 2.4.0 again, after its refusal at 14:02
start 2.4.0 on github, try 1, by the command line
applied 2.4.0 on github; report signed beside sha256:9f2c…
```
