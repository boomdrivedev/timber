# timber's binary tests rerun only when what they read changes

## Why

A test task's key changes when a file that its tests build or read
changes, and for no other file. A task takes its inputs from its
project and from the projects that the project depends on, and no list
of paths is copied into several tasks
(`a-test-tasks-key-changes-only-with-what-its-tests-read`).
`timber-sorts-its-tests-into-tiers` keyed the unit and seam tiers so,
and left the binary tier's inputs as they were.

The command line's eight tasks that run its `end_to_end` program,
`cli:tools` and the seven live runs, each copy one list of paths: every
file of the five crates, their tests and the seam program's among them,
and `devenv.nix` and `devenv.lock`. `cli:tools` lists the
herdr plugin's documents by their path, which is another project's.
So a change to a test of the seam program or of another crate, or to
any line of the shell, such as the pinned Claude Code, runs main's
binary tier again.

## What Changes

- **One task that names what the program builds.** `cli:end-to-end`
  runs nothing and carries no tag. Its inputs are the crate's sources,
  its `tests` but the `profiles` program's own, the `sources` of each
  project `cli` depends on, and the workspace's manifest, lock and
  toolchain pin. `cli:tools` and each live task extend it, and add what
  their own tests read.
- **The programs' versions, not the shell's files.** `cli:tools` adds
  `.prototools`, which pins moon, and the store path of each program its
  tests run from the shell: git, npm, sluice, ssh-keygen, zot, the
  reference distribution and attic's three. Each live task adds its
  host's settings and the store paths of the programs it runs.
  `devenv.nix` names git, npm and ECR's credential helper by their store
  paths, as it names the others, for these keys alone.
- **The herdr plugin's documents through its project.** `cli` depends on
  `plugin-herdr` for development. The plugin's `documents` are its
  tests' documents, which `cli:tools` names, and its `sources` are none,
  since no unit or seam test of `cli` reads it.

## Capabilities

### Modified Capabilities

- `the-gate`: each task that runs `end_to_end` reruns only when what its
  tests build or read changes.

No clause changes. The checks are gate checks (core.25).

## Out of scope

- The type check and lint tasks keep their own inputs, as
  `timber-sorts-its-tests-into-tiers` left them.
- The other projects' tasks that run real programs, the plugins', the
  flake's and the root's checks, keep `devenv.nix` and `devenv.lock`
  among their inputs.
- sluice's and flume's binary tiers, which key on their whole shells
  too, are theirs to change (design 5).
- The tests' count and shape: `timbers-wrong-input-tests-become-tables`
  and `timbers-tests-prove-behaviours-not-sentences`.
