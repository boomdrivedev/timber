# Design

## Context

A check reads each built artifact's output from its counted provenance
and asks a verdict of an output's task of that output's artifact
(`the-policy-names-the-artifacts-each-claim-is-asked-of`). It must fail
closed: an artifact that the check cannot place under a declared output
is asked every such verdict, and the output and the verdicts that count
for it come from one reading.

## Decisions

- **Told only where the provenances agree.** `made` reads every
  provenance of the artifact that counts and names a build. Where each
  reads and names one output, the artifact is told as it, with the
  digest of each such provenance. An unreadable body or two outputs tell
  none. The first provenance alone would let a second one, signed later,
  be ignored.
- **Fail closed.** An artifact is asked a verdict of task `T` where its
  output is one of `T`'s, where it is told as none, or where its output
  is not among the component's declared outputs: `told.is_none_or(|t|
  outputs.contains(&t.output) || !declared.contains(&t.output))`.
- **Per output.** Where any output of `T` has no artifact told as it,
  `T`'s verdict is asked of each built artifact. Per task, a version that
  holds one of `T`'s outputs hides the lack of the other.
- **One provenance gives the output and its verdicts.** For an artifact
  told as an output, `found` reads a verdict of an output's task only
  from the provenances that told it. Every other verdict, and every
  verdict of an artifact told as none, is found as before, carried in
  any provenance naming its build, since those artifacts are already
  asked every verdict.
- The declared outputs are the version's component's, from the policy at
  the landed head (`the-policy-is-read-from-a-landed-revision`,
  `a-policy-names-an-outputs-task-never-where-its-files-land`).

## Risks

- A policy that declares an output a task builds but whose artifact a
  version leaves out now asks that task's verdict of every artifact.
  sluice's and timber's policies declare only the two Linux archives,
  both of which each version holds.
