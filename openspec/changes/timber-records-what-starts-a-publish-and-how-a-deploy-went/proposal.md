# Proposal

## Why

A deploy that stops halfway leaves nothing that the rest of the drive can read.
timber records a report where the installation converged and a refusal where the
policy said no. An apply that could not read a key, or whose computer went away,
records nothing, and two computers can apply one installation at once
(`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start@8ac53c13a155`,
`one-apply-of-an-installation-runs-at-a-time@568aefc2686b`).

```console
$ timber apply live
began live's start 019b2f1e…, 0.4.0, try 1
unreadable: cannot read CLOUDFLARE_API_TOKEN from the installation's place

$ timber status
live  runs 0.3.0 since 2026-12-28 09:12
  start 0.4.0  try 1  unreadable at 14:02: cannot read CLOUDFLARE_API_TOKEN  next try 14:15
```

## What it comes after

This change is built once both of these are on `bolt/timber-next`:

- **The crate `timber-starts`**, timber's rule of when, by the change
  `timber-starts-holds-the-rule-of-when`. That change owns the crate, the
  capability `apply-starts` and every case of the rule. This one calls the crate.
- **The pin of the published set** that holds `ApplyJobStarted`, `ApplyFinished`,
  `ApplyTimedOut` and `ApplyRetryRequested` beside `ApplyStarted`
  (`a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`).

## New names

| Name | Where | What it is |
|---|---|---|
| run | timber's store | one try of `timber apply` under a start, from its begin to its end |
| `timber apply --start <id>` | the command line | the start that a CI job or a launch runs |
| `timber apply --again` | the command line | a person asks for a deploy once more |
| `starts` | the store's tables | the starts, begins, ends, lapses and asks of each installation |

## What Changes

- On a host, `timber apply` asks timber's rule of when, writes the start that the
  rule makes and applies only where that start counts. An apply that applies
  nothing says why, and its exit says whether the channel's version is there: 0
  where it is or another run is at work on it, 1 where a person has to ask, 3
  while a later try waits, and 4 where the policy or the start is missing.
- In a CI job and in a launch, `timber apply` runs under the start that it was
  given, and writes none.
- Each run records its begin before it changes anything, and its end on each way
  out: `converged`, `refused`, `unreadable` or `absent`, with the source's words.
- One run of an installation goes on at a time, whichever branch's policy it runs
  by.
- A run's end is written until the store holds it.
- A host's run ends itself one hour after its begin, and its programs end with
  timber.
- `timber apply --again` puts the channel's version there once more, also where the
  newest deploy converged and the target lost it since.
- `timber status` shows each installation's newest start and how it went.
- `timber.yml` takes the dispatch's `start`, and its job ends within 60 minutes.
- **BREAKING**: `timber apply` in a CI job that names no start applies nothing and
  exits 4.
- **BREAKING**: where the drive has the cloud, `timber apply` on a host that can't
  reach it applies nothing.

## Out of scope

| Part | Where it is made |
|---|---|
| The rule of when, its cases and its WebAssembly, but the ask where no start is held | timber's change `timber-starts-holds-the-rule-of-when` |
| What starts a publish, in the recorded policy | timber's fix `timber-says-what-starts-a-publish` |
| The published forms of the events | the drive's cloud, whose set timber pins |
| The cloud's starts, lapses, dispatches and launches, and a member's ask | the drive's cloud |
| `--params`, the file of a launch's arguments, `start` among them | timber's change `timber-has-the-kinds-publish-and-apply` |
| The dispatch's `start` handed to `timber apply --start` | `boomdrivedev/timber-action`, before this change is released |
| A start, on a host, of an installation that follows a pattern of channels | no change yet; the command says that the cloud starts it |

## Capabilities

### New Capabilities

- `apply-runs`: under which start an apply runs, what it records of its begin and
  its end, and when it ends itself.

### Modified Capabilities

- `drive-store`: the events of a start, a run, a lapse and an ask are written, read
  and kept in the table `starts`.
- `seam-contracts`: the drive store records them and answers one installation's
  events in order.
- `seam-fakes`: the fake drive store keeps them.
- `conformance-suite`: the drive store's group and the apply group hold them.
- `command-line`: `timber apply --start` and `--again`, and their answers.
- `installation-status`: each installation's newest start and how it went.
- `apply-starts`: an ask counts where no start is held.
- `actions-workflow`: the dispatch's `start`, and the job's bound in time.

## Impact

- `timber-seams`, `timber-core`, `timber-fakes` and `timber-conformance`: the
  records, the run and their scenarios.
- `timber-command`: the drive store and its socket's protocol, `apply`, `status`
  and `init actions`.
- `timber-core` depends on `timber-starts`, so an edit of the rule runs the checks
  of the core and of what depends on it.
- `.github/workflows/timber.yml`, the site's guides and the skill
  `setting-up-timber`.
