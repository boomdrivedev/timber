# Design

## Context

sluice runs the tasks a branch's policy requires, by moon tag, of the
projects a candidate affects, and lands a candidate that affects none
with nothing run. timber's policy requires `#check-fast` and
`#check-tools` of `bolt/*` and `main`. Every check is a moon task of its
project, one task per check (`one-task-per-check`).

## Decisions

### 1. `check-static` is the tasks named format, lint and typecheck

The tag goes on each task whose check is a format, a lint or a type
check, and on no other:

| Project | Tasks |
|---|---|
| `root` | `format` (treefmt), `lint-shellcheck`, `lint-actionlint`, `lint-biome` |
| `seams`, `core`, `fakes`, `conformance`, `cli` | `typecheck` (`cargo check`), `lint` (`cargo clippy`) |
| `nix` | `lint` (statix), `typecheck` (`nix/check.sh typecheck`) |

`cargo check` and `cargo clippy` type-check and lint; they write
metadata and build no binary, so they are the crates' typecheck and lint
and no cargo build. `nix:typecheck` evaluates every package and module
offline and read-only against a dummy store, so it is the flake
evaluation that builds nothing, which the ruling keeps. sluice's own
place tags the same kinds of task, `nix:typecheck` among them.

Not tagged: the tests, `conformance:coverage`, `nix:test`, `site:build`,
the plugins' `validate`, `manifest` and hook tests, `root:marketplace`,
`root:specs`, `root:changes`, `root:toolchain`, `site:toolchain` and the
root's other script checks. Each is a test, a build or a check of
another kind. sluice's own place leaves its plugins' `validate`,
`root:marketplace`, `root:specs` and `root:changes` out too, so the
kits agree.

### 2. The layer's tag stays beside `check-static`

Each tagged task keeps `check-fast`, so `moon run ':#check-fast'` still
runs every fast check by hand, and nothing that a person or an agent
runs by a layer changes.

### 3. Every branch requires `#check-static` alone

`bolt/*` and `main` each require `["#check-static"]`. Their signer,
trust, parallelism, batching, `flaky`, timeout and remote stay. So a
change to `site/` alone runs `root:format` and `root:lint-biome`, the
static tasks whose inputs hold its files, and no build of the site.

## Risks

- A bolt's gate and a landing on main no longer prove timber's
  behaviour, nor its profiles against real tools. The proof is an
  agent's run of the layers by hand before its merge. That is the
  user's ruling.
- `root:toolchain` no longer runs in a gate, so a host whose tools are
  not the tree's pins is found when a person or an agent runs
  `check-fast`, not at a landing.
