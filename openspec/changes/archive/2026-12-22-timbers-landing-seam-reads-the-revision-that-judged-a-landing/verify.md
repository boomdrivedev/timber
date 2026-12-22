# Verify

The verify stage's report on
`change/timbers-landing-seam-reads-the-revision-that-judged-a-landing`
at `084353bd9`, against the bolt
`bolt/a-landing-is-published-accepted-and-applied-under-its-judging-revision`
at `e6edd1cd9`, which the head holds. The work holds, and the change is
ready to archive.

## The checks

`sluice exec bolt/a-landing-is-published-accepted-and-applied-under-its-judging-revision`,
run once, with no command, outside the devenv shell: **passed**, 29
tasks, in 2m 40s:

- `root:changes`, `root:commits`, `root:format`, `root:lint-biome`,
  `root:specs`
- `cli:lint`, `cli:typecheck`, `cli:test`
- `core:lint`, `core:typecheck`, `core:test`
- `seams:lint`, `seams:typecheck`, `seams:test`
- `fakes:lint`, `fakes:typecheck`, `fakes:test`
- `conformance:lint`, `conformance:typecheck`, `conformance:test`,
  `conformance:coverage`
- `verify:lint`, `verify:typecheck`, `verify:test`, `verify:module`
- `nix:typecheck`
- `site:toolchain`, `site:install`, `site:build`, `site:test`

It runs no `end_to_end` program: that tier is run by hand, and this stage
did not run it. Tasks 2.2 to 2.7, 3.2 and 7.2 name their own runs of it
and are ticked. Below, "binary tier" marks a scenario whose test this
stage read against the spec and the code and did not run.

## OpenSpec

- `openspec instructions apply --change timbers-landing-seam-reads-the-revision-that-judged-a-landing --json`:
  state `all_done`, 25 of 25 tasks done.
- `openspec validate timbers-landing-seam-reads-the-revision-that-judged-a-landing --strict`:
  the change is valid.
- Each MODIFIED and REMOVED requirement is in `openspec/specs/`, each
  ADDED one is not, and each MODIFIED one keeps every scenario it had.

## The requirements and the work

### sluice-landing

Every scenario here is binary tier, in `landing_sluice.rs`. The decision
from a commit's parts is also `sluice/commit.rs`'s, whose eight unit
tests ran.

- **A revision is landed when it is a landing commit on the branch's
  line.** `landed_over` asks the first-parent line of the branch's head,
  then two parents and a `Sluice-Submission` that is not empty. One test
  for each of the six scenarios.
- **A landed commit names the revision whose gate judged it.**
  `Sluice-Judged-At` is read by git's trailer rules and resolved against
  the line from the commit's first parent. One test for each of the five
  scenarios.
- **A judging revision off the commit's line is unreadable.**
  `Commit::read` names the commit, the trailer and each revision, and
  says which case it is. One test for each of the three scenarios. A
  ref's name in the trailer names no commit.
- **No record that sluice keeps of the branch is read.** `log.rs` is
  gone. The listing names `refs/sluice/runs/*` and the branch's head
  alone, and the remake of the copy deletes a state ref. One test for
  each of the three scenarios.
- **The branch and the run records are read on the remote, and from the
  copy where it does not answer.** `as_fetched` answers landed from the
  head's copy and verdicts-of from the oldest record. The landing group's
  scenario "a landing read as last fetched" and
  `a_branch_on_one_host_is_read_from_its_own_branch` hold it.

### branch-landing

- **The branch landing names no judging revision.** Each answer of
  `PlainBranch` gives none. Binary tier:
  `a_commit_that_carries_sluices_trailer_names_no_judging_revision`.
- **The branch's landing group passes, and S13 against it.** Both rigs
  answer the reason their landing names none, and both tests expect the
  scenario not applicable with it. Binary tier.

### seam-contracts and seam-fakes

- **Landed names the revision whose gate judged the landing.**
  `IsLanded::judging`, left out of the JSON where it is none. Two unit
  tests, one for each scenario, ran.
- **The declarations name the policy file a revision lacks.**
  `Declarations::lacks`, from the policy file profile's own constant.
  `a_revision_with_no_file_answers_the_givens_alone` and
  `a_revision_with_a_file_names_no_file_it_lacks` ran.
- **The fake landing names the judging revision a test scripts.**
  `land_judged`, and three unit tests, one for each scenario, ran.

### conformance-suite

- **The landing group holds a landing to its judging revision.** The
  scenario ran over the fake landing, and over the fake that names none,
  not applicable with its reason. Over sluice it is binary tier.
- **The publish group reads the declarations at the judging revision.**
  Its three scenarios ran in `the_core_publishes_over_the_fakes`.
- **Verify's answers over the fakes.**
  `the_policy_read_at_the_landed_revision` asserts that the landing names
  none. It ran in `the_core_verifies_over_the_fakes`.

### landed-policy

- **A judging revision that a landed revision names is read as landed.**
  Only `Landed::judging` makes a `Judging`. The tests of a bolt's opening
  landing and of a landing that names none ran.
- **A publish's declarations are read at the judging revision.** The
  tests of an output that a landing adds, with the next landing's
  version, of the second entry of one push, and of the notes derived
  again by a rebuild ran.
- **A judging revision with no policy file declares no component.**
  `declared_judged` answers it only where the landing named the revision.
  Both scenarios' tests ran.
- **Nothing is read at a revision the branch has not landed.**
  `Landed::check` comes before every read, the judging revision's among
  them.
- **A repository that declares no component is one component.** Three
  unit tests in `declared.rs` ran.

### publishing

- **A publish reads its declarations after its policy.** `publishing`
  runs landed, root, policy, declarations, components, and takes a
  carry's declarations where it read them. Both scenarios' tests ran, and
  the carry's counts one ask.
- **A publish answers its declarations.** `Publish::declarations` and its
  JSON and text. The snapshots of the four scenarios ran.
- **A publish's exit counts its declarations.** `exit` takes the worst of
  the three. A refusal is recorded once, naming the branch and the
  revision, and an unreadable answer records none. The tests ran.
- **A publish reads its root before anything is built.** `carry::root`
  reads the declarations only where a carry runs, which each root test
  asserts.
- **A publish records the policy its landing declares.** The policy is
  read at the landed revision, whatever its judging revision declares.
  The added scenario's test ran.
- **The index carries the publisher's layout policy.** It is read at the
  `Judging`, and the claim names the landed revision. Tests of a line
  that the landing adds and of one the judging revision holds ran.

### host-bindings

- **The given landing is sluice where the repository is set up for it.**
  `sluices_file_in_the_head_commit_binds_sluice` ran, and what sluice's
  landing then reads is `sluice-landing`'s.
- **A laptop with nothing written publishes and moves no channel.** The
  laptop's tests are binary tier. sluice's landing commits there name no
  judging revision, so verify reads the policy at the version's own
  revision, as the scenario's words allow.

## What stands outside this change

- The sluice that timber's shell pins writes no `Sluice-Judged-At`, so a
  real landing names none and is published under its own revision, as the
  proposal says. `a_real_landing` asserts a judging revision once the pin
  moves.
- `timber-reads-each-landing-from-its-landing-commit-alone` waits on a
  person's acceptance in Boom, as the tasks' follow-up says.
