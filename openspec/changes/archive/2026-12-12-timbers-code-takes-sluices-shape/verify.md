# Verify

The verify stage of `timbers-code-takes-sluices-shape`, on
`change/timbers-code-takes-sluices-shape` at `41313b4f`, cut from
`bolt/timber-is-built-in-sluices-shape` at `8fd95c4b`.

Verdict: the checks pass and the work holds. The change is archived.

## The checks

`sluice exec bolt/timber-is-built-in-sluices-shape`, run once with no
command, exited 0. It ran the checks the worktree's own changes affect
since `8fd95c4` on the bolt: `root:format` alone, since the change
touches Markdown and OpenSpec files only.

```
▮▮▮▮ root:format (7692c213)
formatted 508 files (0 changed) in 1.21s
passed: 1 task
recorded 1 result under its key for 41313b4
```

## OpenSpec

- `openspec instructions apply --change timbers-code-takes-sluices-shape --json`
  gives the state `all_done`: each of the seven tasks, 1.1 to 3.1, is done.
- `openspec validate timbers-code-takes-sluices-shape --strict` gives
  "Change 'timbers-code-takes-sluices-shape' is valid".

## The spec against the tree

Each requirement of `scaffold`, and each of its scenarios, holds over
the tree at `41313b4f`.

| requirement | what the tree holds |
|---|---|
| The workspace has six crates | `cargo metadata --no-deps --offline` gives `timber-seams`, `timber-verify`, `timber-fakes`, `timber-core`, `timber-conformance` and `timber`, each from `crates/<its name>/Cargo.toml`, and no other. |
| Each crate is a moon project with a task for each check | `.moon/workspace.yml` lists `seams`, `verify`, `core`, `fakes`, `conformance` and `cli`, each at its crate's folder, and each crate's `moon.yml` declares `language: 'rust'`. `moon project` gives each `typecheck` and `lint` tagged `check-fast` and `check-static`, and `test` tagged `check-fast` (with `cargo-test`). `test` is the one in `.moon/tasks/rust.yml`; `cli` adds inputs to it and defines no other. `root:format` runs `treefmt --ci` over `/**/*`. |
| The crates' dependencies run one way | Normal dependencies on timber's crates: `timber-seams` none; `timber-verify` and `timber-fakes` the seams; `timber-core` the seams and the check; `timber-conformance` the seams, the core and the fakes; `timber` the seams, the check and the core. No crate takes `timber`. |
| Only tests take the fakes and the conformance suite | `timber-fakes` is a `dev` dependency alone of `timber-verify`, `timber-core` and `timber`; `timber-conformance` a `dev` dependency alone of `timber`. |
| CI builds the flake and runs the fast layer | `.github/workflows/ci.yml` runs `on: push: branches: [main]` and `pull_request:`. Its `build` job runs `nix build .#default --print-build-logs` and its `fast` job `devenv shell -- moon run ':#check-fast'`, each with `os: [ubuntu-latest, macos-latest]`. `.config/sluice.toml` requires `["#check-static"]` of `bolt/*` and of `main`, and no check of CI's. |

CI also has the jobs `conventional`, `version`, `binaries` and
`release`. The requirement does not forbid them, and the proposal leaves
`version`, `binaries` and `release` to `timber-is-versioned-by-timbers-publish`.

## The docs

- `README.md`'s row for `crates/` is the one task 2.1 gives, and "five
  crates" is nowhere in it. No other row changed.
- `CLAUDE.md`'s paragraph says six crates under `crates/`, the sixth the
  check of a drive's export, which the page runs as WebAssembly, with
  sluice's gate and flake. It keeps the claim's citation and the
  sentences on Rust and `devenv shell`. `git grep -e five -e 'release workflow' -- CLAUDE.md`
  prints nothing.

## The claim

`boom show the-scaffold-is-sluices-and-the-binary-names-its-revision`
gives `dad3c82d0e41` as proposed, amending the accepted `7ab4b3d4b850`,
with the provenance task 3.1 names: this place's apply stage and
session, design 3, and the person's ruling of 2026-12-03.

Against `7ab4b3d4b850`, the version's statement, sources, origin and
body are the same but the gate's bullet, which reads as task 3.1 gives
it: "The gate is sluice, on `main` and on the branches that merge into
it, with `check-static` required, as sluice's own gate requires it.
These branches live on GitHub."

`7ab4b3d4b850` names a cause, `beta-takes-each-landing-and-stable-waits-where-others-take-it@aafdb71b8de2`,
and `dad3c82d0e41` names none. A cause is "the claim whose change forced
this version" (`boom propose --help`): it belongs to the version, not
to the claim's words, and that claim's change did not force this one.
So the version keeps every word that task 3.1 asks it to keep.

The version stays proposed until the person accepts it in Boom.
