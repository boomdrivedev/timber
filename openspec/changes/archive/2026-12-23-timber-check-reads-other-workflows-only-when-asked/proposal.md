# Proposal

## Why

`timber check` holds a repository's other workflows to rules that the
repository never asked for. One that tests or deploys in a workflow of its
own would fail a check that it took up for its policy. The rules on other workflows hold only
where the repository asks for them
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it@a39698f075c2`).
No published timber has the check yet, so this is the time to change it.

## What Changes

- `timber check` gains the flag `--strict-workflows`. With it, the check
  reads every workflow of the checkout and refuses:
  - a step that publishes, deploys or builds a site, outside
    `timber.yml`, as today;
  - a step that installs Nix, as today;
  - a step that runs a check, outside `timber.yml`, which is new
    (`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins@007084705ab0`).
- Without the flag, it reads `timber.yml`, `sluice.yml` and each workflow
  that a signer of the policy names, and no other. The three rules above
  refuse nothing. `timber.yml` is still held to what `timber init actions`
  writes.
- The list of commands that run a check, and the reading of a shell
  script, are written already in sluice's unlanded change, and move here as
  they are. timber keeps one reading of a script for all its lists.
- timber's own task `cli:policy` runs the check with the flag.
- `setting-up-timber` and the self-hosting guide say what the flag is for.

No checkout that passes today fails without the flag. A checkout that asks
for the flag may fail on the new rule.

Out of scope, each a later change of its own:

- the removal of the same code from sluice, which is the piece
  `sluices-release-rules-refuse-only-what-a-change-breaks` on sluice's own
  bolt;
- the flag in the task of any other repository, which waits on a version
  of timber that has it;
- a gate of timber's own that requires `#check-timber`, which waits on a
  `timber.yml` that hands its credentials as `timber init actions` writes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-check`: which workflows the check reads, the flag, the two rules
  that now wait for it, and the new rule on a step that runs a check.
- `the-gate`: `cli:policy` runs the check with `--strict-workflows`.
- `claude-code-plugin`: `setting-up-timber` teaches what the flag is for.

## Impact

- Code: `crates/timber/src/commands/check.rs` and its `check/` folder, and
  the command's help in `crates/timber/src/lib.rs`.
- timber's own task in `crates/timber/moon.yml`.
- Words: `site/`, `plugins/claude-code/`, `CLAUDE.md`.
- No new dependency, stored record or event. `timber apply` is unchanged.
