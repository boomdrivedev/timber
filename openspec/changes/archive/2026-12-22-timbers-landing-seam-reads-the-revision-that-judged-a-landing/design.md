# Design

## Context

See proposal.md for why. Today:

- `Sluice::landed_over` (`crates/timber/src/profiles/landing/sluice/mod.rs:331-357`)
  reads the branch's `log.jsonl` (`log.rs`), from
  `refs/sluice/state/<branch>` on the remote or the host's common
  directory, and answers yes only for a commit on a done landing's
  first-parent range `from..to`. `from` is outside that range, so the
  revision whose gate judged a bolt's opening landing, the landing after
  a push outside sluice, or a repository's opening landing, is never
  landed (`the-policy-is-read-from-a-landed-revision`, its three common cases).
- `open()` lists `refs/sluice/*`, fetches each branch's log and each
  signer's run records, and fetches `refs/heads/<branch>` only where the
  branch's log is listed. The copy mirrors them under
  `refs/timber/landing/sluice/`.
- `Landed` (`crates/timber-core/src/landed.rs`) is made only from the
  seam's yes, and every read at a revision takes one. `declared()`
  reads the declarations at `landed.revision()`.
- `publishing()` (`crates/timber-core/src/publish.rs:247`) runs landed,
  declared, root, policy, components, all at the landed revision. The
  layout policy is read there too (`publish.rs:603`).
- sluice's two writers of a landing commit, `landing_message` and
  `beside_message` (sluice `crates/sluice-core/src/text.rs`), both
  write `Sluice-Submission`, `Sluice-From` and `Sluice-Result`, and the
  first writes `Sluice-Tested`. Neither names the judging revision yet.
  The sluice unit `a-landing-commit-names-the-revision-whose-gate-judged-it`
  is not yet proposed.

The rules this rests on: `timber-reads-each-landing-from-its-landing-commit-alone@240c5c37578e`
(proposed by this stage, with `a-branchs-records-are-events-in-sluices-store@bd11b38b9043`
as its cause), `the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`,
`a-publish-records-its-landings-policy-after-its-root-and-before-its-components@379bced4f93b`,
`a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict@c52b8da997cc`,
`publish-refuses-a-revision-that-has-not-landed`,
`absent-refused-and-unreadable-are-three-answers` and
`timber-reads-sluice-and-moon-and-neither-knows-timber`. The statement's
C.5 sentence "a revision is landed when sluice's log for the branch
holds its landing" no longer holds; the proposed claim takes its place,
and nothing is written into the statement
(`new-design-goes-into-boom-not-blueprints`).

## Goals / Non-Goals

**Goals:**

- The sluice landing reads whether a branch landed a revision, and the
  revision whose gate judged it, from the landing commit and the
  branch's head alone.
- `Landed` carries the judging revision, and one value, `Judging`, is
  what a read at it takes, so the sibling units read acceptance and
  output settings there through the same value.
- The publish reads its declarations and its layout policy at the
  judging revision, and records the landing's own policy first.

**Non-Goals:**

- Which revision `timber check`, `timber verify`, `timber policy` and an
  apply read: the sibling units. Every reader of `declared()` other than
  the publish, and `notes::noted`, keeps reading where it reads now.
- Where verdicts come from: `refs/sluice/runs/<signer>`, unchanged.

## Decisions

### 1. A landing commit, read from the branch's history

A branch has landed a revision where the revision is on the first-parent
line of the branch's head, has two parents, and carries at least one
non-empty `Sluice-Submission` trailer by git's trailer rules. The
landing reads each with git:

- the commit: `rev-parse --verify --quiet <revision>^{commit}`;
- the line: `rev-list --first-parent <head>` holds the commit;
- the commit's parts, in one run: `log -1 --format=%P%x00%(trailers:key=Sluice-Submission,valueonly)%x00%(trailers:key=Sluice-Judged-At,valueonly) <commit>`.

The decision from those parts, given the head's read and the line's
answers, is a pure function in a module of its own under
`landing/sluice/`, so its cases are unit tests; the git reads are the
binary tier's, as every real git run is (`checkout.rs` answers no
trailer).

Alternatives: requiring every one of sluice's four trailers (a landing
beside writes no `Sluice-Tested`); requiring `Sluice-Judged-At` (no
landing of the sluice that timber pins writes it, so every landing would
read not landed); matching the first line `chore(land):` (a branch's
policy writes its own subject); reading sluice's store (a CI job holds
none, and the claim forbids it).

