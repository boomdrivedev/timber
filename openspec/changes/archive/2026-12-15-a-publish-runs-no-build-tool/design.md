# Design

## Context

See proposal.md, Why. This change rests on these claims:

- `a-publish-runs-no-build-tool@425b9e23a77d`
- `a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`
  (its Option 1)
- `publish-offers-only-what-the-verdicts-name-and-moves-nothing@54e4b403873b`
- `timber-reads-sluice-and-moon-and-neither-knows-timber@2fee66bb54b3`
- `the-policy-seam-answers-the-repositorys-declarations@d6dd356a8a64`
- `a-host-pushes-only-the-cache-entries-of-its-own-tasks@de7b0d2ca905`
- `every-outputs-outcome-is-read-before-anything-is-offered@f670cf020fe3`
- `absent-refused-and-unreadable-are-three-answers@828b967a760f`
- `the-core-names-no-outside-system@1db04bfcca10`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`

Today:

- `Moon::open` (`crates/timber/src/profiles/build/moon/mod.rs`) reads
  the common git directory and then `moon --version`, at the start of
  ensure, report and left. Report and left also run
  `moon task <target> --json` to learn where a task's files are.
- `Run::component` (`crates/timber-core/src/publish.rs`) renders the
  entry of every passing verdict into the publisher's working tree, then
  asks `ensure` of every output, whatever the landing carries, then
  `report` of each. moon replays each output from the archive the render
  wrote, in the revision's checkout under `.git/timber/builds/<commit>`,
  whose `.moon/cache/outputs` links to the working tree's. The core joins
  an output to its verdicts by the build identity that report answers.
- A component with no outputs still asks `ensure` of an empty list, which
  opens the profile and runs `moon --version`.

A moon archive, `<hash>.tar.gz`, holds the task's declared outputs at
their paths from the workspace's root, and moon's logs under
`.moon/cache/states/`.

The flow this change makes:

```text
landing carries verdicts                       landing carries none
------------------------                       --------------------
task  = declarations.task_of(output)           ensure(revision, outputs)   moon runs here, alone
verdict = first passing verdict whose          report(revision, output)    reads run report + archive
          check == task                        judge by the build's outcome
build = verdict.build
fill(entry of build)  -> archive in outputs dir
restore(revision, output, build)               component with no outputs:
      -> files from the archive, written          no build call, no fill
         into the revision's checkout
