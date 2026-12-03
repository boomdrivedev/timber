# Tasks

## 1. The programs

- [x] 1.1 Move `kms_signer.rs` and `projections.rs` into `crates/timber/tests/profiles/`, a program whose `main.rs` loads the shared helpers `fixtures`, `kms`, `npm` and `ports` once each (design 1). Check: `cargo test -p timber` runs `profiles` and no other program of `tests` but an empty `end_to_end`.
- [x] 1.2 Move every other test file of `crates/timber/tests` into `end_to_end`, the live runs under its module `live`, and `scratch` and `registry`, which only it uses, under it; gate the program with `#![cfg(feature = "tools")]` (design 1, 2). Check: `cargo clippy -p timber --all-targets --all-features -- -D warnings` passes, and `cargo test -p timber --features tools --no-run` builds `profiles` and `end_to_end` alone.
- [x] 1.3 Make the npm projection's rig a shared module that takes whether its projection reaches npm, its group's scenarios with no npm in `profiles` and its pack scenarios in `end_to_end` (design 1). Check: `profiles` runs `the_projection_group_over_npm_but_its_pack`; `cli:tools` runs the two pack tests.
- [x] 1.4 Say in each moved file's comment the tier it is in, and point the comments that named a moved file at its new path. Check: `git grep 'fast layer' crates/timber/tests/end_to_end` finds nothing.

## 2. The tasks

- [x] 2.1 Add `.moon/tasks/rust.yml`, inherited by the language `rust`, with the groups `sources` and `tests` and the task `test` (design 4); remove each crate's own `test`. Check: `moon task <project>:test --json` gives each Rust project's inputs as design 4 lists them, and `moon hash` of `cli:test`'s run names no file under `tests/end_to_end`, no `devenv.nix` and the four files of `nix/tests/files`.
- [x] 2.2 Make `nix` a development dependency of `cli`, its `sources` the bindings files. Check: `moon task cli:test --json` gives the project input `nix` with the group `sources`.
- [x] 2.3 Run `end_to_end` in `cli:tools`, skipping `live::`, with the herdr plugin's documents among its inputs, and each live task on its own module of `end_to_end`. Check: `sluice exec main -- moon run cli:tools`; `moon task cli:kms --json` gives the filter `live::kms_account::`.
- [x] 2.4 Check the key's scenarios: after a run of every `test`, a change under `crates/timber/tests/end_to_end` alone, `devenv.nix` alone and `nix/tests/files` alone. Check: `moon run seams:test fakes:test core:test conformance:test cli:test` replays the tasks the spec's scenarios name, and runs the others.

## 3. The gate

- [x] 3.1 Require `#check-fast` alone on `bolt/*` in `.config/sluice.toml`; `main` keeps `#check-fast` and `#check-tools`. Check: `sluice exec main` with the change committed passes.
- [x] 3.2 Make `check-targets.sh` read each project's inherited tasks and find a build that names no package (design 5), with four cases in `check-targets-cases.sh`, and `/.moon/tasks/**/*` among `root:targets`'s inputs. Check: `moon run root:targets root:targets-cases`; `root:targets` finds 12 tasks, `cli:test` and `conformance:test` among them.
- [x] 3.3 Describe the tiers in `.moon/workspace.yml`, `CLAUDE.md`'s layers and the `tools` feature's comment. Check: read them.

## 4. The specs

- [x] 4.1 Modify `tools-layer` and `the-gate` as the delta specs say. Check: `openspec validate timber-sorts-its-tests-into-tiers --strict` and `moon run root:changes`.
