# Proposal

## Why

timber's Claude Code plugin keeps a session from an ecosystem's own
publish command, and teaches it nothing else. An agent learns timber's
rules only from the brief of its session, and a brief loses rules
(`booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`).
So an agent asked to move a release pin can write the version into a
commit on main, edit `.github/workflows/timber.yml` by hand, name a
registry in a workflow, or deploy a stage by a script of the repository's
own: each breaks an accepted claim that it never read. sluice's, flume's,
boom's and crew's plugins each teach an agent their tool with skills.
timber's plugin teaches nothing.

Sources: `a-versions-tag-names-the-commit-that-main-landed@84732deab029`;
`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`;
`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`;
`timber-binds-the-registry-of-the-checkouts-drive@91e962547a77`.

## What Changes

- **`using-timber`**, a skill of the plugin: what timber does in a
  repository whose HEAD holds `.config/timber.toml`, and which acts are a
  person's. A version is named only by the path from a landing: the merge
  queue lands the commit, and timber's publish names the version and tags
  that commit, never a commit on main that names it. A fix build is named
  by its commit's hash, and only while a release is stuck. The timber
  workflow's follow moves beta, and stable, and every channel that waits
  on a person, moves only by that person's signed yes. A stage deploys
  only through `timber apply` and its installation's adapter, so a check
  meant for the deploy runs in the gate or in timber, never in a
  repository's own script. Promoting, publishing a fix build and moving an
  Action's `v<major>` are a person's acts.
- **`setting-up-timber`**, a skill of the plugin: the tables of
  `.config/timber.toml`; `timber init actions` writes
  `.github/workflows/timber.yml` whole from the policy at the landed
  head, and no agent edits that file by hand; a job learns its registry
  from the cloud at sign-in, so no workflow, input or variable names it.
- **Any operator.** Each skill cites each claim it rests on by its name,
  speaks to the operator of any repository, and names nothing of one
  family's own: no host, team, repository or branch name of theirs.
- **The plugin's checks.** Its strict validation reads the skills, and a
  test finds each skill at its path, reading none of its words
  (`no-task-reads-markdown`).
- **Its manifest, its marketplace entry, its README and the site's guide**
  name the two skills beside the hook.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `claude-code-plugin`: the plugin holds the skills `using-timber` and
  `setting-up-timber`, what each teaches, that each speaks to any
  operator and cites claims by name, and how the plugin's checks find and
  validate them.

## Impact

- `plugins/claude-code/skills/using-timber/SKILL.md` and
  `plugins/claude-code/skills/setting-up-timber/SKILL.md`, new.
- `plugins/claude-code/tests/skills.sh`, new, and
  `plugins/claude-code/moon.yml`: the task `skills`, and `skills/**/*`
  among `validate`'s inputs.
- `plugins/claude-code/.claude-plugin/plugin.json`'s description,
  `.claude-plugin/marketplace.json`'s entry, `plugins/claude-code/README.md`.
- `site/src/content/docs/guides/claude-code.mdx`.
- No crate, schema, event, store or command changes.

## Out of scope

- **A kind's stages loading the skills.** A stage of a flume kind names
  the skills its agent loads, as `timber:using-timber`; crew's kinds take
  them in a change of crew's.
- **timber's flake giving the plugin** beside `timber` at one revision
  (`plugins-come-from-the-tools-flake`). The flake gives no plugin today;
  a later change of the flake carries it with its skills.
- **A job's sign-in that answers its registry.** The skill teaches the
  accepted claim. timber's action still takes a `registry` input until
  timber's sign-in answers the registry, which waits on its own change of
  timber and timber-action
  (`timber-binds-the-registry-of-the-checkouts-drive`). Until then that
  line is the one a person writes, and the skill says an agent never
  writes it.
- **The session's opening lines and the `/timber` pane** the guide
  describes read timber's answers; they wait on a later change of the
  plugin.
