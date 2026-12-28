# Proposal

## Why

sluice 0.135.0 is the first version published through the pool. Its
publish counted both Linux verdicts of `forge` and published them. Its
follow to `beta` then refused:

```
the policy (bound) refused: no verdict of cli:dist-x86_64-linux counts under the policy, which lets forge make it
the artifact sha256:a122c5f8… lacks verdict of cli:dist-x86_64-linux: no claim attached counts for it
```

timber's own next publish meets the same refusal. Two parts of a move's
check fail, and the publish does not:

- The publish carries each verdict whole, as sluice wrote it, in the
  provenance of the archive whose build the verdict names. The link
  names each verdict by the digest that finds it there.
- A move's check gives each carried verdict to the signer profiles. The
  workflow identity profile read a signature's material only as
  Sigstore's verification material. The sluice reader carries a pool's
  bundle whole under `bundle`, so verify refused it.
- With the verdict counted, the check still asked each built archive for
  every required verdict. Each archive carries only the verdict of its
  own task, so the x86 archive lacked the aarch64 task's verdict. No
  version with two such archives could pass.

boomdrive-design ruled on 2026-12-17: the workflow identity profile
verifies the carried bundle, and a required verdict of an output's task
is asked of that output's artifact alone.

## What Changes

- The workflow identity profile verifies a signature that carries its
  bundle whole by that bundle, every byte as sluice wrote it, under the
  given root and by the policy's listing. It refuses a bundle whose
  envelope is not the one the signature signs.
- A move's check reads each artifact's output from its counted
  provenance. A required verdict whose check is the task that the
  policy's build declarations name for an output is asked of that
  output's artifact alone. Where no artifact is told as that output, the
  verdict is asked of each built artifact.
- timber's own `[acceptance]` requires main's provenance of every
  artifact, which tells each archive's output and the notes rendered.
  `root:release` holds it.
- Tests read sluice 0.135.0's own two pool records, byte for byte, and
  `beta` takes the version.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workflow-identity-signer`: verify tells a bundle that a signature
  carries whole.
- `move-checks`: a verdict of an output's task is asked of that output's
  artifact alone.
- `releases`: timber's acceptance requires main's provenance.

## Impact

- `crates/timber-verify/src/profiles/signer/workflow.rs`,
  `crates/timber-core/src/check.rs`, the sluice landing's tests and
  fixtures, `.config/timber.toml`, `check-release.sh` and its cases, and
  the site's signers and policy guides.
- Out of scope: `.github/workflows/`. Ops moves `ci.yml`'s fix build to
  this landing's build afterwards.
- Out of scope: sluice's own `.config/timber.toml`. Its `[acceptance]`
  asks no provenance, so a check tells none of its archives' outputs
  and judges its notes as built. Its versions pass once sluice's
  `[acceptance]` requires `{ kind = "provenance", signers = ["main"] }`,
  a change of sluice's.
