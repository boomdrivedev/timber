# timber sorts its tests into tiers

## Why

On 2026-12-03 the person accepted the narrative `how-the-tools-are-tested`
and its claims (entry 2908). A test's tier is what it touches: unit, seam,
binary or live. Each Rust crate holds its binary tests in one test
program named `end_to_end`, and builds its other integration tests into
one other program (`logic-is-tested-as-units-and-few-tests-run-the-binary`).
A bolt's gate runs the unit and seam tiers, and main's gate adds the
binary tier for each candidate it lands
(`a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`).
A test task's key changes when a file that its tests build or read
changes, and for no other file; each kit states its test tasks one time
for each language, and no project's file lists the paths of another
project by hand (`a-test-tasks-key-changes-only-with-what-its-tests-read`).

timber's tree breaks each of the three. Its command line's `tests`
folder builds 24 test programs. Its fast layer runs the tests that start
the binary and git beside the unit tests, and every bolt's gate requires
the tools layer. Each crate's `test` task lists the folders of the
crates it builds on by hand, beside `devenv.nix` and `devenv.lock`,
which no test reads.

## What Changes

- **Two test programs for the command line.** `crates/timber/tests`
  builds `profiles`, the profiles' seam suites over in-process stand-ins,
  and `end_to_end`, every test that runs the binary or a real tool, with
  the live runs under its module `live`. `end_to_end` compiles to
  nothing without the `tools` feature. The helpers only `end_to_end`
  uses move under it. The npm projection's rig is shared, and its group
  splits: the scenarios with no npm are the seam program's, and the pack
  scenarios with npm are the binary tier's.
- **The gates by tier.** A bolt's gate requires `#check-fast`, the unit
  and seam tiers with format, lint and the other fast checks. Main's
  gate requires `#check-fast` and `#check-tools`, the binary tier.
  `cli:tools` runs `end_to_end`, skipping `live`. Each live task runs its
  own module of `end_to_end`, by hand.
- **One test task for each Rust project, stated once.**
  `.moon/tasks/rust.yml` gives each Rust project its `test`: `cargo
  test` from the crate's folder, its inputs the crate's sources and
  tests outside `tests/end_to_end`, the sources of each project it
  depends on (`project://^`), and the workspace's manifest, lock and
  toolchain pin. The crates' own `test` tasks go. `cli` depends on the
  `nix` project for development, whose `sources` are the bindings files
  the reader's tests read.
- **The targets check reads inherited tasks.** `root:targets` gives each
  project the tasks of its language's inherited file, and finds a cargo
  build that names no package from the folder of the package it builds.

## Capabilities

### Modified Capabilities

- `tools-layer`: main's gate alone requires the layer, which is each
  crate's `end_to_end` program.
- `the-gate`: each crate's tests build into two programs; each Rust
  project's unit and seam task reruns only when what its tests read
  changes; `root:targets` reads inherited tasks.

No clause changes. The checks are gate checks (core.25).

## Out of scope

- The library's own unit tests that start git, a shell or a listener
  stay in `cli:test` until `timbers-unit-tests-touch-nothing-real`
  moves them to fakes or to `end_to_end`.
- The binary tier's task inputs stay as they are until
  `timbers-binary-tests-rerun-only-when-what-they-read-changes`.
- The tests' count and shape: `timbers-wrong-input-tests-become-tables`
  and `timbers-tests-prove-behaviours-not-sentences`.
- The type check and lint tasks keep their own inputs.
