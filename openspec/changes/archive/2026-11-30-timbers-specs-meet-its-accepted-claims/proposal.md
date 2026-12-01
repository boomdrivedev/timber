# Proposal

## Why

On 2026-11-30 the person took each recommendation of timber's cases
where a rule or record and the code disagree, and accepted the claims in
entry 2515 (the narrative `timbers-delivery@d233a887c8f0`). Nine of the
fixes changed code alone. Four change behaviour that a spec states, so
the code cannot change until the specs do. This change amends those
specs and builds the four fixes, each with a test that fails before it.

## What Changes

- **A-1, a listing that no bound signer profile reads.** The signer seam
  gains a third operation, `reads`: whether a listing is of the
  profile's form. Before it tells any envelope, the core asks it of each
  listing that the policy gives. A listing that no bound signer profile
  reads is unreadable, naming the signer and its listing, and nothing is
  told (`a-listed-signer-that-cannot-be-read-is-unreadable`).
  **BREAKING** for a signer profile outside this repository, which must
  now answer `reads`.
- **B-1, the push after a landing asks `left` too.** `timber push
  [revision]` writes the cache entry of each build identity that a
  passing verdict of the landing names and that the run in its own
  checkout left. It answers each other passing build identity absent,
  naming the checkout (`a-host-pushes-only-the-cache-entries-of-its-own-tasks`).
  On a sluice host, the push after a landing runs in the candidate's
  place, from sluice's `[tests] release` command, which sluice runs
  there after the landing. That keeps the scenario "A landing on one
  host replays on another". **BREAKING**: a push run in a checkout whose
  run left nothing writes nothing.
- **C-1, the policy seam answers the repository's declarations.** The
  policy seam gains `declarations`: the components, the outputs and each
  output's build task, the version rule and the projections at a landed
  revision. The policy file profile alone reads them from the file. The
  core takes them from the policy's answer, and hands each output's task
  to the build seam with the output, so `ensure` and `report` take the
  task. The moon build reads no policy file
  (`the-policy-seam-answers-the-repositorys-declarations`,
  `the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).
  **BREAKING** for a policy or build profile outside this repository.
- **F-6, the binary names its revision and its build alone.** `timber
  --version` prints `timber revision <revision>, built by <build>`, with
  no version. CI's build job and binaries job hold the binary to that
  line (`timbers-binary-names-its-revision-and-its-build`,
  `timbers-own-github-release-tags-a-release-commit`,
  `the-scaffold-is-sluices-and-the-binary-names-its-revision`).
  **BREAKING** for a reader of the old line.

Out of scope:

- The other nine fixes of 2026-11-30, which a fix place made with no
  spec change.
- The build seam's read that `a-publish-with-verdicts-asks-the-build-seam-for-nothing`
  adds. That decision waits on a change of its own. When it is built, it
  takes each output's task from the policy's answer, as this change
  hands it.
- A refusal by the policy file of a `[signers.<name>]` verifier key that
  no bound profile reads. The core's answer covers that listing, and the
  policy profile does not know which signer profiles a host binds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `seam-contracts`: the signer seam's `reads`, and the core's unreadable
  answer for a listing that no bound profile reads; the policy seam's
  `declarations`; the build seam's `ensure` and `report` given each
  output's task; and the true list of every seam's operations.
- `host-key-signer`: the host key profile reads a listing that names an
  SSH key type.
- `key-service-signer`: the key-service profile reads a listing that is
  a KMS key ARN.
- `policy-file`: the policy file profile answers the declarations.
- `landed-policy`: the core takes the declarations from the policy seam
  at a landed revision, and reads no policy file.
- `moon-build`: the moon build runs the task that it is handed for each
  output, and reads no policy file.
- `seam-fakes`: the fake policy answers the declarations that a test
  sets, and the fake signer reads every listing but those that a test
  names.
- `cache-push`: the push after a landing writes only what both the
  landing's passing verdicts and the checkout's own run name, and on a
  sluice host it runs from the candidate's place.
- `command-line`: `timber push` asks the build what its checkout left;
  `timber verify` answers unreadable for a listing that no bound signer
  profile reads; `timber --version` names the revision and the build
  alone.
- `release-version`: CI's build job and binaries job hold the binary to
  its revision and no version.

## Impact

- `crates/timber-seams`: the `Signer`, `Policy` and `Build` traits; new
  types for the declarations, the version rule and an output with its
  task.
- `crates/timber-core`: `declared.rs` moves into the policy file profile;
  every reader of `Declared::read` asks the policy seam; `tell` asks
  `reads`; `push` asks `left`.
- `crates/timber-fakes`: the fake policy, signer and build.
- `crates/timber-conformance`: the policy, signer and build groups, the
  worlds and fixtures that wrote declarations as a policy file.
- `crates/timber`: the policy file, moon, host key and KMS profiles;
  `commands/push.rs`; `lib.rs`'s version line; the end-to-end and tools
  tests.
- `.github/workflows/ci.yml` and `check-release.sh`.
- The site's pages on builds, how timber works and self-hosting.
