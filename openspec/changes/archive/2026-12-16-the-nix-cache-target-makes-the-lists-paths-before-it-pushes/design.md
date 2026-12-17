# Design

## Context

See proposal.md, Why. The accepted decision
`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`
gives the cache's installation for one system:

```toml
[installations.flake.cache-aarch64-darwin-beta]
channel = "beta"
runs = { ci = "github-actions", machine = "macos-15" }
setup = "nix"
target.nix_cache = { cachix = "boomdrive", credential = "cachix-boomdrive", closures = ["set-aarch64-darwin"], build = "packages" }
```

Point 5 of its outcome is this change: the target checks out the
version's revision, makes every package of the attribute that `build`
names for the machine's system, refuses unless the paths it made are
the version's list, and then pushes them.

Today (`crates/timber/src/profiles/target/nix_cache/mod.rs`):

- `Table::read` (`table.rs`) takes `attic`, `cachix`, `credential` and
  `closures`, and refuses any other key.
- `apply` reads the table, looks the Cachix credential's path up, reads
  the version's index and each closure's roots through `nix_closure`,
  checks every root valid with `nix-store --check-validity
  --print-invalid` (`held`), reads the token, and pushes with
  `attic push` or `cachix push`.
- `NixCache` is bound in `profiles/target/mod.rs` with a store and the
  host's credentials. It has no checkout.

The clan push target already evaluates a flake at a version's revision
(`a-nix-push-runs-only-the-closures-root-and-builds-nothing`). Its
`ClanPush::worktree` (`nix_fleet/push/mod.rs`) finds the checkout's
common git directory, verifies `<revision>^{commit}`, answers absent
where the checkout lacks it, and makes a detached worktree at
`<common>/timber/fleet/<commit>` once, then uses it again.

## Goals / Non-Goals

**Goals:**

- A cache installation on a fresh machine of a system makes its list's
  paths at the version's revision and pushes them, and pushes nothing
  that is not the list.
- One owner for the worktree of a version's revision, which the clan
  push target and the Nix cache target both call.

**Non-Goals:**

- No change for a table with no `build`. Its words, its order and its
  refusals stay as they are.
- No signing key for Cachix, no new credential, and no new key for a
  token (`timber-keeps-no-credential`).
- No removal of old worktrees. A host keeps each revision's worktree, as
  the clan push target does now.

## Decisions

### 1. `build` is one attribute name, and the system is the machine's

`build` is a string of one or more letters, digits, `_`, `-` and `'`,
beginning with a letter or `_`: a Nix identifier, so it is never a
path. `packages.aarch64-darwin` is refused, saying that the system is
the applying machine's own, and `true` or `""` is refused, saying it is
the name of one attribute of the flake. `build` may stand beside
`attic` or beside `cachix`. `Table` gets `build: Option<String>`, and
`KEYS` and the words of the refusal of another key name `build`.

- Not taken: `build` as a full attribute path with the system in it.
  The decision puts one installation on each system's machine, and a
  table that names a system can disagree with the machine that applies
  it.
- Not taken: `build` as a boolean with `packages` fixed. boomdrive's
  flake gives its set as `packages`, and another flake may give it under
  `legacyPackages` or another attribute.

### 2. The flake is made from the revision's worktree, through one family module

A new family module, `profiles/target/worktree.rs`, holds
`ClanPush::worktree` as a function: `worktree::at(git, checkout,
revision, folder, source) -> SeamResult<PathBuf>`, making
`<common>/timber/<folder>/<commit>`. The clan push target calls it with
`fleet`, so its folder and its behaviour stay as they are; the Nix cache
target calls it with `cache`. git runs with `GIT_REPOSITORY_ENV`
removed, as now. Neither target calls the other
(`each-seam-is-reached-through-one-interface`).

`NixCache` takes the checkout: `NixCache::new(store, checkout,
credentials)`, and `with_programs` takes `nix` beside `attic`, `cachix`
and `nix-store`. `profiles/target/mod.rs` passes the checkout that it
already holds.

- Not taken: `git+file://<checkout>?rev=<commit>` as the flake's
  reference. Nix then refuses a shallow checkout unless the reference
  also says `shallow=1`, and the clan push target already makes
  worktrees.
- Not taken: the adapter's rule that the checkout's head is the
  revision, with no change to a tracked file
  (`an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version`).
  An adapter needs the checkout because its program's installed packages
  are there. Nix needs nothing of the checkout but its tree, and a
  worktree serves a host whose checkout is at another commit.

### 3. The system, the package names, and one run of `nix build`

After the table, the credential's path, the index and every closure's
roots are read, and the revision's worktree is made, apply runs:

1. `nix eval --raw --impure --expr builtins.currentSystem`: the machine's
   system, such as `aarch64-darwin`.
2. `nix eval --json --accept-flake-config --no-update-lock-file
   <worktree>#<build>.<system> --apply builtins.attrNames`: the names of
   the attribute's packages. An empty list is refused, naming
   `<build>.<system>` and the revision, and nothing is made.
3. `nix build --no-link --print-out-paths --accept-flake-config
   --no-update-lock-file <worktree>#<build>.<system>."<name>"…`, with one
   installable for each name, each name in double quotes, so a name with
   a `.` is one attribute. Nix prints the path of each output that it
   made, one on each line.

