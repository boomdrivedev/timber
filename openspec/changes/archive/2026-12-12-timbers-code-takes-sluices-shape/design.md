# Design

## Context

The tree already takes the shape that
`the-scaffold-is-sluices-and-the-binary-names-its-revision@7ab4b3d4b850`
decides (proposal.md, Why). Read on `bolt/timber-is-built-in-sluices-shape`
at `8fd95c4b`:

- `Cargo.toml`'s `[workspace] members` are the six crates, and
  `.moon/workspace.yml` lists each as a project: `seams`, `verify`,
  `core`, `fakes`, `conformance` and `cli`. Each crate's `moon.yml`
  declares `language: 'rust'` and gives `typecheck` and `lint`, tagged
  `check-fast` and `check-static`. `.moon/tasks/rust.yml` gives each
  Rust project `test`, tagged `check-fast` and `cargo-test`.
- `cargo metadata` gives these normal dependencies on timber's crates:
  `timber-seams` none; `timber-verify` and `timber-fakes` the seams;
  `timber-core` the seams and `timber-verify`; `timber-conformance` the
  seams, the core and the fakes; `timber` the seams, `timber-verify` and
  the core. The fakes are a dev-dependency of `timber-verify`,
  `timber-core` and `timber`, and the conformance suite one of `timber`.
- `.config/sluice.toml` requires `#check-static` of `bolt/*` and of
  `main`, each on `origin`, as sluice's own `.config/sluice.toml` does.
- `.github/workflows/ci.yml` runs on pushes to `main` and on pull
  requests. Its `build` job runs `nix build .#default`, and its `fast`
  job runs `devenv shell -- moon run ':#check-fast'`, each on
  `ubuntu-latest` and `macos-latest`.
- `flake.nix` gives sluice's outputs for timber: `packages`, with
  `timber-verify-wasm` beside the default, and `darwinModules` and
  `nixosModules`.

The change `timber-is-versioned-by-timbers-publish`, on another bolt,
edits `ci.yml`'s release jobs, `README.md`'s rows of `set-version.sh` and
`release-commit.sh`, and retires `release-version`. It leaves the `build`
and `fast` jobs and the `crates/` row as they are.

## Goals / Non-Goals

**Goals:**

- A spec that holds the scaffold, so a later change that moves a crate,
  a project or CI's layer changes that spec with it.
- `README.md` and `CLAUDE.md` say what the tree holds.
- The claim's words on the gate say what the gate requires.

**Non-Goals:**

- A check in a layer that holds the scaffold.
- Any change to a crate, a moon file, the flake, a workflow or the gate.

## Decisions

### 1. The scaffold is a capability of its own

`scaffold` holds the crates, their projects, the way their dependencies
run and CI's public build. These are the parts of the claim that no spec
holds.

Not taken: requirements in `the-gate`. Its purpose is the checks of the
gate on the tree as a whole, and neither the workspace's crates nor CI's
jobs are checks of the gate. Not taken: requirements in `versioning`,
the capability `timber-is-versioned-by-timbers-publish` adds. It holds
what the tree and CI say of a version, and a second change in flight
that edits it would make the two changes conflict at their archives.

The claim's other parts stay where a spec already holds them:
`command-line` holds the binary's revision and build, `host-record` the
version a revision became, `the-gate` the gate's `check-static`, and
`verify-module` what the sixth crate takes.

### 2. No task checks the scaffold

Each scenario of `scaffold` is read by hand: `cargo metadata`, moon's
answer for each project, `ci.yml` and `.config/sluice.toml`. No task in
a layer compares them.

Not taken: a root task, `root:scaffold`, that fails where a member of
the workspace is no moon project, or a dependency runs the other way.
The person refused a check in the gate for each pattern of the code
(`a-pattern-lives-in-code-that-agents-call`), and the scaffold changes
only by a change that edits this spec with it.

### 3. The gate requires check-static, and the claim is asked to say so

The claim's bullet says that the gate is sluice "with the fast layer
required". The gate requires `#check-static` alone, by the person's
ruling of 2026-12-03, "We still want Crew, Flume, and Sluice running but
we do not want the slow tests running anywhere." `the-gate` holds that
ruling ("Every branch's gate requires check-static alone"). The claim's
statement says "sluice's gate", and sluice's own gate requires
`#check-static` alone too. The design that made `7ab4b3d4b850` says the
same: "Fast checks gate the merge, and a tool's slower suite, which your
rule of 2026-12-03 keeps out of every gate, gates its stable." The words
"with the fast layer required" came from `35bd5d3ee02f` unchanged.

So this change departs from the claim's bullet and keeps the gate as it
is. It proposes a new version of the claim, amending `7ab4b3d4b850`,
whose bullet reads: "The gate is sluice, on `main` and on the branches
that merge into it, with `check-static` required, as sluice's own gate
requires it. These branches live on GitHub." Every other word stays.
The version stays proposed until the person accepts it.

Not taken: requiring `#check-fast` of each branch, as the bullet reads.
It runs each crate's tests in every gate, which the person's ruling
forbids, and makes timber's gate differ from sluice's.

`a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`
binds the whole system and also says a gate runs tests. `the-gate`
departs from it already. Its owner is the family's design, and this
change leaves it as it is.

### 4. CLAUDE.md says what the tree holds

`CLAUDE.md`'s paragraph names six crates under `crates/`, the sixth the
check of a drive's export that the page runs as WebAssembly, with
sluice's gate and flake. It names no release workflow, and does not yet
say that timber publishes each version.

Not taken: the claim's words, "and timber publishes each version". Until
the later change on `bolt/timber-is-released-by-its-own-publish` lands,
timber's publish does not publish timber, and the paragraph would say
what the tree does not do.

## Risks / Trade-offs

- [A spec with no check drifts] A change that adds a crate and leaves
  `scaffold` as it is passes every layer. → The requirement names the
  six crates, so the verify stage of such a change reads it against
  `cargo metadata`. A new crate comes with an OpenSpec change, which
  edits the capability that holds the crates.
- [The claim's new version is refused] → The gate stays as `the-gate`
  holds it. The departure is written here, and the claim's words stay
  as the person accepted them.
- [The two changes meet in `README.md`] This change edits the `crates/`
  row, and `timber-is-versioned-by-timbers-publish` edits the rows of
  `set-version.sh` and `release-commit.sh`, five rows below it. → Git
  merges the two hunks apart. Neither change edits the other's lines.
