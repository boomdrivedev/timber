# Design

## Context

See proposal.md for why. What shapes the approach:

- `rules()` in `crates/timber/src/commands/check.rs` calls
  `workflows::read_in`, which lists the folder and parses each file, then
  holds `timber.yml` to its form and runs `workflows::steps` over all.
- `check/workflows.rs` holds the lists of what publishes, deploys, builds
  a site and installs Nix, and a reader of scripts, `script` and `runs`,
  that finds a command's words anywhere on a line.
- sluice's change
  `sluices-reading-of-its-settings-refuses-each-release-rule-it-owns`, at
  its commit 77af8fe46, holds the rule on checks in
  `crates/sluice/src/profiles/github/steps.rs`: a list and a stricter
  reader, which finds a command only where a command starts. This
  computer's clone of sluice holds the commit:
  `git -C ~/.local/share/boomdrive/repositories/boomdrivedev/sluice/sluice.git show 77af8fe46:crates/sluice/src/profiles/github/steps.rs`.
  moon's own words are `Moon::starts` in
  `crates/sluice/src/profiles/moon.rs` at the same commit, and the reasons
  are decision D4 of that change's design. None of it has landed. It leaves
  sluice in the piece `sluices-release-rules-refuse-only-what-a-change-breaks`,
  so timber is its one owner (`a-rule-two-tools-apply-has-one-owner`).
- `check/gates.rs` is the one file that names sluice's crates. The policy
  it reads has `[tests]` as `Policy::tests`.
- `cli:policy` answers one refusal today, `timber.yml`'s credentials.

## Goals / Non-Goals

**Goals:**

- With no flag, no file is opened that the check does not need.
- One reader of scripts serves all the lists.

**Non-Goals:**

- To prove that no workflow runs a check or a publish. The lists are a net:
  a script of the repository's, a composite action and a workflow of
  another repository pass.
- To refuse a signer's workflow that the checkout does not hold. The rule
  on signers judges the name, as today.

## Decisions

### D1. The flag chooses what is read, and the rules follow

`CheckArgs` gains `#[arg(long)] strict_workflows: bool`, and `check` and
`rules` take it. Its help says what it does, in words that fit any
repository. `workflows::read_in` keeps the reading of the whole folder, for
the flag. A new `workflows::read_named(checkout, signers)` opens
`timber.yml`, `sluice.yml` and the signers' workflows by their paths, in
the order of their names, each once, and lists no folder.
`workflows::steps` runs only with the flag. The form of `timber.yml` and
its absence are judged both ways.

A signer names its workflow by an address, so `read_named` takes a path
only where it is one file name, ending in `.yml` or `.yaml`, directly in
`.github/workflows/`. Otherwise a policy could name a path out of the
checkout. `release::workflow_of` takes the listing apart already. Where the
signers cannot be read, their own refusal stands, and the two fixed files
are read.

`sluice.yml` is read with no flag for the same reason as a signer's
workflow: a repository's verdicts come from it, so the check says that it
cannot be read. No other rule of timber's rests on its content, and its
form is sluice's to hold.

Alternative: a key in `.config/timber.toml`. The policy is read by every
command and at landed revisions, where nothing would read the key. The task
is where the ruling puts the choice.

Alternative: read all and drop the refusals. A broken workflow that has
nothing to do with timber would still have to be read, and passed over.

### D2. One reader of scripts, the one that moves

`steps.rs`'s `Start`, `commands`, `split`, `starts`, `runs_by`,
`is_option`, `is_assignment` and `given_to_a_shell` move, with their test
cases, to a new `crates/timber/src/commands/check/scripts.rs`. `script`,
`runs` and `JOINTS` of `workflows.rs` go, and the publish, deploy and site
list is matched by `runs_by`. Nix's scripts are found, as now, by a part of
an address in any word, over `commands`.

