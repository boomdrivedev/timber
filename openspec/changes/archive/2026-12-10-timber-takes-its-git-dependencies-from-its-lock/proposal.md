# Proposal

## Why

timber pins weir's crates and LiveStore's by git in `Cargo.lock`, and
the flake builds timber from that lock. `flake.nix` keeps a hash of
each git source beside the lock, by hand, and no gate holds it to the
lock: `nix:typecheck` evaluates the package against a dummy store, which
fetches nothing, so a change that moves weir's revision in the lock and
leaves its hash passes the gate and breaks the flake on main. On
2026-12-08 and 2026-12-09 such a hash broke sluice's flake and then
flume's. The claim
`a-tools-flake-takes-each-git-dependency-from-its-lock` asks that a
tool's flake take each git dependency from the revision its lock names,
and that sluice's one check, in each tool's gate, hold each hash Nix
needs to the fetched source.

Source: `a-tools-flake-takes-each-git-dependency-from-its-lock@39cf83003b1d`.

## What Changes

- **The hashes sit beside their revisions.** `nix/git-crates.nix` holds
  each git package of `Cargo.lock`, by `<name>-<version>`, with the
  revision its hash was taken at and the hash of its tree there, in the
  form sluice's check reads. The flake's package takes its
  `outputHashes` from it, and `flake.nix` holds no hash of its own.
- **The gate runs sluice's check.** The flake gains the input `sluice`,
  sluice's source, which no output reads. The devenv shell fetches each
  git source of `Cargo.lock` at its revision by sluice's
  `nix/git-trees.nix`, outside the gate's sandbox, and gives the trees
  as `TIMBER_GIT_TREES`. `nix:typecheck`, a task of the gate, runs
  sluice's `nix/tests/git-crates.nix` over `Cargo.lock`,
  `nix/git-crates.nix` and those trees, building nothing. A change that
  moves a git crate in the lock and not its hash fails there.
- `nix:test` proves that timber's case fails where weir moves without
  its hash, and where a hash is not its tree's.

Out of scope, each waiting on a later change:

- sluice's flake exporting the check as an output. Today it exports
  none, so timber reads the two files from sluice's source at the
  revision `flake.lock` pins; when sluice's flake exports them, timber
  calls the export instead, in a change of its own.
- A tool that writes `nix/git-crates.nix` from the lock. The family has
  none; a hash is taken by hand and the gate holds it, which the claim
  allows.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: `nix:typecheck` holds each git crate's hash to its tree at
  the revision `Cargo.lock` names, by sluice's check.

## Impact

- Files: `flake.nix`, `flake.lock`, `nix/git-crates.nix`, `devenv.nix`,
  `nix/check.sh`, `nix/moon.yml` and `nix/tests/`.
- The devenv shell fetches weir's and livestore-contrib's git sources at
  their locked revisions on entry, once for each revision.
- A flake that takes timber's locks one more input, `sluice`, a source
  that no output of timber's reads, so its evaluation never fetches it.
