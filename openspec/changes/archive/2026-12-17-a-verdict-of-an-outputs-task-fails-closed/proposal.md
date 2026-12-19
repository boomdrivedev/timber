# Proposal

## Why

An adversarial review of
`the-policy-names-the-artifacts-each-claim-is-asked-of@14d1242893d5`
and of the check built for it found three ways a built artifact escapes
a verdict of an output's task:

- An artifact whose counted provenance names no output the policy
  declares, an unreadable body or an undeclared output, was asked no
  such verdict once another artifact was told as one of the task's
  outputs.
- The fallback worked per task. With outputs `X` and `Y` of task `T`,
  and `Z` of task `U`, a version without `Y`'s artifact passed, since
  `X`'s artifact was told as an output of `T`.
- The output came from the first counted provenance that names a build,
  and the verdict from any provenance on the artifact. Two provenances
  could each give one half.

boomdrive-design sent the code stage back on 2026-12-17 to fix all
three, and to amend the claim.

## What Changes

- A check tells an artifact's output only where each counted provenance
  of it that names a build names that one output. Provenances that name
  different outputs, or one whose body names none, tell none.
- A built artifact told as no output the policy declares is asked every
  verdict of an output's task.
- Where one output of a task has no artifact told as it, the task's
  verdict is asked of each built artifact.
- A verdict of an output's task counts for an artifact told as an
  output only carried in the provenances that told it.
- The self-hosting guide says the three.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `move-checks`: a verdict of an output's task is asked closed: of an
  artifact told as no declared output, per output, and from the
  provenances that told the output.

## Impact

- `crates/timber-core/src/check.rs` and its tests.
- `site/src/content/docs/guides/self-hosting.mdx`.
- A new version of `the-policy-names-the-artifacts-each-claim-is-asked-of`,
  amending 14d1242893d5, for the person to accept.

Out of scope: nothing in `.github/workflows/`. Ops moves ci.yml's fix
build to this landing's build afterwards, and waits on no later change.
