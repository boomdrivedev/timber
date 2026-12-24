# Design

## Context

`plugins/claude-code` is the moon project `plugin-claude-code`: a
manifest, one PreToolUse hook (`scripts/guard.sh`) and two check-fast
tasks, `hooks` (`tests/hooks.sh`) and `validate` (`../validate.sh .`,
the pinned Claude Code's `plugin validate --strict` over a copy whose
manifest names `0.1.0`). `validate`'s inputs name `.claude-plugin`,
`hooks` and `scripts`, so a skill added today would not make it run
again. The plugin holds no skill.

The family's other plugins teach with skills, in `skills/<name>/SKILL.md`:

| tool | skills | how its checks read them |
|---|---|---|
| sluice | `using-sluice`, `setting-up-sluice`, `worktrees` | `validate`, with `skills/**/*` among its inputs |
| boom | `using-boom`, `proposing-claims`, `writing-narratives` | `typecheck` validates strictly; `tests/skills.sh` lists each file and reads none (`no-task-reads-markdown`) |
| flume | `setting-up-flume` | the plugin's validation |
| crew | `crew`, `setting-up-crew`, `constitution` | the plugin's validation |

timber takes sluice's names and boom's test.

## Goals / Non-Goals

**Goals:**

- An agent in any repository whose HEAD holds `.config/timber.toml`
  loads `using-timber` before it names a version, moves a pin, a tag or
  a channel, or deploys, and `setting-up-timber` before it writes the
  policy or the workflow.
- Each skill holds each rule whole, with the name of the claim it rests
  on, so it holds in a session that reads nothing from Boom.

**Non-Goals:**

- No hook changes. The guard keeps refusing an ecosystem's publish
  command as it does.
- No skill computes anything or runs `timber` for the agent; each tells
  the agent which command answers and which act is a person's (56,
  core.31).

## Decisions

### 1. Two skills, named as sluice's

`using-timber` for every session that works in a timber repository, and
`setting-up-timber` for the session that writes the policy or the
workflow, each one `SKILL.md`. A setup is read once for each repository
and the rules at every session, so they load apart, as sluice's do.

- Not taken: one skill, as Rollway's plugin holds. The tables of the
  policy would load in every session that only needs the rules.
- Not taken: a skill for each act, as Boom's three. timber's acts of an
  agent are reads, a change landed and two files written; two skills
  hold them.

### 2. What `using-timber` holds

Its frontmatter's `description` names when to load it: in a repository
whose HEAD holds `.config/timber.toml`, when work names a version, a
tag, a release, a release pin, a changelog's version, a channel such as
beta or stable, a promotion, a deploy, an installation, a fix build or
an Action's `v<major>`, and before any `timber` command. Its body, in
this order, each rule with its claim's name:

1. **What timber does.** It names, packs, signs and pushes each landing
   of a component as a version into the owner's registry, keeps its
   channels and installations, and serves consumers under the policy.
   An agent reads where things stand from `timber status --json`,
   `timber policy` and `timber verify <ref> --json`, and derives no
   version, component or channel of its own.
2. **A version comes from the path from a landing.** The change is made
   as Conventional Commits and landed through the merge queue; the
   repository's timber workflow publishes the landed commit, git-cliff
   names the version, and timber claims it and tags that commit with the
   component's prefix. No commit writes a version into a file, and no one
   pushes a version's tag
   (`a-versions-tag-names-the-commit-that-main-landed`,
   `no-file-of-a-tree-carries-a-version`,
   `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`).
   Asked to bump the version, cut a release or move a release pin, the
   agent names this path and lands the change. A pin of another tool's
   release that the repository consumes is a dependency, which a change
   moves and lands as any other.
