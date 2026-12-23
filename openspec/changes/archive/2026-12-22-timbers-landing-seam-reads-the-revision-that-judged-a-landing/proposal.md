# Proposal

## Why

sluice judges a candidate by the gate of its branch's current revision,
so a landing that adds an output and its task is judged by a gate that
does not require the task. The person ruled that a landing is published
under the policy of the revision whose gate judged it
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`), but timber's
sluice landing answers only whether sluice's log holds a revision, and
sluice is about to stop pushing that log
(`a-branchs-records-are-events-in-sluices-store@bd11b38b9043`).

## What Changes

- **The landing commit alone.** The sluice landing answers that a branch
  landed a revision where the revision is a landing commit on the
  first-parent line of the branch's head: two parents, and sluice's
  `Sluice-Submission` trailer
  (`timber-reads-each-landing-from-its-landing-commit-alone@240c5c37578e`,
  proposed). It reads the branch's head, from the remote into the host's
  copy, as the branch landing does.
- **No state ref.** It never lists, fetches or keeps
  `refs/sluice/state/<branch>` or the host's `log.jsonl`. Its copy
  `refs/timber/landing/sluice/state/<branch>` is deleted at the next
  fetch. `log.rs` goes.
- **The judging revision.** Landed answers, beside yes, the revision
  that the landing commit's `Sluice-Judged-At` trailer names, where it is
  on the commit's first-parent line, and none where the commit names
  none. A trailer that names a revision off that line, or two that
  differ, is unreadable. The branch landing names none.
- **`Landed` carries it.** The core's `Landed` keeps the judging
  revision, and only it makes a `Judging`, the one value a read at the
  judging revision takes.
- **The publish.** It checks the landing, reads the root, hands the
  drive store the policy of the landing's own revision, then reads the
  declarations and the layout policy at the judging revision
  (`a-publish-records-its-landings-policy-after-its-root-and-before-its-components@379bced4f93b`).
  A carry alone reads the declarations before the policy. A judging
  revision that holds no policy file declares no component: the publish
  publishes none and exits 0. One whose declarations cannot be read
  publishes none, and its answer sets the exit.
- **The answer.** A publish's answer and text name the declarations'
  answer after the policy and before the components.
- **Notes again.** A version's notes, derived again by `timber rebuild`
  and `timber status`, read the declarations its publish read.
- **The fakes and the suite.** The fake landing names a judging revision
  a test scripts, and the landing group holds each landing to it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sluice-landing`: landed from the landing commit alone; the judging
  revision from its trailer; the copy holds the branch's head and no
  state.
- `branch-landing`: the branch landing names no judging revision, and
  its landing group says so.
- `seam-contracts`: the landing's contract answers the judging revision.
- `seam-fakes`: the fake landing names a scripted judging revision.
- `conformance-suite`: the landing group's judging revision, and verify's
  scenario of the revision it reads the policy at.
- `landed-policy`: a judging revision that a landed commit names is
  readable; the publish's declarations are read there; one with no
  policy file declares no component.
- `publishing`: the order root, policy, declarations; the declarations'
  answer and the exit; the layout policy at the judging revision.
- `host-bindings`: the given sluice landing reads landing commits; the
  laptop's verify reads the policy at the judging revision.

## Out of scope

- sluice writing `Sluice-Judged-At`: the sluice unit
  `a-landing-commit-names-the-revision-whose-gate-judged-it`, on the bolt
  `each-landing-names-the-revision-whose-gate-judged-it`, writes it under
  that key. Until timber's shell pins such a sluice, a real landing names
  none, and is published under its own revision.
- `timber check` and `timber verify` reading the claims each version
  requires at the judging revision:
  `timbers-checks-read-acceptance-at-the-judging-revision`, after this
  change.
- An apply reading each setting that names an output at the judging
  revision: `timbers-apply-reads-output-settings-at-the-judging-revision`,
  after this change.
- Verdicts still come from `refs/sluice/runs/<signer>`. sluice moving its
  host's signed runs into its store is a later unit of its bolt
  `sluice-keeps-a-branchs-records-in-its-store`, which waits until this
  change is in a timber version the set takes.

## Impact

- `crates/timber-seams/src/landing.rs` (`IsLanded`),
  `crates/timber-seams/src/declarations.rs` (`Declarations`).
- `crates/timber/src/profiles/landing/`: `sluice/mod.rs`, `sluice/log.rs`
  removed, a reader of the landing commit, `branch/mod.rs`, `copy.rs`.
- `crates/timber/src/profiles/policy/file/declarations.rs`.
- `crates/timber-core/src/`: `landed.rs`, `declared.rs`, `publish.rs`,
  `carry.rs`, `notes.rs`; `crates/timber/src/commands/publish.rs`.
- `crates/timber-fakes/src/landing.rs`, `crates/timber-conformance/`.
- `crates/timber/tests/end_to_end/`: `scratch/recorder.rs`,
  `landing_sluice.rs`.
- `site/src/content/docs/guides/integrations/landings.mdx`.
