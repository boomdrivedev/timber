# Verification

Judged at `d33c44be16`, by reading the code, the tests and the documents. The work
falls short in three places, so the change is not archived.

## The checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/timber-next` | Stopped by hand while it waited for room, on the person's word that no test runs on this computer. Sluice's last words: `stopped: nothing ran`. It gives no result. |
| `openspec instructions apply --json` | 34 of 34 tasks done |
| `openspec validate --strict` | valid |

**Runs that are owed**, on the Mac Studio on the bolt's newest head: every check that
`sluice exec bolt/timber-next` names, format, lint and type check among them, and
with them each test that a task names. Each named test exists. None was seen to
pass here.

## What falls short

### 1. A begin that comes after its start's lapse exits 0

Requirement: *The exit of an apply that applies nothing says whether the version is
there*: "Otherwise it SHALL exit … 3 where a later start is still to come".

The cloud can lapse a start between the host's read of it and the host's begin. The
store's order is then the start, the lapse, the begin, and the begin does not count.
`Apply::begun` (`crates/timber-core/src/runs.rs`, the branch `if !holds`) answers
each begin that does not count with `Went::nothing`, which exits 0. Here no run is at
work and the version is not there: the rule's answer is a start that is due, or a
wait. A CI job is then green with nothing deployed.

`Apply::out` takes the same case before the begin through `Apply::idle` and
`Apply::next`, so there it exits 3 and names the next try.

Needed: give the answer in `begun` by the rule's own answer too, and a test with a
lapse placed before the run's begin.

### 2. A program that has a limit outlives timber

Requirement: *No program of a run outlives timber*: "the programs of a run SHALL end
when timber ends, however timber ended".

`started` (`crates/timber-command/src/profiles/run.rs`) hands a call with a limit to
`within` or `fed_within` before it looks at the run's hour. Each puts the program in
a process group of its own, with no `Watcher`. In a run these are the programs that
tell a tool of the deploy (`profiles/tools/program.rs`, `profiles/tools/github/gh.rs`)
and the registry's credential helper (`profiles/store/registry/client.rs`). Where
timber is killed, nothing ends them, and their limit goes with timber, which alone
kept it. A repository's own program that tells of `started` can so work beside a
later run.

Needed: watch the group of each program of a run, with a limit or without, and a test
of one with a limit.

### 3. An end found at a second look is not said to wait for the cloud

Requirement: *An end that waits for the cloud is said*: "Where the store holds a
run's end and the cloud has not taken it, the apply SHALL wait up to 30 seconds for
the cloud, and then SHALL say …".

A write can be taken and its answer lost, which decision 8 of the design names.
`Under::end` then finds the end by `is_recorded` and takes it as `Stood::Held`.
`is_recorded` drops how the events were read, so an end that is on this computer's
copy alone is answered as held: no wait, and no word of it in the text or the JSON.

Needed: answer `Stood::Waits` with the sync's words where that read is not from the
source, and a test of it.

## What holds, by reading

| Capability | Judgement |
|---|---|
| `apply-runs` | Each other requirement is met. Among them: the question before the begin of a given start, one run over every branch's policy, a renamed repository's events, the hour named by an end after the target's apply, the end written until it is held, `--again` after a converged end |
| `command-line` | Met: an error after the start names the start, and the run where its begin was written |
| `installation-status` | Met: the next try is the rule's own answer, and a pattern shows its channels' newest start |
| `drive-store` | Met: five events in the published form, the table `starts`, one commit of an end with its report or refusal, protocol 19 |
| `seam-contracts`, `seam-fakes`, `conformance-suite` | Met |
| `actions-workflow` | Met: the input `start` and `timeout-minutes: 60`, in the writer, its snapshots, this repository's `timber.yml` and the guide |

## Smaller things, which hold nothing back

- An installation that is only kept up to date, where a run begins between the two
  looks at it: the target is handed nothing, as asked, but the apply exits 3 beside
  its line `nothing:`, though another run is at work (`Apply::kept`).
- `timber apply` of an installation that follows a pattern exits 0 on a host, which
  the exit's requirement does not name. Where the store's policy has the
  installation follow another channel, it exits 4 as if it were not declared.
- On a drive with the cloud, an event that timber doesn't know is read again for 30
  seconds before the answer, though no wait changes it (`Apply::settled`).
- No test has a target's program exit 3 after it was handed a key and reads the
  exit code in the end, as that scenario says. The code carries it.

## For the landing

Sluice says that this branch would conflict with #721,
`fix/timber-next--a-branchs-policy-speaks-only-for-its-own-channel`, in eight files,
`governed.rs`, `installation-apply/spec.md` and `seam-contracts/spec.md` among them.
Commit `e7cd40e1d7` here makes the fix that #721 is named for.
