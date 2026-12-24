# Proposal

## Why

A policy that timber cannot apply is found only once it has landed. A bad
`[installations]` entry passes every gate, is published, and stops the
first apply that reaches it. A repository needs a check that reads its
`.config/timber.toml` before the merge, and that refuses what an apply
would refuse.

## What Changes

- A new command, `timber check`, reads the `.config/timber.toml` of the
  checkout alone, offline and with no key. It refuses each thing that an
  apply of that policy would refuse in the policy: the installations, the
  table `[environments]` of an older form, the targets' settings, the <!-- boom: allow environment -->
  claims an apply judges by, and the `[workflow]` table. Each refusal
  names the entry and why.
- `timber apply` runs the same reading at the landed head, before it reads
  a chain, opens a credential or asks a target what it runs. The words of
  a refusal are the same in both.
- **BREAKING** for a policy that holds a broken entry: an apply of a good
  installation is stopped by another entry that the reading refuses.
- A task of timber's own, `cli:policy`, runs `timber check` over timber's
  policy, with the tag `check-timber`, which no other task carries. The
  gates of `bolt/*` and `main` require that tag.
- timber gets a Boomdrive plugin, `plugins/boomdrive/`. Its one policy
  requires `#check-timber` at the submit, bolt and main gates of every
  tier.
- timber's site and its `setting-up-timber` skill say how a repository
  pins timber and writes the task.

## Capabilities

### New Capabilities

- `policy-check`: `timber check`, what it reads, what it refuses and how
  it answers.
- `boomdrive-plugin`: timber's Boomdrive plugin and the policy it gives.

### Modified Capabilities

- `installation-apply`: an apply runs the reading of `timber check` first.
- `landed-policy` and `policy-file`: `timber check` alone reads the policy
  of a working tree, and what it reads governs nothing.
- `the-gate`: `cli:policy` checks timber's own policy, and each gate
  requires `#check-timber`.
- `claude-code-plugin`: `setting-up-timber` teaches the check.

## Impact

- Code: `crates/timber-core` (the reading, and apply), `crates/timber`
  (the command, the policy file's reader, the binding of timber's own
  targets over nothing).
- Checks: `crates/timber/moon.yml`, `.moon/workspace.yml`,
  `.config/sluice.toml`, `plugins/boomdrive/`.
- Words: `CLAUDE.md`, `site/`, `plugins/claude-code/`.
- No dependency, no stored record and no event changes.
- Out of scope: the family's release rules, such as the claim that a
  build output needs. They wait on the change
  `timber-check-refuses-each-family-release-rule-it-owns`, which adds them
  to this reading.
- Out of scope: the task in any other repository. Each one turns the
  plugin on in a change of its own, once a version of timber holds
  `timber check`. `timber init` writes no task.
