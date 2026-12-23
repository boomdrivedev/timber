# Design

## Context

See proposal.md for why. What the approach rests on:

- `crates/timber-core/src/checks.rs` judges how each required check stands
  at a revision, for a move, an apply and status. `Checks::acted_on` turns
  an answer read as last fetched into an unreadable one, for an act.
- `newest_for` in `crates/timber-core/src/status.rs` picks the newest
  version that a channel can take, by the chain of the channel it is bound
  to, or by the component's record.
- `chosen` in `crates/timber-core/src/verify.rs` picks the component, and
  refuses where several are declared and none is named.
- The landing seam only reads. `timber promote` prints
  `timber test <component>@<version> --for <channel>` already, from
  `asks_for` in `crates/timber-seams/src/standing.rs`.
- `sluice check <revision> --check <name>... --branch <branch> --json`
  asks for checks at a revision that the branch holds, and answers without
  waiting. Its document has `branch`, `revision` and `checks`, each with
  `check`, `state` (`passed`, `failed`, `running` or `waiting`) and, where
  it waits or failed, `why`. A check that runs or waits is joined, one
  with a trusted pass is answered from its record, and one that failed
  runs again. A refusal exits 2 with
  `{"error":{"kind":"refused","message":…,"next":[…]}}` and asks for
  nothing.
- The binding knows a CI job by `place.job`, which is there where
  `GITHUB_ACTIONS` is `true`.

## Goals / Non-Goals

**Goals:**

- One command asks for what a version lacks, for a person and for a clock.
- What counts as passed is what a move counts, by the same code.
- timber asks only where every check it names is proved not passed.

**Non-Goals:**

- Carrying each ended result into timber's store. The unit
  `timber-keeps-in-its-store-each-signed-run-that-it-counts` does it, and
  `--due` here picks the version and asks.
- Showing in status that a check runs, or that it waits and why. It needs
  a read of sluice's that asks for nothing, which comes in pieces of its
  own.
- A clock, a wait for the results, or a move once they pass. `timber
  follow` moves the channel.

## Decisions

### 1. The ask is an operation of the landing seam

```rust
fn ask_checks(&self, branch: &Branch, revision: &Revision, checks: &[Check])
    -> SeamResult<AsksAnswered>;

pub struct AsksAnswered { pub by: Source, pub checks: Vec<AskedCheck> }
pub struct AskedCheck { pub check: Check, #[serde(flatten)] pub state: AskState }
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AskState {
    Running,
    Waiting { why: Option<String> },
    Passed,
    Failed { why: Option<String> },
}
```

The core stays free of sluice, and a landing with no such act refuses by
the same trait. The answer keeps the order asked, one entry for each
check. The operation has no default body, so each landing decides it.

*Not taken:* a seam of its own for a runner. The results come back
through the landing, so one profile has to own both.

### 2. One refusal, naming the checks

`Why::NotAsked { revision, checks, because }`, with `because` one of
`no_act` (the landing runs no check when asked), `unsigned` (sluice with
no remote bound), `ci_job` and `refused` (the landing's own refusal, its
message in `said`). The landing makes the refusal, since it is handed the
checks. The command's exit is 1, as for each refusal. It is not recorded
in the drive store: nothing was to change there.

sluice with no remote refuses as `unsigned` because it signs nothing
there. The heavy test would run, and its result could never count.

### 3. A CI job's landing is wrapped, not detected in the core

For `timber test`, where `place.job` is there, the binding wraps the
landing it bound: each read goes through, and `ask_checks` refuses as
`ci_job` without calling it. So a job names what is missing and starts
nothing. Where nothing is to be asked for, the command answers there as on
a host. The wrapper holds for a drive of any name, `local` among them.

*Not taken:* a flag of the ask that says where it runs. The core reads no
environment.

### 4. The core's one function

`crates/timber-core/src/tests_asked.rs` holds `test(seams, history,
&TestAsk)`. `TestAsk` has the branch, the channel, and `which`:
`Named { component, version }` or `Due { component }`. In order:

1. the branch's head, landed, and the component by `chosen`;
2. the channel as the policy lists it there, absent naming both where it
   lists none;
3. the publish: for `Due` by `newest_for`, for `Named` the component's
   record of that version, absent naming both where it holds none;
