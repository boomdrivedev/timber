# Design

## Context

The claims this change rests on:

- `each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`: the two
  license files, each manifest's `MIT OR Apache-2.0`, the README's
  license section.
- `each-tools-copyright-line-names-madswan-llc@f5f6a713e4c7`: the line
  `Copyright (c) <year> MadSwan LLC` in `LICENSE-MIT`, with the year of
  the repository's first commit, 2026-10-22's `629f79d7`.
- `a-contribution-comes-in-with-a-dco-sign-off@5e27eb48c1c2`:
  `CONTRIBUTING.md`.
- `a-tools-dependencies-leave-its-license-free@76620f367e51` and
  `the-gates-use-cargo-deny-ast-grep-and-gitleaks@d190027a7162`: the
  gate reads each dependency's license with cargo-deny.
- `one-task-per-check`, `tools-at-their-pinned-versions` and
  `each-tracked-file-has-a-formatter`: where the check runs, which
  cargo-deny it runs and the license files' place in treefmt.

The gate requires `check-static` alone, and the static checks are the
tree's format, lint and typecheck tasks (`the-gate`). The root holds
one task per linter, each named for its linter: `lint-shellcheck`,
`lint-actionlint` and `lint-biome`.

## Goals / Non-Goals

**Goals:**

- The tree and every manifest say MIT OR Apache-2.0, and its copyright
  line names MadSwan LLC.
- Each branch's gate fails a crate of timber's build that has no license
  or only a license that would bind timber's.

**Non-Goals:**

- The licenses of the site's packages, which build pages and are not in
  timber's binary or its module.
- The licenses of the flake's inputs, each tool's own, whose gate reads
  its own dependencies.
- Signing off the commits of timber's own sessions: the sign-off is for
  a contribution from outside MadSwan LLC, as boom's CONTRIBUTING.md has
  it.

## Decisions

1. **One root task, `lint-cargo-deny`, reads the whole workspace's
   crates.** boom adds cargo-deny to each crate's `lint` after clippy;
   flume gives it a root task of its own. timber's crates' `lint` runs
   clippy alone, one command, and six crates would run six reads of one
   graph, so timber takes flume's form. The root's `Cargo.toml`,
   `Cargo.lock` and `deny.toml` are what the check reads, and the
   root's linters are each a task named for the linter, so the task is
   `root:lint-cargo-deny`. Its inputs are the root's files and each
   crate's manifest, so a candidate that changes one runs it.

2. **cargo fetches a crate its cache lacks.** The task runs `cargo deny
   --locked`, with no `--offline`, as flume's does: on a cold cache an
   `--offline` read refuses, and `--locked` keeps it from writing
   `Cargo.lock`. Its read of every target takes crates that no build on
   the host takes, such as Windows' crates and the WebAssembly module's.

3. **The list is flume's, less CC0-1.0, with one exception.** timber's
   graph holds BSL-1.0, by `xxhash-rust`, which `git-cliff-core` takes
   through `cacache`, as flume's graph holds it; it holds no crate under
   CC0-1.0, and cargo-deny warns of a license on the list that no crate
   carries. `option-ext`, which `sigstore-trust-root` takes through
   `directories` and `dirs-sys`, is under MPL-2.0, in the binary and in
   the module. The copyleft of MPL-2.0 holds for the files of that crate
   alone and never binds the license of a binary that links it, which
   the version of `a-tools-dependencies-leave-its-license-free` this
   change proposes, `@ae171ea337fc`, says. `deny.toml` allows MPL-2.0
   for `option-ext` alone, by an exception, so a change that takes
   another crate under MPL-2.0 names it there. MPL-2.0 on the list for
   every crate is the path not taken: it would let a new MPL-2.0 crate
   in unseen.

4. **LiveStore's crates are clarified as boom and flume clarify them.**
   At the revision `Cargo.lock` names, the one boom's lock names,
   `afterthought/livestore-contrib`'s crates name no license, and the
   repository's `LICENSE` is Apache-2.0.

5. **The cases prove the list against crates off it.** Each scenario is
   one that a task proves (`openspec/config.yaml`), so
   `root:lint-cargo-deny-cases` (`check-licenses-cases.sh`, flume's
   script) runs cargo-deny, with the tree's `deny.toml`, over scratch
   workspaces whose crate takes a path crate under MIT, under MIT OR
   GPL-3.0, under GPL-3.0, with no license, under LGPL-2.1 by a feature
   alone, under AGPL-3.0 for another platform alone, and under MPL-2.0
   named `option-ext` and named otherwise. It needs no network.

6. **`root:toolchain` holds `cargo deny` to its pin.** cargo finds a
   subcommand in `CARGO_HOME`'s `bin` before `PATH`, so a host's own
   `cargo-deny` there would stand in for the shell's. devenv.nix asserts
   nixpkgs' build to be 0.20.2, and `check-toolchain.sh` reads that pin
   and asks `cargo deny --version`, as it asks openspec.

## Risks / Trade-offs

- A dependency that a new version adds under a license off the list
  fails the gate of the change that takes it in. That is the check's
  point: the change adds the license to the list, with its reason, or
  drops the crate.
- A clarification holds while LiveStore's `LICENSE` is there:
  cargo-deny 0.20.2 compares no hash.
- The exception for `option-ext` rests on a version of the invariant
  that waits on the person. Where the person rejects it, timber's
  build takes `option-ext` through Sigstore's crates all the same, and
  the gate's list is the person's to settle.
