# Proposal

## Why

Five repositories each keep a copied script, `check-release.sh`, that
asserts the family's rules of a release. The copies differ, and two assert
the opposite of an accepted rule. Each rule has one owner
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it@bb894a37d790`),
and `timber check` owns the ones on `.config/timber.toml` and on what a
workflow publishes. It refuses none of them today.

## What Changes

- `timber check` refuses each of these rules that a checkout breaks. Each
  refusal names the file, the entry and the rule's claim:
  - `.github/workflows/timber.yml` is the workflow that
    `timber init actions` writes from the checkout's policy.
  - No other workflow publishes, deploys or builds a site by steps of its
    own.
  - No step of a workflow installs Nix.
  - Each output that a component names is packed as a file and has its
    entry in `[build.outputs]`.
  - main's gate and each bolt's gate require each output's task.
  - The acceptance asks each output its own task's verdict.
  - timber's workflow signer is `timber.yml` on the default branch, and the
    verdicts' workflow signer is the one that sluice's pool signs as.
- It reads `.config/sluice.toml` through sluice's own reader, taken whole
  at a named revision of sluice, and keeps no reading of its own.
- **BREAKING** for a repository that runs `timber check`: a checkout that
  breaks one of these rules fails a check that it passed before.
- timber's own policy names `[workflow] action`, the commit that its
  `timber.yml` already names by hand, so that its own gate passes.
- `timber apply` judges none of these rules.

Out of scope, each a later change of its own:

- that the task `[build.outputs]` names is a task of the runner, and that a
  component's paths hold every file its outputs are built from. Both wait
  on a reader of the runner's tasks in a library crate of sluice's;
- that the command for the end of each run is `timber push --left`. It
  waits on sluice's setting for that command.

Out of scope too: the end of any repository's `check-release.sh`, timber's
among them. Those three rules have no other check until their changes land,
and each script goes in a chore of its repository.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-check`: the rules of a release that `timber check` refuses, the
  files it reads for them, and how a refusal names its file and its claim.
- `the-gate`: `cli:policy` runs again when `.config/sluice.toml` or a
  workflow changes.
- `releases`: timber's own policy names `[workflow] action`.
- `claude-code-plugin`: `setting-up-timber` teaches the inputs that the
  task now needs, and what the check does not hold.

## Impact

- Code: `crates/timber` (the command, the policy file's reading of a
  checkout, the new rules) and `crates/timber-core` (the making of the
  workflow's text, split from its asking).
- Dependencies of `crates/timber`: `sluice-core` and `sluice-seams` at one
  revision of sluice, and `yaml-rust2`, which `Cargo.lock` holds already.
  `sluice-core` brings `sluice-setup` and four crates of weir's.
  `nix/git-crates.nix` gains an entry for each new git crate.
- timber's own files: `.config/timber.toml`, `.github/workflows/timber.yml`
  and `crates/timber/moon.yml`.
- Words: `site/`, `plugins/claude-code/`.
- No stored record, no event and no answer of another command changes.
