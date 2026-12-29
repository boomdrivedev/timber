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
| `timber publish` with no revision | the command line | the newest merged commit published, and then the policy's moves |

## What Changes

- The policy file takes `[publish]` and `[ci.codebuild]`, and `codebuild`
  beside `github-actions` as a `ci`. `timber policy` shows what starts a
  publish. A repository without the lines publishes as it does today.
- `timber publish` with no revision takes the branch's newest merged commit,
  makes each version that is missing and then makes the policy's moves, also
  where nothing was to publish. A scheduler, a kind or a person runs this one
  command.
- `timber publish` and `timber apply` refuse where the policy names `codebuild`,
  since this timber starts no build in AWS. The computer doesn't do the work in
  the build's place.
- `timber init actions` writes no push and no deletion into `timber.yml` where
  the policy names something else than GitHub for a publish, and leaves out each
  installation that `codebuild` applies. `timber check` holds the file to that.

## Out of scope

Nothing here starts anything in AWS or asks it anything. Each of these is a part
of the accepted design that this change leaves out.

| Part | Claim | Where it is made |
|---|---|---|
| The release build: its start by `timber publish` and `timber apply`, the records that it leaves and their check, what timber does inside it, and which deploy tools it can run | `a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af`, point 3; `no-build-of-a-codebuild-pool-reaches-a-drives-store@d617226aa51a` | timber, a unit behind this one, which takes the place of the two refusals |
| The cloud offers a start of a publish at each merge, and of an apply for `codebuild`, by what the policy says | `a-publish-names-what-runs-it-as-an-apply-does@98645bf0c7af`, points 2 and 5 | boomdrive-cloud, a unit behind this one. The published `Declared` event has no property for what starts a publish. The cloud defines it, and timber then writes it |
| The kinds `timber/publish` and `timber/apply` | the same; `an-apply-runs-wherever-the-operator-binds-it@f44f09885208`, point 5 | Whoever ships timber's kinds for flume, behind the cloud's offer |
| The pool's template | `one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project@a3e3b420ec17` | boomdrive, the unit `one-template-makes-the-run-sign-and-release-projects` |

timber's own policy names no `[publish]`. The timber that its workflow installs
refuses a key that it does not know, so the line waits for a release that reads
it.

## Capabilities

### New Capabilities

- `release-binding`: what starts a repository's publish, as its policy names
  it, what `timber publish` does with no revision, and what a command does where
  a build in AWS is named.

### Modified Capabilities

- `policy-file`: `codebuild` as a `ci`, and a setup for GitHub alone.
- `seam-contracts`: the policy answers what starts a publish, for a revision
  and for the checkout.
- `seam-fakes`: the fake policy answers what a test sets of it.
- `conformance-suite`: the policy's group holds it.
- `command-line`: `timber publish` with and without a revision.
- `actions-workflow`: the triggers follow `[publish]`, and the installations are
  GitHub's own.
- `policy-check`: when a checkout needs `timber.yml`.

## Impact

- `timber-seams`, `timber-verify`, `timber-fakes` and `timber-conformance`: the
  policy's two new tables and their answer.
- `timber-core`: the act of a publish of a branch, and the installations of one
  CI service.
- `timber-command`: `publish`, `apply`, `policy`, `init actions` and `check`.
- The self-hosting guide and Claude Code's skill `setting-up-timber`.
- No new dependency, no change to what timber signs, and none to its store's
  events.
