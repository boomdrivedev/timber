# Tasks

## 1. The tasks

- [x] 1.1 Add `cli:end-to-end`, with no command and no tag, its inputs as design 1 lists them; make `cli:tools` and each live task extend it, each adding what its own tests read (design 2, 4). Check: `moon task cli:tools --json` and `moon task cli:kms --json` give no `devenv.nix`, no `devenv.lock`, no `tests/profiles` and no `tests` folder of another crate.
- [x] 1.2 Make `plugin-herdr` a development dependency of `cli`, its `documents` its tests' documents and its `sources` none (design 3). Check: `moon task cli:tools --json` gives `plugins/herdr/tests/docs/**/*`, and `moon task cli:test --json` gives no file of the plugin.
- [x] 1.3 Name git, npm and ECR's credential helper by their store paths in `devenv.nix` (design 2). Check: in `devenv shell`, each of `TIMBER_TOOLS_GIT`, `TIMBER_TOOLS_NPM` and `TIMBER_TOOLS_ECR_HELPER` is the program `command -v` finds.
- [x] 1.4 Check the key's scenarios: after a run of `cli:tools`, a change under `crates/timber/tests/profiles` alone, a comment in `devenv.nix` alone, `plugins/herdr/tests/docs` alone, and `TIMBER_TOOLS_ZOT` alone. Check: `moon run cli:tools` replays the first two and runs the others again.

## 2. The gate

- [x] 2.1 `root:targets` reads the tree. Check: `moon run root:targets root:targets-cases` passes.
- [x] 2.2 The binary tier passes. Check: `moon run cli:tools`.

## 3. The specs

- [x] 3.1 Add the requirement to `the-gate` as the delta spec says. Check: `openspec validate timbers-binary-tests-rerun-only-when-what-they-read-changes --strict` and `moon run root:changes`.