A landing commit of the branch a bolt was cut from is on the bolt's
first-parent line, and reads as landed on the bolt. sluice's log of the
bolt held no such landing. No act asks a bolt for such a revision but a
walk of its line, such as the first counted policy (`counted.rs:174`),
which then finds it landed where it was refused before. The proposed
claim lists the case under "Does not break it".

### 2. The branch's head, on the remote and in the copy

With a remote, `open()` keeps one listing and one fetch for both
operations: `ls-remote <remote> refs/sluice/runs/* refs/heads/<branch>`,
the branch's head only for landed. `read_by_the_landing` keeps
`refs/sluice/runs/` alone, so the remake of the `refs/sluice/` copy
deletes a `refs/timber/landing/sluice/state/<branch>` that an earlier
timber left, at the first read that reaches the remote. The head's copy
is `copy::of("refs/heads/<branch>")`, `refs/timber/landing/heads/<branch>`,
the name the branch landing keeps for the same remote ref, remade in the
same read. A branch the remote does not list has landed nothing, and its
copy is removed, as the branch landing does.

Where the remote does not answer, landed reads the head's copy and its
time (`Read::Kept`), and answers the remote's failure where the copy
holds no head. The branch landing's own `landed_as_fetched` reads the
same copy the same way; the one reading of a head's copy and its time
moves into `copy.rs`, and both profiles call it.

With no remote, the head is the repository's own `refs/heads/<branch>`,
and no file under the common directory is read. `log.rs` and the `STATE`
constant go.

### 3. The judging revision and its trailer, `Sluice-Judged-At`

