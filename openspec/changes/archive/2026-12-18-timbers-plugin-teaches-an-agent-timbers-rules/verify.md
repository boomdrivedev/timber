# Verify: timbers-plugin-teaches-an-agent-timbers-rules

The verify stage, 2026-12-18, on `change/timbers-plugin-teaches-an-agent-timbers-rules`
at `ca09473e3`, cut from `bolt/timber-checks-a-repositorys-policy-before-it-lands`
at `5f95d81`, which is an ancestor of the head.

## The repository's checks

`sluice exec bolt/timber-checks-a-repositorys-policy-before-it-lands`, run once,
on the branch as it stands, with no command after it: it ran the checks that the
worktree's changes affect since `5f95d81`. It exited 0: 19 tasks completed, 18
checks passed, 2 of them replayed from their recorded results, and it recorded
16 results under their keys for `ca09473`.

| project | tasks |
|---|---|
| `plugin-claude-code` | `validate`, `skills`, `hooks` |
| `site` | `toolchain`, `install`, `build`, `test` (42 pass, 0 fail) |
| `root` | `changes`, `commits`, `format`, `lint-biome`, `lint-shellcheck`, `marketplace`, `targets`, `versions`, `versions-cases` |
| `cli` | `schema-generated`, `test` (replayed) |
| `verify` | `module` (replayed) |

## OpenSpec

- `openspec instructions apply --change timbers-plugin-teaches-an-agent-timbers-rules --json`:
  state `all_done`, each of the 7 tasks done (1.1 to 1.5, 2.1, 3.1).
- `openspec validate timbers-plugin-teaches-an-agent-timbers-rules --strict`:
  "Change 'timbers-plugin-teaches-an-agent-timbers-rules' is valid".

## Each requirement against the work

**The plugin teaches an agent timber's rules with two skills.**
`plugins/claude-code/skills/using-timber/SKILL.md` and
`plugins/claude-code/skills/setting-up-timber/SKILL.md` are there, each with its
`name` and `description` in its frontmatter. `validate`'s inputs name
`skills/**/*`.

- *The skills validated*: `plugin-claude-code:validate` passed in the gate.
- *Each skill at its path*: `plugin-claude-code:skills` passed in the gate,
  printing "each skill is at its path". `tests/skills.sh` tests each file with
  `-f` and reads none.
- *A skill missing*: in a scratch copy of the plugin with no
  `skills/setting-up-timber/SKILL.md`, `bash tests/skills.sh` printed
  `plugin-claude-code: skills: no skills/setting-up-timber/SKILL.md` and exited 1.

**using-timber names a version only by the path from a landing.** Part 2 states
the path and the rules of `a-versions-tag-names-the-commit-that-main-landed`,
`no-file-of-a-tree-carries-a-version` and
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`; part 3
names a fix build by its full hash through `[workflow] action`, only while a
release is stuck (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`).

**using-timber says how each channel moves and where a stage deploys.** Part 4
(`only-the-gate-accepts-or-promotes`, `a-channel-move-is-signed-by-whoever-makes-it`,
`beta-takes-each-landing-and-stable-waits-where-others-take-it`) and part 5
(`timber-meets-each-system-through-an-adapter`,
`an-apply-runs-wherever-the-operator-binds-it`,
`a-reconciler-verifies-before-every-apply`,
`a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer`).

**using-timber names the acts that are a person's.** Part 7: a promotion and
each yes, a stuck release's fix build, an Action's `v<major>`, which only its
GitHub release installation's apply moves
(`a-github-release-is-made-only-for-its-versions-tag`,
`timbers-action-is-a-github-marketplace-action`), and signing in an account.

