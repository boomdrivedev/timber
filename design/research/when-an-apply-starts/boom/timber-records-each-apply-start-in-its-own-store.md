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
   line. A run's begin, a run's end and a member's ask are events of the
   same store.
2. timber's code holds the rule of when, one crate that the binary and
   the cloud's TimberStore object run
   (`timbers-rule-of-when-is-one-crate-that-the-binary-and-the-timber-store-object-run`).
   The store takes a start only where the rule makes it
   (`timbers-store-takes-a-start-only-where-timbers-rule-makes-it`).
3. An installation wants a start when its channel names a version other
   than the one that its last report names, so a move back to an earlier
   version starts it. A move replaces a start whose run has not begun by
   a start of the new version at try 1, at once.
4. A start is out from when it is made until its run ends, its wait ends
   with no run begun, its run passes one hour, or a move replaces it.
   One apply of an installation runs at a time
   (`one-apply-of-an-installation-runs-at-a-time`).
5. Each run records its begin and its end under its start, and an end
   ends its own start alone
   (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`).
   A refused or absent end waits for a new fact or a member's ask
   (`a-refused-apply-starts-again-only-on-a-new-fact`). An unreadable end
   or a lapse keeps the start's wait
   (`an-apply-that-could-not-read-is-tried-again-on-a-longer-wait`).
6. For a `ci` binding, the TimberStore object writes the start and
   starts the job through the Boomdrive App, naming the start. The
   concurrency group of `timber.yml` groups the job's runs by
   installation, and cancels none
   (`every-merge-and-each-deploy-runs-one-timber-workflow`). For a `kind`
   binding, the object writes the start and asks the broker to offer the
   kind's launch. The run begins when a host takes the launch.
7. timber's command line runs the same rule for the installation that it
   applies, by hand or on a schedule, and writes the same events. It
   starts no CI job and offers no launch.
8. The Broker object and the Planning object read nothing of timber's
   store, and no store of the cloud but timber's holds a policy, head,
   report or start of timber's.

```mermaid
flowchart LR
  rule["timber's rule"] --> cloud["TimberStore object"]
  rule --> cli["timber's command line"]
  cloud -->|"start"| store[("timber's store")]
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
- Option 2 keeps a timber fact in a store that timber with no cloud
  does not have. Option 3 mixes deploys into the broker.