The reader that moves splits at `;`, `&&`, `||`, `|` and parentheses. The
one that goes also ended a command at a backtick and at a lone `&`, so
`split` gains both, a `&` beside a `>` left alone, as in `2>&1`. The one
that goes read `npm publish>log` as a publish too, so `split` begins a word
at a redirection. Each case that `workflows.rs` tests today must still pass.

What changes for the older list: `echo npm publish` is no longer refused,
since it runs nothing, and `sh -c "npm publish"` now is.

Alternative: keep both readers. Two readings of one script would differ,
and the ruling says that the reading is not written a second time.

### D3. The list of what runs a check

It stands in `workflows.rs` beside the others. It is `COMMANDS` and
`ACTIONS` of `steps.rs` moved as they are, with the words of `Moon::starts`
as one more row:

| Kind | What it names |
|---|---|
| moon | `moon run`, `r`, `check`, `c`, `ci`, `exec` and `x` |
| sluice | `sluice exec`, `sluice job run` |
| Commands of two words or more | `cargo test`, `nextest`, `clippy`, `fmt`, `check` and `deny`; `npm`, `pnpm`, `yarn` and `bun`, each with `test`, and with `run` and `test`, `lint`, `check`, `typecheck` or `format`; `go test` and `vet`; `playwright test`; `pre-commit run`; `openspec validate`; `nix flake check`; `convco check` |
| Commands of one word | `vitest`, `jest`, `pytest`, `tox`, `eslint`, `prettier`, `biome`, `ruff`, `mypy`, `golangci-lint`, `shellcheck`, `actionlint`, `treefmt`, `commitlint` |
| Actions | `pre-commit/action`, `golangci/golangci-lint-action`, `wagoid/commitlint-github-action`, `EmbarkStudios/cargo-deny-action`, `super-linter/super-linter` |

- moon's words are a row of the list, whatever `[tests]` names, so a
  repository with no `.config/sluice.toml` is held to them too.
- An action of this list matches by its repository before `@`, in any
  case, and at a path within it.
- The repository's one command is `command` of `[tests]` where `runner` is
  `"command"`. `Gates` gains it as `command: Option<String>`. Where
  `.config/sluice.toml` cannot be read, its refusal stands, and the list
  alone is used.
- `timber.yml` is passed over, since its form allows no other step. The
  repository's own steps in `sluice.yml` and `sluice-pr.yml` count.

### D4. How a refusal reads

One refusal a step for each rule, the entry `job <job>, step <n or name>`
as for the other rules, the claim `TASKS_CLAIM`:

```console
$ timber check --strict-workflows
.github/workflows/ci.yml: job test, step 2: runs npm test, and a check runs as a task that a gate requires, never by a workflow's own step (a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins)
.github/workflows/pages.yml: job deploy, step 1: uses actions/deploy-pages, and timber.yml, which timber init actions writes, alone publishes and deploys (every-merge-and-each-deploy-runs-one-timber-workflow)
```

`steps` answers the publishes, then the checks, then Nix. The new rule
needs the policy of sluice before the workflows' refusals are pushed, so
`rules` reads it first and pushes its refusal where it stands today, after
the workflows'.

### D5. timber's own task

`cli:policy` runs `cargo run --quiet --locked -p timber -- check
--strict-workflows`. Its inputs hold every workflow already. It still fails
with the one refusal of `timber.yml`'s credentials, and no gate requires it.

## Risks / Trade-offs

- [A repository that wants the rules leaves the flag out, and nothing
  tells it] → timber's skill and guide say what the flag is for and who
  wants it, beside the task that they show.
- [The stricter reader misses a publish behind a wrapper that it does not
  know, such as `doppler run npm publish`] → One table holds the wrappers,
  and `--` starts a command after any of them.
- [This lands before sluice's piece does] → sluice's copy stands on its own
  unlanded bolt until then. Nothing here waits on it.

## Migration Plan

No published version of timber has `timber check`, so no task elsewhere
changes. Going back is taking the flag out of `cli:policy`.
