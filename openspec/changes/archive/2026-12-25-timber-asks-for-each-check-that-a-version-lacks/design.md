# Design

## Context

See proposal.md for why. What the approach rests on:

- `checks::judged` in `crates/timber-verify/src/checks.rs` judges how each
  required check stands, over a `Requiring`, for a move, an apply and
  status. `Checks::acted_on` turns an answer read as last fetched into an
  unreadable one, for an act.
- `newest_for` in `crates/timber-core/src/status.rs` picks the newest
  version that a channel can take, by the chain of the channel it is bound
  to, or by the component's record.
- `chosen` in `crates/timber-verify/src/landed.rs` picks the component, and
  refuses where several are declared and none is named.
- A channel's keys are `CHANNEL` in
  `crates/timber-verify/src/policy/keys.rs`, and `ChannelTable` in
  `policy/mod.rs` reads them. The two are the settings' schema: no schema
  file of the policy exists. `timber check`, every command and the page's
  WebAssembly module read a file through them.
- The landing seam only reads. `timber promote` prints a command from
  `asks_for` in `crates/timber-seams/src/standing.rs`.
- `sluice check <revision> --check <name>... --branch <branch> --json`
  asks for checks at a revision that the branch holds, and answers without
  waiting. Its document has `branch`, `revision` and `checks`, each with
  `check`, `state` (`passed`, `failed`, `running` or `waiting`) and, where
  it waits or failed, `why`. A check that runs or waits is joined, and one
  with a trusted pass is answered from its record. A refusal exits 2 with
  `{"error":{"kind":"refused","message":…,"next":[…]}}` and asks for
  nothing.
- The binding knows a CI job by `place.job`, which is there where
  `GITHUB_ACTIONS` is `true`.

## Goals / Non-Goals

**Goals:**

- One command asks for what a version lacks, for a person and for a
  scheduler.
- What counts as passed is what a move counts, by the same code.
- timber asks only where every check it names is proved missing.
- A policy file with wrong times is refused where it is written, by each
  reader of it.

**Non-Goals:**

- The parts that proposal.md leaves out.
- A clock, a wait for the results, or a move once they pass. `timber
  follow` moves the channel.

## The setting's documentation, as drafted

`a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53` has
the person read a new key as its reader will. The self-hosting guide gives:

> A channel can say when its checks are asked for, beside the checks:
>
> ```toml
> [channels.live]
> bound_to = "beta"
> policy = "manual"
> check_schedule = "0 2 * * *"      # 02:00 each night
> timezone = "America/New_York"
> require = [
>   { kind = "check", check = "shop:load-test", signers = ["ci"] },
>   { kind = "check", check = "shop:accessibility", signers = ["ci"] },
> ]
> ```
>
> | key | what it takes | where it is left out |
> |---|---|---|
> | `check_schedule` | the times that the channel's checks are asked for, in five-field cron: minute, hour, day of month, month, day of week | the checks run when someone asks |
> | `timezone` | the time zone of those times, by its IANA name | UTC |
>
> One schedule holds for all of the channel's checks, since the channel
> takes a version only where each check passed on that one version.
>
> The two keys start nothing by themselves. timber holds no clock: run
> `timber qualify --due --for live` on a schedule of your own.
>
> timber refuses the file where:
>
> - the times are no five-field cron: `@daily`, six fields, or an hour of
>   25;
> - no time zone has that name;
> - `check_schedule` stands on a channel that is bound to no other: such a
>   channel takes each version first, so no channel before it holds one to
>   check.

The three refusals read:

```text
[channels.live] names check_schedule = "every night", which is no five-field cron: a schedule is five fields (minute, hour, day of month, month, day of week), and this one has 2
[channels.live] names timezone = "New York", and no time zone has that name: write an IANA name such as "America/New_York", or leave it out for UTC
[channels.edge] names check_schedule, and edge promotes from no other channel: name that channel in bound_to, or take check_schedule out
```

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
checks. The command's exit is 1, as for each refusal. It is never recorded
in the drive store, so no record format takes the new reason.

