# Design

## Context

See proposal.md for why. The design meets the accepted claim
`a-tools-flake-takes-each-git-dependency-from-its-lock@39cf83003b1d`.

What stands on the branch:

- `Cargo.lock` pins twelve git packages: five of boomdrivedev/weir at
  `76604699`, and seven of afterthought/livestore-contrib at
  `fc59ceea`.
- `flake.nix`'s package holds `outputHashes."weir-resident-0.0.0"` and
  `outputHashes."livestore-0.0.0"`, one for each git source, each with a
  comment that it moves with `Cargo.toml`. Both are the hashes of their
  trees at the revisions the lock names today.
- `nix:typecheck` (`nix/check.sh`) evaluates the flake offline and
  read-only against a dummy store, reading the flake's inputs where the
  devenv shell fetched them (`TIMBER_FLAKE_INPUTS`, `nix/inputs.nix`).
  It fetches nothing, so it never sees a stale hash.
- timber's nix project is sluice's at `7ce112b4`, its comments naming
  timber's shell and checks.

sluice's main (`5c42b827`) holds the family's check
(`e5bdffd3`): `nix/git-crates.nix` holds each git package with its
revision and hash; `nix/git-trees.nix` fetches each git source of a
`Cargo.lock` at its revision, as nixpkgs' `importCargoLock` fetches one
it holds no hash for; `nix/tests/git-crates.nix` takes the file's name,
the lock, the entries and the trees, and gives one line for each
failure. sluice's flake exports neither file. flume holds a copy of an
older check, agentplot/boomdrive's, which reads revisions alone.

## Goals / Non-Goals

**Goals:**

- A change that moves a git crate in `Cargo.lock` without its hash
  fails timber's gate, in that change.
- timber holds no copy of the check, and builds nothing to run it.
- A hash sits beside the revision it was taken at, in one file.

**Non-Goals:**

- Writing the hashes by a tool.
- Building the package in any gate.

## Decisions

### 1. `nix/git-crates.nix`, in sluice's form, is the package's one source of hashes

The file maps each git package of `Cargo.lock`, `<name>-<version>`, to
`{ rev; hash; }`: the revision the hash was taken at, and the hash of
fetchgit's tree there. The package takes
`outputHashes = lib.mapAttrs (_: crate: crate.hash) (import ./nix/git-crates.nix)`,
as sluice's and flume's do. A crate whose source another crate shares
holds the same hash, so the check finds an entry for each package.

Not taken:

- **`allowBuiltinFetchGit`**, which needs no hash. The package would
  fetch the sources while Nix evaluates it, which the claim refuses and
  the gate's offline evaluation cannot do.
- **The two hashes in `flake.nix`.** sluice's check reads a file of
  entries with their revisions; a hash with no revision beside it cannot
  be held to the lock's.

### 2. The check is sluice's, read from sluice's source by a flake input

The flake gains `sluice = { url = "github:boomdrivedev/sluice"; flake = false; }`.
`flake.lock` pins its revision, `nix/inputs.nix` fetches it in the
devenv shell with the flake's other inputs, and the checks read it from
`TIMBER_FLAKE_INPUTS`, as they read nix-darwin, the tests' other input.
The type check imports `${inputs.sluice}/nix/tests/git-crates.nix`, and
the shell imports `${inputs.sluice}/nix/git-trees.nix` with timber's
lock. No output of the flake reads it, and flakes fetch an input only
when it is read, so a host that builds timber never fetches it.

`flake = false` takes sluice's tree alone. sluice's flake exports
neither file, so evaluating it would add its inputs for nothing. When it
exports the check, timber's input becomes the flake, and the two
imports become the export's.

Not taken:

- **A copy of the check**, as flume holds. The claim names sluice the
  check's one owner.
- **An input of devenv.yaml.** The checks would read the files by an
  environment variable of their own, beside `TIMBER_FLAKE_INPUTS`, and
  `devenv.lock` pins the shell's tools, which an update to add one
  source would move.

### 3. The shell fetches the trees, and the type check holds the hashes to them

devenv.nix sets `TIMBER_GIT_TREES` to the JSON of sluice's
`nix/git-trees.nix` over `Cargo.lock`: each git source to its tree's
store path, fetched by `builtins.fetchGit` at its revision, outside the
gate's sandbox. `nix/check.sh` refuses to run without it, as without
`TIMBER_FLAKE_INPUTS`. `nix/tests/lib.nix` gives the cases the lock,
the entries and the trees, and `nix/tests/typecheck.nix` adds the case
"Each git crate's hash is its tree's", which calls sluice's check over
them. The check compares two store paths that the dummy store computes
and writes neither of: the tree's by its content, and a fixed output's
by the entry's hash.

### 4. nix:test proves timber's wiring, and sluice's suite the check

`nix/tests/package.nix` runs the case over two broken inputs: a lock
that moves weir's crates to another revision, and entries whose hash for
weir is livestore-contrib's. Each must give one line for each of weir's
crates, naming the revisions or `nix hash path` of weir's tree. These
are the two ways the claim's break happens. sluice's own cases prove
the check's other failures.

## Risks / Trade-offs

- **sluice moves or renames the files.** timber's type check then fails
  to import them, naming the path, in the change that moves
  `flake.lock`'s sluice, never on main.
- **The shell fetches more on entry.** weir's and livestore-contrib's
  repositories, once for each revision; nix's git cache keeps them.
- **A hash is still taken by hand.** The check names the command that
  gives the right one, `nix hash path <tree>`.
