# Spec Delta

## ADDED Requirements

### Requirement: The gate holds each git crate's hash to its tree

The flake's package SHALL fetch each git package of `Cargo.lock` by the
hash `nix/git-crates.nix` holds beside its revision. `nix:typecheck`
SHALL run sluice's check, `nix/tests/git-crates.nix` of the sluice
`flake.lock` pins, and fail where a git package has no entry, an entry
names none, or its revision is not the lock's or its hash not its
tree's (`a-tools-flake-takes-each-git-dependency-from-its-lock`).

#### Scenario: The tree as it is

- **WHEN** `nix:typecheck` runs
- **THEN** the case "Each git crate's hash is its tree's" holds over `Cargo.lock`, `nix/git-crates.nix` and the trees `TIMBER_GIT_TREES` names, and builds nothing

#### Scenario: weir moved without its hash

- **WHEN** the case runs over a `Cargo.lock` that moves weir's crates to another revision
- **THEN** it gives one line for each of weir's crates, naming the lock's revision and the one `nix/git-crates.nix` holds

#### Scenario: A hash that is not its tree's

- **WHEN** the case runs over `nix/git-crates.nix` with livestore-contrib's hash for weir's crates
- **THEN** it gives one line for each of weir's crates, naming that hash and `nix hash path` of weir's tree
