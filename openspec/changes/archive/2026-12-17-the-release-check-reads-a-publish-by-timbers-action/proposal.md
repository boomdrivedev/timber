# Proposal

## Why

Since timber main 0c0ebe4 (2026-12-18, the person's push past main's
ruleset), `.github/workflows/ci.yml`'s `publish` job is one step,
`boomdrivedev/timber-action@ac1f56638787cfcb935fb41984584ae95ca201f5`,
with the inputs `registry` and `drive`. That commit of timber's action
installs timber's fix build `timber-2cbefac`, checked by the SHA-256 of
each archive
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`,
points 4 and 5;
`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`).
The action checks out the repository, writes timber's bindings,
publishes `GITHUB_SHA`, and follows each version the publish names
(timber-action ac1f566, `action/src/run.ts`'s `runPush`).

`root:release` (`check-release.sh`) still asks for the job's old shape:
a line `-- publish "$GITHUB_SHA"` and a later line `-- follow
"$version"`. On the push's CI run, 50208930108, it failed with
`release: publish: runs no timber publish "$GITHUB_SHA"`, and
`root:release-cases` failed with it. So the fast job fails at each push
to main.

## What Changes

- The requirement "Main's publish job publishes and follows each
  landing" says the job publishes and follows by one step of timber's
  action. It runs on a landing alone, as before.
- A new requirement, "Main's publish job is one step of timber's
  action", holds that step: `boomdrivedev/timber-action@<ref>`, with the
  inputs `registry` and `drive`. The ref is a released tag of the
  action, or a commit by its full 40-hex hash, the form that a stuck
  release's fix build takes. Each other step is refused, by its name.
- A new requirement, "Main's publish job installs nothing by hand",
  holds that no step runs `curl`, `sha256sum` or `tar`, or installs Nix.
- `root:release` reads the job's steps for that shape. It reads nothing
  of what the action runs: which timber, or the lines that publish and
  follow.
- `root:release-cases` adds a publish by a released tag of the action,
  which passes. It adds four breaks, each of which fails in its words:
  a hand-written install, a short hash, no `drive`, and a step that
  installs Nix.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: main's publish job is one step of timber's action, at a
  released tag or a full commit hash.

## Impact

- `check-release.sh`, `check-release-cases.sh` and the spec `releases`.
- Nothing in `.github/workflows/` changes. Main's `ci.yml` at 0c0ebe4
  stands.
- Out of scope: sluice's own `check-release.sh`, which timber's is a
  copy of. sluice's main e2af45f80 moved its `publish` job to the same
  step of timber's action, and its check still reads the
  `-- publish "$GITHUB_SHA"` and `-- follow "$version"` lines. sluice's
  check takes this change in sluice's own repository.
