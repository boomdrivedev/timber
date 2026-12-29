# Proposal

## Why

A policy names what runs each installation's apply. Nothing names what runs a
publish. In a repository whose forge runs timber's workflow, the forge starts
the publish at each merge. Anywhere else, nothing says what does, and a team
that releases in its own AWS account can't write it down
(`a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af`,
`an-apply-runs-wherever-the-operator-binds-it@f44f09885208`,
`the-core-starts-nothing-after-an-offer-or-a-landing@7e077ff4fec6`).

```toml
# .config/timber.toml
[publish]
runs = { ci = "codebuild" }        # or { ci = "github-actions" }, { kind = "timber/publish" }, { schedule = "launchd" }

[ci.codebuild]
project = "acme-pool-release"
region = "us-west-2"

[signers.release]
kms = "arn:aws:kms:us-west-2:111122223333:key/0987dcba-21ba-43dc-65fe-0987654321ba"
public = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE…"
kinds = ["provenance", "link", "promotion", "report"]

[installations.shop.staging]
channel = "beta"
runs = { ci = "codebuild" }
```

## New names

| Name | Where | What it is |
|---|---|---|
| `[publish] runs` | the policy file | what starts a publish after a merge, in the form of an installation's `runs` |
| `ci = "codebuild"` | `[publish]` and an installation's `runs` | a build in the team's own AWS account |
| `[ci.codebuild]` | the policy file | the release project's name and its region, once for the repository |
| `public` | a `[signers.<name>]` with `kms` | the key's public half, in base64 as AWS gives it |
| `timber publish` with no revision | the command line | the newest merged commit published, and then the policy's moves |
| `timber job --codebuild` | the command line | the one command of a pool's release project |
| `timber-records/1` | the pool's bucket | the form of the records that a computer hands over and that a build leaves |
| door | the specs | the state machine that starts the release project, with names alone |

## What Changes

- The policy file takes `[publish]` and `[ci.codebuild]`, and `codebuild`
  beside `github-actions` as a `ci`. `timber policy` shows what starts a
  publish. A policy without them reads as it did.
- `timber publish` with no revision takes the branch's newest merged commit,
  makes each version that is missing and then makes the policy's moves, also
  where nothing was to publish. A scheduler, a kind or a person runs this one
  command.
- Where the policy names `codebuild`, `timber publish` and `timber apply` on a
  computer start the pool's release build, wait for it, check each record that
  it left and record it. The computer signs nothing and deploys nothing.
- `timber job --codebuild` is the release build's side. It reads the repository
  and its policy at the forge, and runs timber's own publish or apply on the
  records that it was handed. It never deploys by an old chain, and never runs
  a program of the repository.
- A signer that is a key in AWS's key service can carry its public half in the
  policy, so a computer with no right over the key can check what it signed
  (`verify-reads-a-key-service-signers-public-half-from-the-policy@9996167e8828`).
- A signed result that names another repository counts for nothing.
- `timber init actions` writes no push and no deletion into `timber.yml` where
  the policy names something else than GitHub for a publish, and `timber check`
  holds the file to that.

## Out of scope

Each of these is a part of the accepted design that this change leaves out.

| Part | Claim | Where it is made, and what it waits on |
|---|---|---|
| The cloud offers a start of a publish, for `codebuild` and for a kind, and offers a start of an apply for `codebuild` | `a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af`, points 2 and 5 | boomdrive-cloud. The plan holds no unit for it |
| The `Declared` event says what starts a publish, and the build's project | the same, point 2 | The published schema of timber's store, which has no such property and which the cloud defines. timber writes the property once the pinned set has it. The plan holds no unit for it |
| The kinds `timber/publish` and `timber/apply` | the same; `an-apply-runs-wherever-the-operator-binds-it@f44f09885208`, point 5 | Whoever ships timber's kinds for flume. The plan holds no unit for it |
| The pool's template: the door, the release project, the bucket, the keys and the image | `one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project@a3e3b420ec17` | boomdrive, the unit `one-template-makes-the-run-sign-and-release-projects` |
| The pool's checks and their signature | the same | sluice, the unit `sluice-runs-a-teams-checks-on-codebuild` |

Three more things stay as they are:

- timber's own policy names no `[publish]`. The timber that its workflow
  installs refuses a key that it does not know, so the line waits for a release
  that reads it.
- A person's move is not deployed by a release build where the policy pins a
  trust domain. The build has no copy of the account's ledger, as a job of
  GitHub has none.
- The channel of a deleted branch is closed by GitHub's workflow alone.

## Capabilities

### New Capabilities

- `release-binding`: what starts a repository's publish, as its policy names
  it, and what `timber publish` does with no revision.
- `release-start`: how a computer starts a release build in the team's AWS
  account, finds it again, and checks and records what it left.
- `release-build`: what timber does inside that build: what it reads for
  itself, what it refuses, how a deploy never goes back, and what it leaves.

### Modified Capabilities

- `policy-file`: `codebuild` as a `ci`, a setup for GitHub alone, and the
  public half of a key service's key.
- `seam-contracts`: the policy answers what starts a publish, for a revision
  and for the checkout.
- `seam-fakes`: the fake policy answers what a test sets of it.
- `conformance-suite`: the policy's group holds it.
- `command-line`: `timber publish` with and without a revision.
- `installation-apply`: which command starts a build.
- `key-service-signer`: a policy's public half, and the key's state beside it.
- `sluice-landing`: the repository that a signed result names.
- `actions-workflow`: the triggers follow `[publish]`.
- `policy-check`: `timber.yml`, and what a release build can deploy.

## Impact

- `timber-seams`, `timber-verify`, `timber-fakes` and `timber-conformance`: the
  policy's two new tables, a signer's public half and a result's repository.
- `timber-core`: the act of a publish of a branch, and a landing's policy
  recorded apart from its publish.
- `timber-command`: a new profile family `profiles/pool/`, the command `job`,
  and `publish`, `apply`, `policy`, `init actions` and `check`.
- New dependencies of `timber-command`: the AWS SDK's crates for Step
  Functions, S3, CodeBuild, Secrets Manager and ECR, beside the one for KMS.
- The guides and Claude Code's skill `setting-up-timber`.
- No change to what timber signs, and none to its store's events.
