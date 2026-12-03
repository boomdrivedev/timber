# Design

## 1. What the program builds, stated once

Every task that runs `tests/end_to_end` builds the same program and the
binary its tests run. `cli:end-to-end` holds those inputs, and each of
those tasks extends it; moon appends an extending task's inputs to
those it extends:

- `@group(sources)`: the crate's `src`, its build script, `build` and
  `Cargo.toml` (`.moon/tasks/rust.yml`).
- `tests/**/*` without `tests/profiles/**/*`: `end_to_end` loads
  `fixtures`, `kms`, `npm` and `ports` beside its own folder, and never
  the `profiles` program's.
- `project://^?group=sources`: the `sources` of each project in `cli`'s
  `dependsOn`, as `test` takes them.
- `/Cargo.toml`, `/Cargo.lock` and `/rust-toolchain.toml`. moon hashes
  the toolchain's version itself.

The task runs nothing and carries no tag, so no gate asks for it.
`root:targets` reads each project's `moon.yml` as written: the task
names no command, so it builds nothing, and each task that extends it
names its own command and target folder.

The flake's `sources`, the bindings files that `cli`'s unit tests read,
come with `project://^`, though no test of `end_to_end` reads them.
Naming each crate in its place would make a crate added to `dependsOn`
a crate missing from the key, which skips a test whose answer changed.
A change to the bindings files running the binary tier again is the one
cost.

## 2. The programs' versions, by their store paths

A binary test's answer changes with the programs it runs. The shell's
files pin them, but hold much else: a line of `devenv.nix` for the
pinned Claude Code, an MCP server or a hook changes no program the
tests run. Each program's store path changes with its build, and with
nothing else, so the key names that path, a variable the shell sets,
which moon hashes by its value:

| Program | Pinned by | In the key as |
|---|---|---|
| moon, and the shell's cargo | `.prototools` | `/.prototools`, and moon's toolchain version |
| git, npm | `devenv.lock` | `$TIMBER_TOOLS_GIT`, `$TIMBER_TOOLS_NPM` |
| sluice, zot | `devenv.nix` | `$TIMBER_TOOLS_SLUICE`, `$TIMBER_TOOLS_ZOT` |
| ssh-keygen, the reference distribution, attic's three | `devenv.lock` | `$TIMBER_TOOLS_SSH_KEYGEN`, `$TIMBER_TOOLS_DISTRIBUTION`, `$TIMBER_TOOLS_ATTIC`, `$TIMBER_TOOLS_ATTICD`, `$TIMBER_TOOLS_ATTICADM` |

The tests and the timber they run find git and npm on `PATH`, the
shell's own, so `devenv.nix` sets `TIMBER_TOOLS_GIT` and
`TIMBER_TOOLS_NPM` for the key alone, and `TIMBER_TOOLS_ECR_HELPER` for
the ECR check's. The host's Nix, clan and Docker configuration are the
host's own: no file of the tree pins them, and no key names them.

A store path is the same on one host for each place and for the merge
queue, so a place replays the binary tier that main's gate ran
(`a-places-checks-share-the-hosts-caches-with-the-merge-queue`).

The path not taken: `devenv.nix` and `devenv.lock` as files, which run
the tier again at every line of the shell; or a file of pins apart
from `devenv.nix`, which still changes at every bump of nixpkgs, whether
or not git or npm changed, and moves sluice's and zot's pins out of
the file that builds them.

## 3. The herdr plugin's documents

herdr_documents compares the documents the plugin's tests render with
the binary's. moon takes a `project://` input of a dependency alone, so
`cli` depends on `plugin-herdr` for development, and the plugin names
its documents as the group `documents`, which `cli:tools` takes. Each
Rust project's `test` takes the group `sources` of every project it
depends on, and moon refuses a dependency without the group, so the
plugin's `sources` are none: no unit or seam test of `cli` reads it.

## 4. The live tasks

Each live task extends `cli:end-to-end` and adds its host's settings,
as before, and the store path of each program of the tree it runs: the
fleet's and the GitHub release's git, the GitHub release's gh, Dash0's
CLI, cachix, and ECR's credential helper. It no longer takes the binary
tier's programs or the herdr plugin's documents, which its module never
reaches.

## 5. The family

sluice's `tools` and flume's `tools` list their crates' folders whole,
beside `devenv.nix` and `devenv.lock`, as timber's did. The same two
moves apply to each: one task that names what its `end_to_end` builds,
and each program's store path in place of the shell's files. They are
those tools' changes to make, and the orchestrator is told.
