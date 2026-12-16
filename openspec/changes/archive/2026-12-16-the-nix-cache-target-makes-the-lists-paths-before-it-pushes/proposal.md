# Proposal

## Why

The family's Nix cache is installations of the flake that timber
applies, one for each system and each of `beta`, `stable` and
`alpha/*`, on GitHub's machine of that system. Each apply makes its
system's list of paths, checks it, and pushes it. Today the Nix cache
target only pushes the paths that the applying host already holds, and
refuses the first path that it does not hold. A fresh GitHub machine
holds no path, so no cache installation can push.

Sources: `the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies@ab9747c167f7`;
`each-file-is-built-once-and-taken-everywhere-by-its-digest@fd268a23300f`;
`the-set-reaches-a-host-from-the-familys-cache@448950f451e9`;
`the-nix-cache-target-pushes-to-cachix-and-to-attic@708a819c9af1`;
`a-nix-closure-is-one-artifact-naming-its-roots@bc2ee12ecc12`;
`the-fleets-cache-holds-a-closures-paths@0a3bffba1935`;
`timber-keeps-no-credential@450181b543cb`.

## What Changes

- **The table may name `build`.** An installation's `nix_cache` table
  may name `build`, the flake attribute whose packages its apply makes,
  such as `build = "packages"`. It is one attribute name. The system is
  never written: it is the applying machine's own.
- **An apply with `build` makes the list's paths.** It reads the
  version's revision from the version's index, and makes a detached
  worktree of the checkout at that revision. It reads the applying
  machine's own system from Nix. Then it makes every package of
  `<build>.<system>` with Nix, with the flake's own `nixConfig` and the
  revision's own lock file, so that a path that the cache holds is
  fetched and not built.
- **The apply refuses a difference.** Unless the paths that Nix made are
  the paths of the version's list, the roots of the closure outputs that
  the table names, the apply refuses, naming the first path that
  differs. Nothing is pushed, and the Cachix token is not read.
- **Then it pushes them.** The push is the one of today: attic or
  cachix push each path with its closure, and the cache skips what it
  holds. The Cachix token is read from its credential's file at use, as
  now.
- **A table that names no `build` is unchanged.** Its apply pushes only
  the paths that the host holds, and refuses a path that the host does
  not hold.
- **The revision's worktree has one owner.** The clan push target and
  the Nix cache target make it through one family module, so that
  neither target calls the other.
- **The site** says what `build` does, on the targets page.
- **Boom** takes a decision for how the target makes the list's paths.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `nix-cache-target`: the table takes `build`; an apply with `build`
  makes the attribute's packages at the version's revision for the
  machine's system, refuses paths that are not the version's list, and
  pushes them; the check that the host holds every root, and the moment
  that the Cachix token is read, hold for a table with no `build`
  alone or follow the make.

## Impact

- `crates/timber/src/profiles/target/nix_cache/`: `build` in `table.rs`
  with cases in `wrong/` and their snapshots; the make and the check in
  `mod.rs`; the unit tests in `tests.rs`.
- `crates/timber/src/profiles/target/worktree.rs`, a new family module
  that holds the revision's worktree, taken from
  `nix_fleet/push/mod.rs`, whose behaviour does not change.
- `crates/timber/src/profiles/target/mod.rs`: the Nix cache target is
  bound with the checkout.
- `crates/timber/tests/end_to_end/nix_cache.rs` and
  `crates/timber/tests/end_to_end/live/cachix.rs`: the target's new
  maker; a proof of the make against the attic server that the test
  starts.
- `site/src/content/docs/guides/integrations/targets.mdx`.
- No schema, no event, no seam and no command's words change.

## Out of scope

- **The lists.** boomdrive's merge checks write `set-<system>`, the
  store paths of every package for each system, and its publish takes
  them. That is boomdrive's change. Until it lands, no version carries a
  list to make.
- **The machine and the setup.** An installation's `runs` that names
  its machine, the dispatch to that machine, and `setup = "nix"`, which
  timber's action installs, wait on the changes for
  `an-installation-applied-in-ci-names-its-setup` in timber and
  timber-action.
- **The cache's token from 1Password.** The token stays as now
  (`the-set-reaches-a-host-from-the-familys-cache`). How timber's one
  step reads a token from 1Password waits on the elaboration on timber
  and secrets.
- **The nine installations.** boomdrive's policy declares them once the
  lists, the machine and the setup land.
