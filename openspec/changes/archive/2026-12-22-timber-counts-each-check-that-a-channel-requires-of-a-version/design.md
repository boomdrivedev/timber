# Design

## Context

See proposal.md for the reason. What the approach rests on:

- `check.rs` holds the one check of a move. `Judging::read` finds the
  version, its tag's revision and its claims, and `Judging::judge_own`
  judges them. A person's ask, the record of a signed move, the policy's
  move and an apply each call it. An apply hands it the claims that the
  head's promotion counted.
- The landing seam answers `landed` and `verdicts_of`. The second gives
  the results of the combination that a merge tested, which a publish
  carries into provenance. sluice's landing reads them at
  `<combination>/<system>/<name>.json` under each
  `refs/sluice/runs/<signer>`.
- sluice writes a result of a check run at a landed revision in the same
  form and under the same refs, with the revision as the statement's
  `combination` (`sluice-runs-named-checks-at-a-landed-revision-when-asked`).
- timber's store for a drive writes a landed policy as a `v3.Declared`
  event, whose pinned schema names each kind of claim and has no `check`.
- Status binds each signer profile verify-only, so it can tell a signature
  and reaches no signer
  (`a-read-of-what-timber-holds-reaches-no-signer-and-no-target`).

## Goals / Non-Goals

**Goals:**

- One function decides whether a version meets a required check, for each
  move, each apply and status.
- A policy that names no check reads, judges, prints and serializes as it
  does today, and asks the landing nothing more.

**Non-Goals:**

- No event, table or schema of the drive store.
- No new source of results: they are read where a merge's are read today.
- No running of a check, and no display of one that runs.

## Decisions

### 1. `check` is a kind that a policy requires and no claim is of

`ClaimKind` gains `Check`, so each exhaustive match in the workspace has
to decide it. A signer's `kinds` never hold it, no predicate type reads
as it, and timber signs none. What meets it is a signed verdict, so its
signers are those the policy lets claim a verdict of that check, told by
`verify::tell` with `ClaimKind::Verdict` as a verdict in a provenance is.

`AskedOf` gains `Version`, asked of no artifact, and the policy file's
`asked_of` answers it for the kind. `AskedOf::asks` is false of it for
every artifact, so the loop over artifacts skips it with no special case.

The entry names a task by its project and its name, as a verdict's check
does, and timber compares it with a result's check exactly. A signed
result names tasks and never a tag, and a CI job or a follower has no
runner to ask which tasks a tag held at that revision. So a name that
starts with `#` is refused as the file is read, naming the table and the
name: read as a check, it would be missing for ever.

Alternative: a `verdict` entry with a key saying that it is of the
version. A timber that does not know the key would have to refuse it, and
a reader could not tell the two apart by kind. The accepted claim gives
the entry its own kind.

### 2. The landing gains `checks_at`

`Landing::checks_at(&Revision) -> SeamResult<Verdicts>` answers the
results recorded at the revision itself, in the type `verdicts_of`
answers. sluice's landing calls `records::verdicts` with the revision in
the combination's place, so the forms, the replay rule, the statement's
check and the copy as last fetched are the same code. The plain branch,
and sluice with no remote, answer an empty set.

Alternative: widen `verdicts_of` with the results at the revision. A
publish turns each of its verdicts into provenance and into the version's
link to its landing, so a slow check run before the publish would change
what a publish signs.

### 3. One module judges the checks

`crates/timber-core/src/checks.rs` holds it. Its input is the required
claims of the kind `check`, the revision, and the digests that the head's
promotion counted. Its answer is one standing for each requirement, in
the policy's order, and how the landing was read:

| standing | when |
|---|---|
| passed, by whom, on which envelope | a counted pass, or a pass that counts and no failure that counts |
| failed, by whom | a failure at the revision by a signer named for the check |
| missing, and an expired signer that passed it if there is one | otherwise |

The rules, in the order in which they are asked:

1. A pass whose envelope is among the counted digests holds, whatever
   else is recorded, and although its signer has expired. This is what
   makes a move keep the results that it names.
2. A failure by a signer named for the check fails it, on any system,
   whether or not that signer has expired. A stranger's failure would
   otherwise let anyone who can write a run ref hold a channel, so it
   changes nothing.
