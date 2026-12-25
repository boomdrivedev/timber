# Proposal

## Why

Timber's core writes GitHub's workflow file. `crates/timber-core/src/actions.rs`
holds the text of `.github/workflows/timber.yml`, GitHub's expressions, the
name of timber's action and the name of the GitHub release target, though
code outside a profile names no forge and no deploy target
(`the-core-names-no-outside-system@1db04bfcca10`). Timber takes GitHub where
it already makes a choice: an installation's `runs = { ci =
"github-actions" }` is what has timber write `timber.yml`
(`each-tool-takes-github-where-it-already-makes-a-choice@052924dfe31f`). So
the text belongs to a profile for that choice, and the core gives only what
the policy says of the installations.

## What Changes

- A GitHub profile of its own, in `crates/timber-command/src/profiles/workflow/github/`,
  writes the workflow's text. It holds the file's path, the CI service's
  name, timber's action and every GitHub expression.
- The core gives each installation that a CI service runs, with what runs it
  and the credentials its target names. It gives no text, no branch pattern,
  no commit of the action and no sign-in.
- A target says whether what runs an installation gives the installation's
  credentials itself. timber's `github_release` says so for
  `github-actions`, so the core no longer names that target or that service
  to part a job's own token from a key.
- `crates/timber-core/src/actions.rs` names no GitHub, and a test holds it.
- The file that `timber init actions` writes stays the same, byte for byte,
  and a test holds the whole text for each part of a policy that changes it.
  The command's words, its JSON, its exits, and what `timber check`,
  `timber init` and `timber apply` answer stay the same too.

Out of scope: `crates/timber-core/src/place.rs` says "GitHub" in the words of
two refusals, and in comments, as `setup.rs` and `apply.rs` do in comments.
Those words are an apply's, a check's and the setup's, and no part of the
workflow. They wait on a later change, which no plan holds yet
(`a-change-that-leaves-a-part-of-a-design-out-plans-that-part`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `actions-workflow`: the GitHub profile alone writes the workflow, the core
  gives the installations and what runs each one, and the file's bytes are
  held by a test.
- `seam-contracts`: a target says whether what runs an installation gives its
  credentials.
- `seam-fakes`: the fake target says so as a test sets it.
- `github-release-target`: the target says so for `github-actions` alone.

## Impact

- `crates/timber-seams/src/target.rs`: one operation more on `Target`, which
  each target, fake and test's stand-in answers.
- `crates/timber-core/src/`: `actions.rs`, and its callers `apply.rs`,
  `reading.rs`, `setup.rs` and `place.rs`.
- `crates/timber-command/src/`: the new profile; `commands/init.rs`,
  `commands/init/setup.rs`, `commands/check.rs`, `commands/check/release.rs`
  and `commands/check/workflows.rs`, which take the profile's names.
- `crates/timber-fakes`, `crates/timber-conformance`, and the tests and
  snapshots of the workflow, which move from the core to the profile.
- No setting, no dependency, no page of the site and no written workflow
  changes.
