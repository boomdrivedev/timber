Sources: the claims `an-apply-runs-wherever-the-operator-binds-it`,
`the-cloud-reaches-github-through-the-one-boomdrive-app-in-every-stage`,
`rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone`,
`timber-runs-in-a-ci-job-by-its-own-action` and
`every-merge-and-each-deploy-runs-one-timber-workflow`.

## Context and problem statement

The cloud starts each apply that a repository's CI runs
(`an-apply-runs-wherever-the-operator-binds-it`). Where an object of the
cloud holds the rule of when, it copies timber's policies, heads and
reports into its own store, and records each start there. The person,
2026-12-10: "There's no reason the cloud event couldn't trigger an event
that gets stored. Storing that event could just as easily be done ad hoc
from a CLI as it could from a cloud implementation so that needs to move
out of planning and into Timber's domain."

On 2026-12-18, a start of timber's installation `github` stood at try 7,
with a wait of 4 hours. A move of `timber/beta` found that start out, so
no start of the new version was made until the wait ended. The same day,
the rule ran only in the cloud's Planning object, which kept its own
start in its own store. A report ended any start of its installation, and
an apply that could not read its credential recorded nothing.

## Considered options

1. timber's store records each start, by timber's rule, and the cloud
   or timber's command line runs the rule (chosen).
2. An object of the cloud keeps the rule and the starts in a store of
   its own.
3. The Broker object keeps the rule and the starts.

## Decision outcome

Option 1.

1. A start of an apply is an event of timber's store. It names the
   installation, the version, the try, when its wait ends, its own id,
   the start that it replaces, and who made it: the cloud or the command
   line. A run's begin, a run's end, a lapse and a member's ask are
   events of the same store, of version 4 of its schema.
2. timber's code holds the rule of when, one crate that the binary, the
   cloud's TimberStore object and the page run
   (`timbers-rule-of-when-is-one-crate-that-the-binary-the-cloud-and-the-page-run`).
   A start counts only where the rule makes it, in the store's order
   (`a-start-counts-only-where-timbers-rule-makes-it`).
3. An installation wants a start when its channel names a version other
   than the one that it last ran, by its last report or a converged end,
   so a move back to an earlier version starts it. A move replaces a
   start whose run has not begun by a start of the new version at try 1,
   at once.
4. A start is out from when it is made until its run ends, a lapse ends
   it, or a move replaces it. A run applies only once its begin counts,
   and holds its start for one hour at most
   (`one-apply-of-an-installation-runs-at-a-time`). On a drive with the
   cloud, the TimberStore object records each lapse by its own clock.
5. Each run records its begin and its end under its start, and an end
   ends only the start that it names
   (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`).
   A refused or absent end waits for a new fact or an ask
   (`a-refused-apply-starts-again-only-on-a-new-fact`). An unreadable end
   or a lapse keeps the start's wait, of 15 minutes for try 1, twice as
   long for each try after, and never more than 4 hours
   (`an-apply-that-could-not-read-is-tried-again-on-a-longer-wait`).
6. For a `ci` binding, the TimberStore object writes the start and
   starts the job through the Boomdrive App, naming the start. The
   concurrency group of `timber.yml` groups the job's runs by
   installation, and cancels no running job
   (`every-merge-and-each-deploy-runs-one-timber-workflow`). A CI job
   whose dispatch names no start applies nothing, and says why.
7. For a `kind` binding, the object writes the start and asks the
   broker to offer the kind's launch, naming the start. The start is out
   until a host's run begins or its wait ends, and a begun run holds it
   as any run does. A lapse or a move ends the launch's offer. A lease
   that its host renews while it is alive does not hold the start, since
   no target refuses a run that wakes after its lease ended.
8. timber's command line runs the same rule for the installation that it
   applies, whatever its binding: a person may apply any installation at
   a host, and a scheduler runs `timber apply` on its own clock. It
   writes the same events, and starts no CI job and offers no launch.
   `timber apply --again` writes a start that carries the person's ask.
9. A member asks from the inbox's card, under `boomdrive.rail.answer`.
   The store's object takes a member's ask only from the member whom it
   names (`an-event-that-names-its-maker-is-pushed-by-its-maker`).
10. The Broker object and the Planning object read nothing of timber's
    store, and no store of the cloud but timber's holds a policy, head,
    report or start of timber's.

```mermaid
flowchart LR
  rule["timber's rule"] --> cloud["TimberStore object"]
  rule --> cli["timber's command line"]
  cloud -->|"start, lapse"| store[("timber's store")]
  cli -->|"start, begin, end"| store
  cloud -->|"workflow dispatch, start's id"| ci["repository's CI"]
  ci -->|"begin, end, report"| store
```

## Consequences

- Good: each start is in timber's history, with or without the cloud.
- Good: the broker hands out the drive's work alone, and reads no other
  tool's domain.
- Good: no wait of an older version holds a new version back, and a move
  costs one job.
- Good: each failed deploy is in the store with its answer, so the page
  and the inbox can show it.
- Bad: each run writes two more events, its begin and its end.
- Bad: an apply that takes more than one hour ends unreadable at the
  hour.
- Bad: a host that sleeps through its apply's hour can run its adapter
  for a moment after it wakes, before timber ends the program.
- Option 2 keeps a timber fact in a store that timber with no cloud
  does not have. Option 3 mixes deploys into the broker.
