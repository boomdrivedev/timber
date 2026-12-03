# Design

## 1. Which program holds a test

A test's program follows what it touches
(`logic-is-tested-as-units-and-few-tests-run-the-binary`):

| Program | Holds | Task, tag |
|---|---|---|
| the library's and binaries' own | unit tests of the crate's logic | `<crate>:test`, `check-fast` |
| `tests/profiles` (cli), `tests/core`, `tests/suite` | the seam suites and the core's tests, in process | `<crate>:test`, `check-fast` |
| `tests/end_to_end` (cli) | each test that runs the binary, git, moon, sluice, OpenSSH, npm, cargo, Nix or a registry it starts | `cli:tools`, `check-tools` |
| `tests/end_to_end`, module `live` | each run against a person's or a vendor's service | one task each, by hand |

The command line's `kms_signer`, `projections` and the npm group's
scenarios with no npm reach no process: the KMS stand-in is the SDK's
HTTP client in process, and the npm projection finds no npm on an empty
`PATH`. They are the seam program's. Every other file of its `tests`
folder runs a process, so it joins `end_to_end`.

The live runs join `end_to_end` too, since each starts a process or
reaches a service, and a crate's `tests` folder builds one program
beside `end_to_end`. Each live task filters `end_to_end` to its module,
`live::<name>::`, and `cli:tools` skips `live::`. Each live task keeps
its own target folder (root:targets), so each by-hand run builds the
whole program; a by-hand run is rare and the gate never makes one.

## 2. Process state in one program

The tools layer's files had programs of their own because some set a
variable of the process. In one program:

- The registry store's credential-helper test sets `DOCKER_CONFIG` and
  puts a folder ahead of `PATH`, under its own lock, and puts both back.
  No other module reads `DOCKER_CONFIG` with a credential the test's
  configuration changes, and every tool on `PATH` stays found.
- The Cachix proof sets its settings in `live`, which runs alone.
- The npm group's scenarios with no npm set the working directory. They
  are in `profiles`, whose other tests read no relative path.
- The scratch home seals `HOME` and the XDG folders for the whole
  process at its first use, as it did in `end_to_end` before. The tools
  tests that do not use it, the Nix cache proof's among them, name every
  setting their tools read.

## 3. The tiers by tag

The unit and seam tiers of a crate are one task, `test`, tagged
`check-fast`, since one program can hold both, and the binary tier is
`cli:tools`, tagged `check-tools`, as sluice's tools are. The claim
`a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`
says each tier is a moon task of its own with its own tag. This change
departs from that for the unit and seam tiers alone: one program holds
both (`logic-is-tested-as-units-and-few-tests-run-the-binary`), and every
gate that runs one runs the other, so no policy tells them apart.

## 4. The test task, stated once

`.moon/tasks/rust.yml` is inherited by each project of the language
`rust`. Its `test` runs `cargo test` from the crate's folder, which tests
that crate alone, in cargo's `target`. Its inputs:

- `@group(sources)`: the crate's `src`, `build.rs`, `build` and
  `Cargo.toml`.
- `@group(tests)`: `tests/**/*` without `tests/end_to_end/**/*`.
- `project://^?group=sources`: the `sources` of each project in its
  `dependsOn`. moon accepts a `project://` input of a dependency alone.
- `/Cargo.toml`, `/Cargo.lock` and `/rust-toolchain.toml`. moon adds
  the toolchain's version and its own configuration.

A crate's `sources` holds its binaries too. A dependent builds none of
them, but moon applies a negated glob to every group of a task, so a
`sources` without them leaves the crate's own binaries out of its own
key. A change to `timber-conformance`'s `coverage` thus runs `cli:test`
again, the one cost of this.

`cli`'s bindings reader's tests read `nix/tests/files`. `cli` depends on
`nix` for development, and `nix`'s `sources` names those files, so no
moon file lists another project's paths. `devenv.nix` and `devenv.lock`
leave the test tasks' keys: no unit or seam test reads them, and moon
hashes the toolchain's version itself.

## 5. root:targets and inherited tasks

`check-targets.sh` read only each project's `moon.yml`, and found a
build by `-p <package>`. An inherited `test` names no package. The
check now gives each project the tasks of `.moon/tasks/<language>.yml`,
a task of the same name in its `moon.yml` setting what it sets over
them, and finds a cargo build that names no package from the folder of
the package with a binary that it builds. flume's copy of the check
reads no inherited task; flume states no task once for each language.
The two take one text again when flume does.