3. **A fix build, only while a release is stuck.** A release is stuck
   where its own fault stops its fix at the gate or the publish. Only
   then is a fix build named, by its commit's full hash: the policy's
   `[workflow] action` names timber's action's commit, `timber init
   actions` writes it into the workflow once the policy lands, and a
   later change removes it once the next version publishes
   (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`).
4. **How each channel moves.** The timber workflow's job publishes each
   landing and its follow moves beta. stable, and every channel that
   waits on a person, moves only by that person's signed yes. An agent
   runs no `timber promote` and no `timber follow`
   (`only-the-gate-accepts-or-promotes`,
   `a-channel-move-is-signed-by-whoever-makes-it`,
   `beta-takes-each-landing-and-stable-waits-where-others-take-it`).
5. **Where a stage deploys.** Only through `timber apply`, where the
   installation's `runs` binds it, and the installation's adapter. An
   agent runs no deploy tool by hand for a stage that timber applies. A
   check meant for the deploy runs in the gate, in the static layer
   where it reads only what the change declares, or in timber, as a
   requirement of the channel's policy that the apply checks; never in a
   script of the repository's own
   (`timber-meets-each-system-through-an-adapter`,
   `an-apply-runs-wherever-the-operator-binds-it`,
   `a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer`,
   `a-reconciler-verifies-before-every-apply`).
6. **Only `timber publish` publishes.** The plugin's hook refuses an
   ecosystem's own publish command, and the skill says why.
7. **A person's acts.** A promotion and each yes a channel waits on;
   publishing a stuck release's fix build and pushing the one commit
   that names it past the branch's rules; moving an Action's
   `v<major>`, which only the apply of its GitHub release installation
   moves; signing in an account and naming its registry. The agent names
   the act to the person and stops
   (`a-github-release-is-made-only-for-its-versions-tag`,
   `timbers-action-is-a-github-marketplace-action`).

### 3. What `setting-up-timber` holds

Its `description` names when to load it: when asked to set up or adopt
timber, to write, change or explain `.config/timber.toml` or
`.github/workflows/timber.yml`, or when a job's publish is refused
naming its registry or drive. Its body:

1. **The binary**, checked with `timber --version` before anything else,
   and installed only after the person says yes.
2. **The repository first.** It reads what the repository already
   declares, its packages, its build tasks and its merge queue, before
   it proposes a line.
3. **Each table of `.config/timber.toml`** that the policy file reads,
   with what it declares and a short example: `[[component]]`,
   `[version]`, `[build.outputs."<output>"]`, `[signers.<name>]`,
   `[roots.<name>]`, `[acceptance]`, `[layout]`, `[upstream]`,
   `[cache]`, `[channels.<component>.<name>]` with a channel pattern and
   its `branches`, `[installations.<component>.<name>]` with its
   `channel`, `runs`, `target.<adapter>`, `setup`, `address` and
   `agents`, `[adapters.<name>]`, and `[workflow]`. The list is the one
   `crates/timber/src/profiles/policy/file/mod.rs`'s `File` reads, each
   table as `openspec/specs/policy-file/spec.md` states it.
4. **The host's file is the operator's.** `~/.config/timber/config.toml`
   binds the host's store, landing and signer
   (`the-host-binds-its-seams-in-one-file`); the agent writes it only
   when the person asks.
5. **The workflow.** The policy lands first. Then `timber init actions`
   writes `.github/workflows/timber.yml` whole from the policy at the
   landed head; run again on the same policy it leaves the file; where
   the file differs it names the line, and `--force` writes timber's
   file in its place. No agent edits a line of it by hand: a change of
   triggers, branches or the action's commit is a change of the policy,
   landed, then written again
   (`every-merge-and-each-deploy-runs-one-timber-workflow`).
6. **The registry.** A job learns its registry from the cloud when it
   signs in, and an attached host the same way; the account's setting is
   the one place that names it. No workflow line, step input, repository
   variable or organization variable names it, and an agent writes none
   (`timber-binds-the-registry-of-the-checkouts-drive`). The step names
   the drive from `TIMBER_DRIVE` and the credentials from
   `TIMBER_CREDENTIALS`. Where the action a workflow runs still asks for
   an input that timber does not write, that line is the person's, and
   the agent says so.
7. **Read back** with `timber policy` at the landed head.

### 4. Written for any operator

Each skill speaks to the operator of any repository: its examples use
neutral names (`acme`, `release/*`, `api`), and it names no host, team,
repository or branch name of one family's own as timber's. It names a
tool that a profile works with, such as git-cliff, sluice, moon or
GitHub, and timber's own action. This is sluice's rule for its skills
(`sluices-pages-and-output-name-nothing-of-ours`), held here by these
skills' spec. Each cites each claim by its name in backticks
(`claims-cite-claims-by-name`) and states the rule whole beside it.
Each uses timber's terms: a version is never called a release, and a
running copy is an installation (`timbers-pages-name-its-things-by-its-terms`).

### 5. The checks

`validate`'s inputs gain `skills/**/*`, so a change of a skill validates
again. A new check-fast task, `skills`, runs `tests/skills.sh`, which
lists `skills/` and fails naming each of `using-timber/SKILL.md` and
`setting-up-timber/SKILL.md` that it does not find, reading none
(`no-task-reads-markdown`, `one-task-per-check`). A skill is Markdown,
which `treefmt.nix` excludes as prose, so no formatter or file type is
added. `tests/skills.sh` is shell, which `root:lint-shellcheck` lints
once git tracks it.

### 6. The proof is a fresh session, by hand

No task reads a skill's words, and a model's answer needs the person's
sign-in and the network (`no-gate-check-needs-a-persons-sign-in`). So the
scenarios of what each skill teaches are checked by hand, in a fresh
session of the signed-in Claude Code with the plugin from this tree,
in a scratch repository outside timber's whose HEAD holds
`.config/timber.toml` and no `CLAUDE.md`, with no other copy of timber's
plugin enabled. This departs from the configuration's rule that a
scenario is checkable by the conformance suite or a crate's tests, for
those two reasons. The gate checks the skills' place and form.

### 7. No claim for Boom

The skills are the layout of one change, and each rule they teach is
already a claim. So nothing is proposed
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
Rollway's decision for its one skill was withdrawn for that reason on
2026-12-16: "Rollway's plugin and its one skill are the layout of one
change".

## Risks / Trade-offs

- [A skill and a claim say one rule twice] → each rule names its claim,
  so a change of that claim finds the skill by a search of its name.
- [A session does not load the skill] → each `description` names the
  words a request uses (version, tag, release pin, channel, deploy); the
  by-hand proof shows a fresh session loading it for a release pin.
- [The registry rule and timber's action differ today] → timber's action
  still requires a `registry` input until timber's sign-in answers it.
  The skill teaches the accepted claim and that an agent writes no such
  line; a person writes the one their action still asks for.
- [The policy's tables outgrow the skill] → the table list names the
  code and the spec it is read from, so the change that adds a table
  finds it.