4. the standings by `checks::judged` at the record's revision, with what
   the channel's head counted where the head is that version, then
   `acted_on`, so a copy as last fetched asks for nothing;
5. the checks to ask for, and one `ask_checks` for all of them, only
   where there is one.

Steps 3 and 4 are status' own code, moved into functions that both call.
So `--due` and status never name two versions.

The answer, `Tested`, has the channel, the version, the revision and each
required check in the policy's order: its standing, and `asked`, the
landing's answer, where it was asked for. A channel that requires no
check answers with none, asks the landing nothing, and exits 0.

### 5. What is asked for differs between a name and `--due`

- **A named version** asks for each check that has not passed, a failed
  one among them, as the accepted rule says: "leaves out what a trusted
  signer has passed … and asks for the rest". A person who names a version
  may want the failed test run again. The failure still counts, so the
  text says that the version cannot meet that check.
- **`--due`** asks for nothing where any check failed, since no pass could
  then bring that version to the channel.

### 6. What sluice answers and what counts are kept apart

sluice may answer `passed` for a check that timber calls missing: the
signer has expired, or the policy names another. timber prints sluice's
state as sluice's, and never turns it into a standing. A move counts only
the signed record.

### 7. The sluice landing's ask

It resolves the revision to its whole commit, as `checks_at` does, and
runs `sluice check <commit> --check <name>... --branch <branch> --json`
in the repository, git's own variables removed. A new `Tool` for `sluice`
sits beside `git`, with `sluice_program` to name another, as
`git_program` does.

| what sluice did | timber's answer |
|---|---|
| exit 0, a document of this revision holding each check asked | the states, in the order asked |
| exit 0, anything else: no such document, another revision, a check missing, a state it does not know | unreadable, naming what |
| exit 2 with an error document of the kind `refused` | refused, `because` `refused`, the message in `said` |
| any other exit, or no such program | unreadable with sluice's words |

An older sluice, which has no `check`, prints no error document, so it is
unreadable with its words and never a refusal. Keys that timber does not
know are passed over, so sluice can add some.

### 8. The command

```console
$ timber test cli@0.42.0 --for stable
cli 0.42.0 needs 2 checks for stable, at 4f1c9ae…
  check cli:test-tools passed by forge
  check cli:test-e2e missing (counted from forge); asked of sluice, running
```

`<version>` is `<component>@<version>`, or the version alone where the
repository declares one component. Exactly one of `<version>` and `--due`
is given, and `--component` goes with `--due` alone. `--for` is required;
`--branch`, `--drive` and `--json` are those of `timber promote`. A split
at the last `@` reads the component, since a version holds none.

With several components declared, `--due` needs `--component`, as `timber
promote` does, so a clock runs one line for each. One line for all would
need an answer for each component and an exit for the worst.

It binds as status does: the drive store read, each signer verify-only,
and no store made. It records nothing.

### 9. Status gives the command

`ChannelChecks` gains `ask`, the command, there only where a check is
missing, made in the core by the function that a refusal's words use. The
text prints it at the end of each missing check's line. Status calls
`checks_at` alone, never `ask_checks`.

### 10. Tests stand in for sluice

Unit tests answer `sluice` by the stand-in of `profiles::run`. The binary
tier's landing group gives `sluice_program` a script that prints a
document, since a host's sluice may be older than `sluice check`. The
documents are those of sluice's own examples, one for each state.

## Risks / Trade-offs

- [timber knows a CI job by GitHub Actions alone] → in another service
  `timber test` runs as on a host, and asks where that machine has a
  sluice that can submit.
- [A person who names a version with a failed check spends machines on a
  run that cannot count] → the line says so, and `--due` never does it.
- [`--due` asks again each night for a check that ended with no signed
  result, by a time limit say] → sluice's answer shows its state, and the
  check stays missing in status.
- [sluice reads the tasks of the revision before it answers, which can
  take minutes on a cold checkout] → `timber test` waits for that answer
  and for no check.
- [`--due` before the followed channel holds a version answers absent and
  exits as absent] → a clock's log names the channel that is empty.

## Migration Plan

Nothing changes until someone runs `timber test`. To go back, stop the
clock that runs it. Checks already asked for run to their end.
