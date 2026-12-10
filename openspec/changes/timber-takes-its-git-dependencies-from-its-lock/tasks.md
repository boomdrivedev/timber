# Tasks

Every command runs from the place's root. The headings are for reading;
each task's check is its own.

## 1. The flake takes its git crates' hashes from one file, and the gate holds them

- [x] 1.1 In `flake.nix`, add the input `sluice`, `github:boomdrivedev/sluice` with `flake = false`, with a comment that the shell and the type check read sluice's check from it and no output reads it (design 2), and lock it alone with `nix flake lock`, so `flake.lock` gains the node `sluice` and no other node moves. Check: `devenv shell -- moon run nix:lint nix:typecheck` passes, and `git diff flake.lock` adds the node `sluice` and its root input alone.
- [ ] 1.2 Add `nix/git-crates.nix`, each git package of `Cargo.lock` by `<name>-<version>` to its revision and the hash of its tree there, in sluice's form, with a comment saying how a hash is taken (design 1). In `flake.nix`, take the package's `outputHashes` from it, and remove the two hashes and their comments. Check: `devenv shell -- moon run nix:lint nix:typecheck` passes, and `nix build --no-link .#default.cargoDeps` fetches each git crate by its hash and passes.
- [ ] 1.3 In `devenv.nix`, set `TIMBER_GIT_TREES` to the JSON of sluice's `nix/git-trees.nix` over `Cargo.lock`, from the input `sluice` as `nix/inputs.nix` gives it. In `nix/check.sh`, refuse to run where it is not set, and say so in its opening comment. In `nix/tests/default.nix` and `nix/tests/lib.nix`, give the cases the trees, `Cargo.lock` and `nix/git-crates.nix`. In `nix/tests/typecheck.nix`, add the case "Each git crate's hash is its tree's", which runs sluice's `nix/tests/git-crates.nix` over them, and say it in `nix/moon.yml`'s comment on `typecheck` (the-gate delta, "The tree as it is"; design 3). Check: `devenv shell -- moon run nix:typecheck` passes, and fails naming each of weir's crates where `nix/git-crates.nix` holds another revision for them, which the check then restores.
- [ ] 1.4 Add `nix/tests/package.nix` to `nix:test`'s files, with the cases "weir moved without its hash" and "A hash that is not its tree's", each running timber's case over its broken input and failing unless it gives one line for each of weir's crates with the words the delta names (the-gate delta, the two failing scenarios; design 4). Check: `devenv shell -- moon run nix:test` passes.

## 2. The specs

- [ ] 2.1 Read this change's `the-gate` delta against what was built, and amend any requirement or scenario the build showed wrong, each requirement 500 characters or fewer. Check: `devenv shell -- openspec validate timber-takes-its-git-dependencies-from-its-lock --strict` and `devenv shell -- moon run root:changes` pass.

## Workflow follow-up

- Archive the change once every task is done and the repository's checks pass: `devenv shell -- openspec archive timber-takes-its-git-dependencies-from-its-lock --yes`, so `openspec/specs/the-gate` takes the delta. Check it with `devenv shell -- moon run root:specs`.
- sluice's flake exports its check; timber then calls the export, in a change of its own.
