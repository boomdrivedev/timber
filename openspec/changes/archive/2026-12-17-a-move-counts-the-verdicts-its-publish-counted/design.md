# Design

## Context

sluice 0.135.0's publish read both Linux verdicts of the pool's signer
`forge` from `refs/sluice/runs/forge`, each a Sigstore bundle. It
published the version with each archive's provenance by `main`. Its
follow to `beta` refused the x86 archive for want of the x86 task's
verdict.

The claims that bind this change:

- `every-publish-signs-a-link-to-its-landing@2ff4ee0a25e2`
- `a-publishs-link-is-a-claim-of-timbers-own-kind-until-the-catalogued-kinds-move@e482e40ef97b`
- `each-check-of-a-move-works-out-the-acceptance@d7ece47ac248`
- `a-claim-counts-only-through-a-signer-the-policy-names@09dbf36006f2`
- `timber-signs-in-a-ci-job-by-its-workflow-identity@35cbbb36cbfa`
- `a-bundle-is-verified-under-a-given-root-with-no-service@e2b1e1c9e6aa`
- `a-carried-act-counts-only-by-its-makers-own-signature@3ae4a3155196`
- `timber-signs-only-what-its-own-party-observed@291a3616c2e9`
- `the-policy-names-the-artifacts-each-claim-is-asked-of@16dcb406d0ae`,
  of which this change drafts a new version

## Goals / Non-Goals

**Goals:**

- Find which half fails, the publish or a move's check.
- A pool's verdict counts at a move as the publish counted it.
- `beta` takes a version of two archives whose verdicts are each of its
  own task.

**Non-Goals:**

- A new verifier, or sluice's verifier in timber.
- A second reader of sluice's records.
- Any file under `.github/workflows/`, and sluice's own policy file.

## Decisions

### 1. The publish holds; the check failed

A publish carries every verdict that names an output's build in that
output's provenance, each envelope byte for byte, and `as_written` gives
back the bundle sluice wrote. The link names each verdict by its
envelope's digest, and the same envelope is in the provenance. So the
store holds each verdict that the link names, as a claim on its
artifact, carried in its provenance. A verdict counts only so carried
(move-checks). Nothing of the publish changes.

The check failed twice. The workflow identity profile refused the
carried bundle, and the check asked each archive for the other archive's
task verdict.

### 2. The workflow identity verifies the bundle a verdict carries

The sluice reader carries a pool's record as its one signature's
material, `{"bundle": "<the record>"}`. The workflow identity profile
rebuilt a bundle from material it read as Sigstore's verification
material, and found none in that form.

Where a signature's material carries a bundle under `bundle`, the
profile reads that bundle as Sigstore's bundle, every byte as sluice
wrote it. It checks that the bundle's DSSE envelope holds the payload,
the payload type and the signature bytes that the verdict carries, and
refuses it otherwise. It then verifies the bundle as it verifies a
bundle of timber's own: under the given root, by the identity and the
issuer that the listing names, reaching no service. The key `bundle` is
defined once, in the workflow half, and the sluice reader writes under
it. The core reads none of the material.

Alternatives considered:

- **sluice's verifier at a named revision.** sluice gives its verifier
  only in its `sluice` crate, with tokio, the AWS SDK, octocrab, weir at
  another revision and sigstore 0.15.1.
  `timbers-verify-crate-takes-no-git-sqlite-runtime-network-or-cloud-sdk`
  keeps that crate out of timber-verify. boomdrive-design ruled on
  2026-12-17 that each tool calls sigstore-rust, which owns the
  verification, and timber's policy owns which identity counts.
- **A whole copy of sluice's `keyless.rs`.** It verifies under the roots
  that sluice's crates embed, not under the root the host binds.
  Refused.

### 3. A verdict of an output's task is asked of that output's artifact

A check tells each artifact's making from its counted provenance: a
provenance on the artifact that counts through a signer the claims each
version requires name for a provenance. The provenance that tells an
artifact built names the output it was packed from. The check keeps
that output beside the making.

The check reads the policy's build declarations at the landed head, as
it reads the claims each version requires there, and only where a
required verdict names a check and an artifact is told as an output.
For each output of the version's component, the declarations name its
task. A required verdict whose check is an output's task is asked of
the artifacts told as that output alone. Where no artifact is told as
that output, the verdict is asked of each built artifact, so a version
without the output's artifact is refused. Every other required claim is
asked as before.

A policy that asks no provenance tells no artifact's output, so each
built artifact is still asked every verdict: the stricter reading that
the claim keeps. sluice's and timber's `[acceptance]` asked no
provenance, so their notes were judged as built too. timber's
`[acceptance]` now requires `{ kind = "provenance", signers = ["main"] }`.

Alternatives considered:

- **The version as a whole.** The verdict counts where any built
  artifact carries it for its own build. One artifact's verdict then
  stands for another artifact.
- **A form in the policy file.** It writes a key into the file that the
  policy file's form does not hold.

### 4. The proof is sluice's own records

The tests read the two pool records of the combination that landed as
c04db597, byte for byte from `refs/sluice/runs/forge`, through the
landing's own reader. Each verifies as `forge`'s run on main at
c158d130. A publish of that landing over the fakes carries each whole in
its archive's provenance, its link names each, and `beta` takes the
version where the policy asks main's provenance. With no provenance
asked, the first archive lacks the other's verdict.

## Risks / Trade-offs

- The publisher's counted provenance decides which task's verdict an
  artifact is asked. A stolen publisher key could name another output.
  That key could already offer any bytes, and every verdict still
  counts only for the artifact's own build.
- sluice and timber each call sigstore-rust on a pool's bundle, at two
  versions, each under its own root and listing.
- sluice's versions stay refused until sluice's `[acceptance]` asks
  main's provenance.