3. A pass by a named signer that has not expired meets it. The first in
   the landing's order is the one named, so two hosts name the same.

The landing is asked once for a version, and only where the channel's
policy requires a check.

### 4. The checks are judged before the artifacts

`Judging::judge_own` judges them first. Where one is not met it answers a
new `Count` that carries the version, its revision and every standing,
and reads no further claim. A refusal can so name each missing check, as
a person needs before they ask for them. What met them goes first among
the counted claims, and into the places of the channel's own requirements
that make the cause of the policy's move.

Alternative: the policy's order across checks and artifact claims. A
version that lacks a rebuild and two checks would name the rebuild, then
one check, then the other, at a new ask each time.

### 5. A copy of the landing proves no absence

Where the landing answers as last fetched, only rule 1 above can count.
Any other required check makes the judgement unreadable, naming the
landing with its words, for a person's ask, the policy's move and an
apply alike. A copy behind can lack the pass, which would refuse and
record a version that meets the check, and it can lack a failure, which
would move the channel. An apply of a version already moved to reads its
counted pass from the copy and goes on.

Status decides nothing, so it shows the standings with the time of the
fetch and the landing's words.

### 6. The refusal and the wait carry the same list

The seams gain one type for a check not met: its name, its signers, and
missing or failed with whom. `Why::ChecksWanting` holds the channel, the
version, the revision and that list. `Waits` gains the same list, left
out of its JSON where empty, and its `wanting` is the first of them.

The refusal's words give `timber test <component>@<version> --for
<channel>` where a check is missing. A failed one has no command: a
failure at the revision stands, and the next version starts with none
passed. The command is of a later unit, and the words are its accepted
form.

`Wants::answered` waits for a check on a publish and on reports, as it
does for a soak: each beta version lacks its slow checks at first, so
refusing would record a refusal at every publish. `on_requirements`
already judges newest first and moves to the first that counts, so a
channel that waits for checks alone needs no new move.

### 7. Status asks the same module, from the record

For each channel whose policy requires a check, status takes the newest
version that the bound channel's chain moved to, or for a channel bound
to none the newest that the component's record holds, and its revision
from that record, so it asks no store. It hands the head's counted digests
where the head is that version, so a status and an apply agree. The
answer is `ChannelStatus::checks`, its own answer, left out where the
policy requires no check.

### 8. The drive store refuses a policy that it cannot write whole

Before it compares a policy with the newest one held, timber's store for
a drive refuses one that requires a check with `Why::CheckNotKept`, which
names the channel, the component and the check. Its words say plainly
that timber's store cannot keep a required check yet, and to take the
entry out until a timber that can. They name no unit and no plan of ours,
and neither does the site, since a reader of either can look up none.
Writing the event without the entry would show a gate that asks less than
it does. The publish hands the answer on as its policy part, as it does
any other, so the versions are published, the exit is 1, and no refusal
of an act is recorded.

The refusal is the profile's, not the policy file's: `timber policy`,
a move and status read the entry today, and the later unit removes one
arm. The fake drive store takes such a policy, so the core's tests run.

### 9. Where an entry may be written

`[acceptance]`, `[layout]` and `[upstream]` are judged of files, and an
auto channel bound to no other takes each publish at once. A check in any
of them could never hold when it is asked, so each is unreadable, by the
rule that already covers a test on an installation and a soak.

## Risks / Trade-offs

- [An apply reads its move's results from the landing, so a host whose
  copy holds none and whose remote is gone answers unreadable.] → It
  hands the target nothing and says why. The unit that keeps each result
  in timber's store removes the dependence.
- [The policy's move asks the landing once for each version that it
  judges.] → It stops at the first version that counts, and asks nothing
  for a channel that requires no check.
- [`timber test` is named before it exists.] → No policy can name a check
  through a publish until the later units land.
- [A check that fails by chance costs its version the channel.] → The
  accepted decision takes that; the next version starts anew.
- [Another change that is not landed edits the same files of sluice's
  landing, to read a signed run that names its files.] → `checks_at` adds
  a caller of `records::verdicts` and changes nothing in it.

## Migration Plan

Nothing is migrated: no policy names a check. A timber without this change
reads a policy that names one as unreadable and says so. Taking the change
back leaves every store and chain as it is.