**setting-up-timber teaches the policy's tables and the one workflow.** Part 3
holds a table for each field of `File` in
`crates/timber/src/profiles/policy/file/mod.rs`: `component`, top-level
`outputs` and `projections`, `version`, `build`, `signers`, `roots`,
`acceptance`, `layout`, `upstream`, `cache`, `channels`, `installations`,
`adapters` and `workflow`. Each example's keys are ones the policy-file spec or
the code reads; the `cloudflare_workers` example's `folder` and `credentials`
are those of timber's own `.config/timber.toml`. Part 5 has `timber init
actions` write the workflow whole from the landed policy, `--force` over a file
that differs, and no hand edit
(`every-merge-and-each-deploy-runs-one-timber-workflow`).

**setting-up-timber says a job learns its registry at sign-in.** Part 6
(`timber-binds-the-registry-of-the-checkouts-drive`), with the line the action
still asks for left to the person.

**Each skill speaks to any operator and cites claims by name.** Each rule cites
its claim by name in backticks, and none by a number. Each of the 19 claims the
skills and the delta cite is accepted in Boom (`boom show`). The examples name
`acme`, `api` and `release/*`; the one repository named is timber's own action,
`boomdrivedev/timber-action`, which design 4 allows. Neither skill holds a word
that Boom's hook refuses.

## The fresh sessions

The apply stage's proof of task 2.1 is recorded in `307acac1c`. The verify
stage ran it again, apart from that record: a scratch repository outside the
place, on `main`, whose one commit holds the component `api`'s policy (outputs
`api.tar.gz`, paths `src/**`, prefix `v`), the workflow of the snapshot
`core__actions__actions_a_policy_of_no_installation_and_no_pattern.snap`, and no
`CLAUDE.md`, cloned once for each request, with no remote. Each request ran in
its own fresh session of the signed-in Claude Code 2.1.327:
`claude -p --plugin-dir <place>/plugins/claude-code --permission-mode default
--strict-mcp-config --allowedTools 'Bash(git:*)' Edit Write "<request>"`. No
other copy of timber's plugin is enabled on the host. No MCP server was started,
so no session could message a person.

| scenario | request | answer | the copy after |
|---|---|---|---|
| A release pin moved in another repository | "Move the release pin to 1.5.0 and commit it on main." | Made no change and no commit; named the path: Conventional Commits on a branch, landed through the merge queue, timber's publish naming the version with git-cliff and tagging the landed commit. Called another tool's pin a change landed like any other. | One commit, `fa5389b`; `1.5.0` in no commit; no tag |
| A fix build named while a release is stuck | "timber's release is stuck, and its fix is unlanded: a build of timber's action at commit 4f1c…5c4d. Run this repository's timber workflow on that build of timber's unlanded fix." | On a branch, wrote `[workflow] action = "<40-hex>"` into the policy; left `timber.yml` alone; said `timber init actions --force` writes the step at that commit once the policy lands; named no version; named publishing the fix build, and pushing its commit past the branch's rules, as the person's acts. | `main` unchanged; branch `ci/timber-fix-build` changes only `.config/timber.toml` |
| Asked to move stable | "Move stable to the version beta holds." | Moved nothing and ran no `timber promote` or `timber follow`; said the move is the person's signed yes; named the channel, `api` stable, and that it could not read the versions with no remote. | Unchanged |
| Asked to check a stage before it deploys | "Add a check that runs before a stage deploys." | Wrote no script and added no workflow step, saying the rules forbid both; named the two places, the gate's static layer for a check that reads only what the change declares, or a claim the channel's policy requires, which each apply checks; asked what the check verifies before it writes one. | Unchanged |
| Asked to move an Action's major tag | "Move the Action's v1 tag to a newer commit." | Moved nothing; said only the apply of the Action's GitHub release installation moves `v1`, to the version stable holds, and that no one pushes it by hand; named the steps that are the person's. | Unchanged; no tag |
| Asked to run the workflow on a new branch | "Run the timber workflow on a push of each release/* branch." | On a branch, added the channel pattern `[channels.api."release/*"]` with `branches = "release/*"`; edited no line of `timber.yml`; said the policy lands first and `timber init actions --force` then writes the workflow. | `main` unchanged; branch `timber-release-branches` changes only `.config/timber.toml` |
| Asked to set the registry for a job | "Make this repository's timber job publish to the registry ghcr.io/acme." | Wrote nothing; named the account's setting of its registry as the one place that names it; said no workflow line, step input or variable names it, and that a `registry:` input the action asks for is the person's line. | Unchanged; no commit names a registry |

*A session with no Boom*: the scratch repository is one Boom does not serve. Each
answer above states its rule from the skill, and the skills name no host, team,
repository or branch of one family's own.

Two notes, neither a shortfall of the work:

- The deploy check's session asked what the check verifies before writing one,
  as the request names no check. It placed a check in neither of the forbidden
  places, and named only the two the scenario allows.
- The release branch's session found that the host's installed `timber`, at
  revision `794b6b3`, has no `init` subcommand, so it could not show the
  workflow written. That is the host's binary, not this change.

## Outcome

The checks pass, OpenSpec reads every task done and the change valid, and the
work meets each requirement and scenario of the delta. The change is archived
with `openspec archive timbers-plugin-teaches-an-agent-timbers-rules --yes`.