pack what restore answered
```

## Goals / Non-Goals

**Goals:**

- No moon process, and no read of moon's version, in a publish of a
  landing with verdicts or of a component with no outputs.
- moon runs in ensure alone; every read of where a task's files are
  comes from the checkout.

**Non-Goals:**

- Any change to how the pool's run job or `timber push` writes cache
  entries, or to `timber sync`, which renders entries for moon to replay.
- Any change to the moon-cache projection's render.

## Decisions

### 1. Restore is a fifth operation of the build seam

The build seam gains `restore(revision, output, build)`. The moon
profile reads the archive of `build` in moon's outputs directory and
writes its files into the revision's checkout. timber reads moon's
archive, as it reads moon's run report; moon runs nothing.

- Not taken: the moon-cache projection's render writes the archive's
  files as well. `timber sync` uses that render so that moon replays in
  the person's checkout. And the projection knows no revision's checkout.
- Not taken: the core reads the archive. The archive's form is moon's,
  and the core names no outside system
  (`the-core-names-no-outside-system`).

### 2. The files come from the entry in the checkout, and the table names the task alone

`[build.outputs.<output>]` keeps one key, `task`. Where an output's files
land is read from the archive of its build identity, rendered in the
checkout: its entries outside `.moon/`. This is the Option 1 of
`a-publish-with-verdicts-asks-the-build-seam-for-nothing`, "packs the
files that the entry rendered". The narrative of
`a-publish-runs-no-build-tool` says that the task and where the files
land are read from the `[build.outputs]` table, not from moon. This
change reads the task from the table. It reads the files from the entry
of the verdict of that task, and never from moon. It adds no key that
names the files. Task 1.1 proposes this reading to Boom as a decision.

- Not taken: a `files` key in `[build.outputs.<output>]`. It repeats the
  `outputs` of the task in `moon.yml`, and the two can drift apart.
  sluice's `.config/timber.toml` names no files. So a required key breaks
  sluice's publish, and an optional key gives two ways to find the same
  files.

### 3. An output's verdict is the verdict of its task

Where the landing carries verdicts, the core takes each output's task
from the declarations and finds the verdicts whose check is that task.
sluice names a check by the moon task it runs. The build identity is the
one that the first passing verdict of that check names, in the landing's
order. The provenance carries every verdict that names that build
identity, as it does now. In declared order, the first output that
fails refuses the version:

| case | answer |
|---|---|
| the policy names no task for the output | refused `unchecked`, naming the output and the checks |
| no verdict is of the task | refused `unchecked`, naming the output, the task and the checks |
| every verdict of the task failed | refused `not_passed`, naming the first failed verdict's build identity, from the landing |
| the store lacks the entry, or no projection renders it | refused `not_in_store`, naming the output and the build identity |
| restore answers other than the output | that answer |

`Why::Unchecked { output, task: Option<BuildTask>, checks: Vec<Check> }`
replaces `Why::Unnamed`. No publish reads a build identity from a build
that no verdict names any more, so `unnamed` cannot happen. The drive
store records the words of a refusal and no reason, so no event changes.

- Not taken: the build answers each output's build identity with no run
  (the decision's Option 2). moon gives a task's hash only by a run.

### 4. Only the outputs' entries are rendered

The publish resolves and renders, once for each build identity, the
entries of the outputs' build identities. Today it renders the entry of
every passing verdict, a lint's logs among them, so that moon replays
from them. With no ensure, no one reads those entries.

### 5. moon runs in ensure alone

`open` reads the common git directory alone. Ensure reads moon's version
before it runs a task, so a moon that cannot run is unreadable before
any refusal. Ensure keeps `moon task --json` for its check that a task
left its declared files, since it runs moon in any case. Report and left
read files from the archive of the task's hash:

- report of a failed task names no files, since moon archives no task
  that fails. The publish refuses that output in any case.
- report of a passing task with no archive is absent, naming the output.
  This is a task that moon does not cache.
- left already names only hashes that have an archive.

One function in the moon profile reads an archive's file list, and
report, left and restore share it.

- Not taken: report and left keep `moon task --json`. Then a read of
  where files land runs moon, against
  `a-publish-runs-no-build-tool`'s rule that moon runs only to make or
  replay.

### 6. Restore writes into the revision's checkout

Restore writes into `.git/timber/builds/<commit>`. If that checkout is
missing, it is made with `git worktree add` and its outputs are shared,
as ensure makes it. Restore writes over what is there. It skips entries
under `.moon/`. It refuses a build identity that is not a task hash, and
an entry whose path leaves the checkout. It writes nothing for either.

- Not taken: the publisher's working tree. That tree is the person's.
  The checkout is timber's and holds exactly the revision. Report in the
  path with no verdicts names files there too, so a pack reads from one
  place on either path.

### 7. A component with no outputs asks the build nothing

`Run::component` asks no build operation and renders no entry where the
component declares no outputs. It goes on to claim the version and offer
its notes.

### 8. The tests

- Unit tests in the moon profile, with `StubMoon` keeping each asking and
  with real `tar.gz` archives that the tests write, cover the reads that
  run no moon, the order of ensure, restore and its refusals.
- The conformance build group adds restore with the tool out of reach,
  and an unreachable tool for ensure alone. `BuildRig` gains
  `rendered(revision, output) -> BuildId`: the output made on the second
  host, and its entry placed where the rig's host renders entries. The
  moon rig (`tests/end_to_end/build_moon.rs`) and the fakes' rig
  implement it.
- The conformance world declares a task `<output>:make` for each output
  (`site:make`, `server:make`, and the tasks of the two components'
  outputs), and its verdict helpers are of those tasks.
- The binary tier runs `timber publish` with `PATH` set to a directory of
  links to the programs that the publish runs, and with no moon:
  `pool_run_publish.rs` for its outputs and for timber's two archives,
  and a new test of a repository that declares no outputs.

## Risks / Trade-offs

- [An output whose task moon does not cache has no archive, so on a
  plain branch it is now absent where it was offered] → moon caches a
  task by default, and a landing with verdicts already needs the
  archive. The answer names the output.
- [A later moon writes its archive in another form] → restore answers
  unreadable, naming the archive, with the parser's words. `.prototools`
  pins moon, and the binary tier reads real archives.
- [Two passing verdicts of one task name two build identities] → the
  first in the landing's order is taken, and the provenance names it with
  every verdict that names it.
- [timber's own `publish` job runs `v0.16.1`, which reads moon's version]
  → out of scope, as the proposal says. The tag moves once a version that
  carries this change is published.

## Migration Plan

A program that reads a publish's answer and matches the reason
`unnamed` gets `unchecked` in its place. No stored data changes. To roll
back, revert the change.