Each run begins `--extra-experimental-features "nix-command flakes"`,
as the clan push target's runs of nix do, so a Nix that does not enable
them by its own configuration runs them, and each runs with the
variables that point git at another repository removed
(`GIT_REPOSITORY_ENV`).

`--accept-flake-config` takes the flake's own `nixConfig`, so Nix fetches
a path from the family's cache where the cache holds it, and builds only
what it does not hold (`the-set-reaches-a-host-from-the-familys-cache`).
`--no-update-lock-file` makes the flake at its revision's lock: an input
that the lock does not name is Nix's refusal, not a new lock. `--no-link`
leaves no `result` link in the worktree. Each run's words on a failure
are the answer, unreadable and verbatim, as attic's and cachix's are.

- Not taken: one `nix build` of each package. One run lets Nix make the
  packages side by side, and prints every path in one answer.
- Not taken: `nix config show system`. It exists only in newer Nix, and
  `builtins.currentSystem` answers the same setting in every Nix that
  takes flakes.

### 4. The check, and the first path that differs

The list is the roots of every closure that `closures` names, each once,
in the order the files name them, as apply reads them now. The made
paths are the lines that `nix build` printed, each once, in its order.
Where the two sets are equal, the roots are pushed. Otherwise the apply
is refused naming the first difference: the first root of the list that
Nix did not make, or, where Nix made every root, the first made path
that the list does not name. The words name the revision and the system,
and say on which side the path is. The token is not read, and nothing
is pushed.

Where `build` is named, `held` is not run: Nix made every path in this
host's store, so the check would answer what the make answered.

The list's paths are thus the paths that `nix build --print-out-paths`
prints for each package of `<build>.<system>`, which holds each
package's default outputs. boomdrive's list, which its merge checks
write without building, must name the same outputs; `nix build
--dry-run --json` answers them with no build. A list that names other
outputs is refused here, naming the first path, which is the check's
point.

### 5. The order of an apply with `build`

1. The table.
2. The Cachix credential's path, from the host's `[credentials]`.
3. The version's index, and each closure's roots, by digest.
4. The index's revision; refused where it names none.
5. The revision's worktree; absent where the checkout lacks the commit.
6. The system, the names, and the make.
7. The check of the made paths against the list.
8. The Cachix token, read from its file.
9. The push, with `attic push` or `cachix push`, as now.

So nothing runs on Nix before every closure is read, and the token is
read only once the made paths are the list, as it is read now only once
every root is held.

### 6. The proof against a real Nix

The unit tests in `nix_cache/tests.rs` play `git` and `nix` with
stand-ins, as the clan push target's tests play `git`
(`logic-is-tested-as-units-and-few-tests-run-the-binary`). The binary
tier's `tests/end_to_end/nix_cache.rs` adds one test: a scratch git
repository with a flake of no input whose `packages.<system>` give the
existing two-path closure (a root that names a leaf, made by `/bin/sh`),
written for the host's system and locked with `nix flake lock`, then
committed; the root's path is read by `nix eval` of its `outPath`, as a
list's check reads it without building; a version of that revision is
published with that root as its closure; the apply with `build =
"packages"` pushes to the attic server that the file already starts; and
a fresh Nix store realises the root and its leaf from that cache alone.
The live Cachix test takes the target's new maker and no other change.

### 7. Boom

The change proposes the decision
`the-nix-cache-target-makes-the-lists-paths-at-the-versions-revision`:
decisions 1 to 5, with the paths not taken. It cites
`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`,
`the-fleets-cache-holds-a-closures-paths`,
`a-nix-push-runs-only-the-closures-root-and-builds-nothing`,
`each-file-is-built-once-and-taken-everywhere-by-its-digest`,
`the-nix-cache-target-pushes-to-cachix-and-to-attic` and
`timber-keeps-no-credential` by name. An apply with `build` makes paths,
which `each-file-is-built-once-and-taken-everywhere-by-its-digest` lets
it do: a path of a version's list that its recipe makes at the version's
revision does not break that rule.

## Risks / Trade-offs

- [boomdrive's list names other outputs than `nix build` makes] → the
  apply refuses, naming the first path, and pushes nothing; decision 4
  names the form the list takes, for boomdrive's change.
- [A user whom the machine's Nix does not trust] → Nix ignores the
  flake's substituters, with a warning, and builds every path. The paths
  are the same, and the apply is slower. The setup that installs Nix is
  timber-action's change, and it makes the job's user trusted.
- [A package that is no tool's archive, such as the launcher, builds on
  the apply's machine] → the decision accepts it as its cost.
- [A host keeps a worktree for each revision it applied] → as the clan
  push target does now; `git worktree remove` takes one away, and a CI
  machine is gone after its job.
- [The clan push target's worktree moves into the family module] → its
  folder, its words and its tests stay as they are, and its tests are
  the check that it did not change.

## Migration Plan

None. A table with no `build` applies as it does now. boomdrive's cache
installations name `build` once the lists, the machine and the setup
land (proposal.md, Out of scope).