sluice with no remote refuses as `unsigned` because it signs nothing
there. The check would run, and its result could never count.

### 3. A CI job's landing is wrapped, not detected in the core

For `timber qualify`, where `place.job` is there, the binding wraps the
landing it bound: each read goes through, and `ask_checks` refuses as
`ci_job` without calling it. So a job names what is missing and starts
nothing. Where nothing is to be asked for, the command answers there as on
a host. The wrapper holds for a drive of any name, `local` among them.

*Not taken:* a flag of the ask that says where it runs. The core reads no
environment.

### 4. The core's one function

`crates/timber-core/src/qualify.rs` holds `qualify(seams, history,
&QualifyAsk)`. `QualifyAsk` has the branch, the channel, the component
where one is named, and `which`: `Version(version)` or `Due`. In order:

1. the branch's head, landed, and the component by `landed::chosen`;
2. the channel as the policy lists it there, absent naming both where it
   lists none;
3. the publish: for `Due` by `newest_for`, for `Version` the component's
   record of that version, absent naming both where it holds none;
4. the standings by `checks::judged` at the record's revision, with what
   the channel's head counted where the head is that version and counts
   (decision 10), then `acted_on`, so a copy as last fetched asks for
   nothing;
5. the checks to ask for, and one `ask_checks` for all of them, only
   where there is one.

Steps 3 and 4 are status' own code, moved into functions that both call.
So `--due` and status never name two versions.

The answer, `Qualified`, has the component, the channel, the version, the
revision and each required check in the policy's order: its standing, and
`asked`, the landing's answer, where it was asked for. A channel that
requires no check answers with none, asks the landing nothing, and exits 0.

### 5. Only a missing check is asked for

- **A named version** asks for each missing check, also where another
  check failed: the person asked for that version, and may want to know
  how the rest stands.
- **`--due`** asks for nothing where any check failed, since no pass could
  then bring that version to the channel.
- **A failed check is never asked for again.** Its failure stands at that
  revision, so a second run could not count. The text says that the
  version cannot meet it.

The unit's words ask for "the missing ones". The rule's first bullet has
"the missing ones run" too, and further on it "leaves out each check that
a trusted signer passed" and "asks for the rest", which read alone takes
in a failed one. This change follows the unit's words.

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
$ timber qualify 2.4.0 --for live
shop 2.4.0 at 4f1c9ae… needs 2 checks for live
  shop:load-test      passed by ci
  shop:accessibility  missing; asked of sluice, running
