# Proposal

## Why

timber's code takes sluice's shape: sluice's five crates and a sixth,
the check of a drive's export, each a moon project, with sluice's gate
and flake. The tree has that shape, but no spec holds it: which crates
the workspace has, that each is a moon project with a task for each
check, which way their dependencies run, and what CI runs. `README.md`
and `CLAUDE.md` still say five crates, and `CLAUDE.md` names a release
workflow. The claim says the gate requires the fast layer, but the
gate, as sluice's, requires `check-static` alone, by the person's
ruling of 2026-12-03.

Source: `the-scaffold-is-sluices-and-the-binary-names-its-revision@7ab4b3d4b850`.

## What Changes

- **A spec holds timber's scaffold.** The new capability `scaffold`
  says that the workspace has six crates, each under `crates/`: the
  seams, the check of a drive's export, the core, the fakes, the
  conformance suite and the command line. Each is a moon project with
  the language `rust`, a `typecheck` and a `lint` task in the static
  layer, and the `test` it inherits in the fast layer. Their normal
  dependencies on each other run one way, from the command line down to
  the seams. Only the conformance suite takes the fakes but for its
  tests, and no crate takes the conformance suite but for its tests. CI
  builds the flake's package and runs the fast layer
  in the devenv shell, on Linux and on macOS, for each push to `main`
  and each pull request, and gates nothing.
- **The docs say six crates.** `README.md`'s row for `crates/` names
  the six. `CLAUDE.md`'s paragraph on the code's shape names six crates
  with sluice's gate and flake, and no release workflow.
- **The claim's words on the gate follow the gate.** A new version of
  `the-scaffold-is-sluices-and-the-binary-names-its-revision` is
  proposed to Boom. Its gate bullet says that the gate requires
  `check-static`, as sluice's own gate does, in place of the fast layer.
- No crate's code changes, and no task, gate or workflow changes.

Out of scope, each waiting on another change:

- timber names no version in its tree and makes no release of its own:
  the change `timber-is-versioned-by-timbers-publish`, on
  `bolt/timber-is-released-by-its-own-publish`. It removes CI's
  `version`, `binaries` and `release` jobs, the `README.md` rows of
  `set-version.sh` and `release-commit.sh`, and the spec
  `release-version`. This change edits none of them.
- timber publishes each version with its own publish, and its own GitHub
  release follows its `stable`
  (`timbers-own-github-release-follows-its-stable`): the later change on
  `bolt/timber-is-released-by-its-own-publish`, which the planner
  orders.
- `headwater:check` in each tool's merge gate, which the design of how a
  release is gated proposes: no change yet, and no claim of timber's
  requires it.
- What the claim says and the tree already holds in other specs: the
  binary names its revision and its build (`command-line`, "The binary
  names its revision and its build"), `timber status` says which version
  a revision became (`host-record`, "Which version a revision became"),
  the gate requires `check-static` alone (`the-gate`), and the sixth
  crate takes no git, SQLite, runtime, network or cloud SDK
  (`verify-module`).

## Capabilities

### New Capabilities

- `scaffold`: the shape timber's code takes from sluice. The six crates
  of the workspace, each a moon project with a task for each check, the
  one way their dependencies run, and CI's public build of the flake and
  run of the fast layer.

### Modified Capabilities

None.

## Impact

- Docs: `README.md`'s row for `crates/`, and `CLAUDE.md`'s paragraph on
  the code's shape.
- Boom: a proposed version of
  `the-scaffold-is-sluices-and-the-binary-names-its-revision`, which
  stays proposed until the person accepts it.
- No crate, moon file, flake, workflow or gate changes. Each scenario of
  `scaffold` holds over the tree as it is.