sluice owns the trailer: it writes it, and timber reads it, as with
`Sluice-Tested`. Its key is `Sluice-Judged-At`, its value the judging
revision's full commit id. The sluice unit
`a-landing-commit-names-the-revision-whose-gate-judged-it` writes that
key; this change hands it the name, since that unit is not yet proposed.
Alternatives: `Sluice-Gate` (reads as a gate's name), `Sluice-Judged-By`
(a revision does not judge; its gate does).

For a landing commit, the values of `Sluice-Judged-At` are each resolved
to a commit:

- none: landed, no judging revision;
- all one commit, on `rev-list --first-parent <commit>^1`: landed, that
  commit as `judging`;
- a value the repository does not hold, a commit off that line, or two
  that differ: unreadable, naming the commit and the trailer, with words
  that say which (`absent-refused-and-unreadable-are-three-answers`).

A commit that is no landing commit is not landed, and its trailers are
not read for a judging revision. The branch landing reads no trailer.

### 4. The seam: `IsLanded` gains `judging`

`IsLanded { landed, judging: Option<Revision>, read }`, `judging`
serialized only where it is `Some`, and read back as `None` where the key
is absent (`#[serde(default, skip_serializing_if = "Option::is_none")]`).
A no carries `None`.

Alternative: a third operation, `judging_of(branch, revision)`. It would
list and fetch a second time, and its answer from the copy could
disagree with landed's. One answer, as `PolicyChannels` gives the
channels and the givens in one.

### 5. The core: `Landed` keeps it, and makes `Judging`

`Landed::check` keeps `judging` from the seam's yes. `Landed::judging()`
answers a `Judging`: the branch, the landed revision, the judging
revision (the landed revision itself where the landing named none), and
whether the landing named it. Only `Landed` makes one, so a read at a
revision the branch never landed takes a value that a landed revision
named (`landed-policy`: "A judging revision that a landed revision names
is read as landed").

`declared(seams, &Landed)` stays for every reader at a head. A new
`declared_judged(seams, &Judging)` answers the publish's declarations:
the `Declarations` read at the judging revision, or, where the landing
named it and the answer says the revision lacks the policy file, that it
declares no component. `policy_at` and `policy_channels_at` take either
value through one small trait, `At`, with `revision()` and `branch()`,
which `Landed` and `Judging` implement, so the sibling units read
`[acceptance]` and an installation's settings at a `Judging` with the
same helpers.

### 6. The policy seam says which file a revision lacks

`Declarations` gains `lacks: Option<String>`, serialized only where it is
`Some`. The policy file profile answers `Some(".config/timber.toml")`
where the revision holds no file (`declarations.rs:149-151`), and
`None` otherwise; `Declarations::one_component()` stays `None`, and the
fakes script it through `declares_at_revision`. The core reads the name
from the answer, so it still names no policy file (`landed-policy`:
"The core names no policy file").

Alternative: answer absent for a revision with no file. That would turn
the one-component rule of a revision read under its own policy into an
absence, and an absence is no answer that "declares no component" can
stand in for (`a-publish-records-its-landings-policy-after-its-root-and-before-its-components`,
point 4).

### 7. The publish's order and answer

`publishing()` runs: landed; root; the landing's own policy; the
declarations at the judging revision; each component.

- `carry::root` no longer takes `&Declarations`. It takes the `Judging`
  and reads `declared_judged` only where a carry runs, and hands that
  answer back, which the publish then uses without a second ask. A
  carry whose declarations cannot be read refuses the publish whole, as
  today, before the policy is read; a judging revision that declares no
  component carries no version.
- `Publish` gains `declarations: SeamResult<DeclaredAt>`, after
  `policy`. `DeclaredAt` holds the revision, whether the landing named
  it, and either the component names or the file the revision lacks.
  Where it is not `Ok` with components, `components` is empty. A
  component the ask names that the declarations lack is that
  component's absent answer, naming the component and the judging
  revision.
- A refused declarations answer is recorded as a refusal of the act
  `publish` through `refused::recorded`, naming the branch and the
  revision; an unreadable one records nothing.
- `derive`, `touched` and every history read keep the landed revision.
  The layout policy (`Run::layout_policy`) is read at the `Judging`.
  Each claim keeps naming the landed revision
  (`every-claim-names-its-revision-and-its-build`).
- The JSON's `declarations` is `answer_json` of `DeclaredAt`:
  `{"revision", "named", "components": [...]}` or
  `{"revision", "named", "lacks": ".config/timber.toml"}`.
- The text prints, after the policy's line: `declarations at <rev>,
  whose gate judged <landed>` where the landing named it; `<rev> holds
  no <file>: no component declared`; or `declarations:` with the
  answer's words beneath, as the policy's failure prints. It prints no
  line for declarations read at a landed revision its landing named none
  for, so a publish of such a landing prints as today.
- The exit (`commands/publish.rs:75`) is the worst of the components',
  the policy's and the declarations' answers.

### 8. Notes derived again read the publish's declarations

`notes::noted` reads `declared_judged(seams, &at.judging())`, so
`timber rebuild` and `timber status` derive a version's commits under
the declarations its publish read. `record.rs` keeps listing components
at the head.

### 9. The fakes, the suite and the scratch landings

- `FakeLanding` keeps `BTreeMap<Branch, BTreeMap<Revision, Option<Revision>>>`;
  `land` names none, and `land_judged(branch, revision, judging)` names
  one. Its copy keeps them.
- `LandingRig` gains `judged(&self) -> Result<(Revision, Revision),
  &'static str>`: a new landed revision and the judging revision its
  landing names, or the rig's reason where its landing names none, whose
  scenario is not applicable with that reason. The fakes' rig and `SluiceRig` name one; the branch
  rigs name none.
- The publish group gains three scenarios over `FakeWorld`, below its
  marker.
- `scratch/recorder.rs`'s `land` writes each entry as sluice does: an
  entry commit off the line, and a landing commit with the revision
  before it and the entry's head as parents, carrying sluice's trailers
  and `Sluice-Judged-At: <the push's base>`. It moves the branch, and
  pushes it where a remote is bound, only where `done`. Its log and
  `write_state` go once no test reads them.

## Risks / Trade-offs

- [sluice writes another key] → The key is named here and in the
  proposal's out of scope, for the planner to hand to the sluice unit.
  Once timber's shell pins a sluice that writes it, `a_real_landing`
  asserts the judging revision, a check that this change cannot run.
- [A sluice repository with no `.config/timber.toml` publishes nothing
  once sluice writes the trailer, where it published the one component
  before] → The accepted claims say so: such a judging revision declares
  no component. A landing that names none keeps the one-component rule.
- [The pinned sluice writes no `Sluice-Judged-At`] → Its landings read
  landed with no judging revision, and publish under their own revision,
  which the claim's "Does not break it" lists, so the gate keeps working
  through the switch.
- [A bolt's walk finds `main`'s landing commits landed] → Decision 1; it
  is listed in the claim, and no act publishes such a revision on a bolt.
- [`rev-list --first-parent <head>` per landed call] → It is one run per
  call, as the range read was; history size bounds it.
- [Verdicts rest on `refs/sluice/runs/<signer>`, which a later sluice
  unit moves into its store for the host's own runs] → Out of scope; the
  proposal names it. That unit waits until this change is in a timber
  version the set takes.

## Migration Plan

Nothing to move. The first read that reaches the remote deletes the
copy's `refs/timber/landing/sluice/state/*`. sluice's `refs/sluice/state/`
on a remote stays until sluice stops writing it, and this timber reads
none of it. A timber older than this change reads landings from that log
alone, so sluice's bolt `sluice-keeps-a-branchs-records-in-its-store`
waits until this change is in a timber version the set takes. Rollback
is a revert, which works only while sluice still pushes the log.