```

Exactly one of `<version>` and `--due` is given, and `--component` goes
with either. `--for` is required; `--branch`, `--drive` and `--json` are
those of `timber promote`. With several components declared and none named
it is refused, as `timber promote` is, so a scheduler runs one line for
each.

It binds as status does: the drive store read, each signer verify-only,
and no store made. It records nothing.

### 9. One function gives the command

`standing.rs` gets one function that gives `timber qualify <version> --for
<channel>`, with `--component <name>` where the channel names a component.
A refusal's words and status both call it. A channel names its component
wherever the repository declares any, so a repository that declares one
gets the flag too, where it is right and not needed. The seams do not know
how many are declared.

`ChannelChecks` gains `ask`, that command, there only where a check is
missing. The text prints it at the end of each missing check's line.
Status calls `checks_at` alone, never `ask_checks`.

### 10. Status counts only what a move that counts counted

`channel_checks` takes the claims of the channel's head as counted with no
check of the move's own signature. `checks::judged` lets a counted pass
stand beside a failure, after its signer expired, and under the signer's
entry at the revision that the move names. So a forged move that names
such a pass makes status show it passed, where an apply refuses the move.
The test `a_channels_checks_keep_what_its_heads_move_counted` passes today
on a move signed by `gate`, which the policy names for nothing.

A move's results count for status and for `timber qualify` where the move
passes each step of an apply's check that reads no version's store:

- its signature and its run: `counts`, which verify has already in
  `crates/timber-core/src/verify.rs`, over `counted::signed`,
  `check::signed` and `check::ran`. It moves to `counted.rs`;
- its place: `moves_from`, `held_by` and `names_revision`, taken out of
  `check::head` into one function that `check::head` calls too.

A refused move counts nothing, so its checks are judged as a new move
would judge them. Where a step cannot be read, the channel's checks are
unreadable with its words, and the rest of status answers.

An apply also reads the index and the claims on each artifact from the
version's store. Status asks no store
(`a-read-of-what-timber-holds-reaches-no-signer-and-no-target`), so it
leaves out those steps. They can refuse a move for what its artifacts
lack, and none of them says who made the move.

`Heads` keeps the head's envelope, its named revision and the promotion
before it, from the one read of the chain. `Channel` keeps its form.

*Not taken:* status calling `check::head` whole. It would read the
registry for each channel of each status.

### 11. The schedule is read by weir's cadence, the zone by a bundled list

`weir-cadence` is the family's one reader of five-field cron, and says
which field is wrong. timber-verify takes it at the revision that
`Cargo.lock` and `nix/git-crates.nix` hold already. It takes no runtime
and no network client, so `check-dependencies.sh` still holds.

The zone is looked up in jiff's bundled copy of the IANA database, by its
feature `tzdb-bundle-always`, and never in the machine's. So a host, a CI
job in a bare image and the page's module judge one file alike.
`Etc/Unknown`, which jiff answers for no zone, is refused.

One function in `policy/mod.rs` judges both keys, beside `followers_of`,
over the channel as resolved: a given channel's own binding counts, and so
does the one that an installation's words make. A line under a made
channel may name both keys, since they change nothing of how it moves. The
values are held to their form and then dropped: nothing reads them until
the policy's record carries them, so `DeclaredChannel` does not grow. A
channel pattern's table is read for `branches` alone, as today.

`timezone` with no `check_schedule` is held to its form and is otherwise
idle.

*Not taken:* croner called directly. It reads more than five-field cron,
with no switch to refuse the rest.

### 12. Tests stand in for sluice

Unit tests answer `sluice` by the stand-in of `profiles::run`. The binary
tier's landing group gives `sluice_program` a script that prints a
document, since a host's sluice may be older than `sluice check`. The
documents are those of sluice's own examples,
`crates/sluice/tests/docs/check/` on its main, one for each state of an
ask.

## Risks / Trade-offs

- [timber knows a CI job by GitHub Actions alone] → in another service
  `timber qualify` runs as on a host, and asks where that machine has a
  sluice that can submit.
- [`check_schedule` reads as if timber ran it] → the guide says beside the
  keys that they start nothing, and gives the line for a scheduler.
- [The bundled time zones age with timber's build] → a zone that is added
  later is refused by name until timber is built again.
- [The page's module grows by the time zone list] → the module's own check
  runs in the task that adds it, and its size before and after goes into
  that commit's message.
- [`--due` asks again each time for a check that ended with no signed
  result, by a time limit say] → sluice's answer shows its state, and the
  check stays missing in status.
- [sluice reads the tasks of the revision before it answers, which can
  take minutes on a cold checkout] → `timber qualify` waits for that
  answer and for no check.
- [`--due` before the channel promoted from holds a version answers absent
  and exits as absent] → a scheduler's log names the channel that is empty.
- [Status reads a channel's signed policies where its head is a person's
  move] → it reads them from the drive store's copy, only for a channel
  that requires a check and whose head is the version shown.

## Migration Plan

Nothing changes until someone runs `timber qualify` or writes a key. Each
host and each CI job of a repository needs this timber before its policy
names `check_schedule` or `timezone`. To go back, take the keys out and
stop the scheduler. Checks already asked for run to their end.
