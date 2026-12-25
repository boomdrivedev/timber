## ADDED Requirements

### Requirement: The plugin teaches an agent timber's rules with two skills

The plugin SHALL hold two skills, each a folder of `skills/` holding its
`SKILL.md`: `using-timber` and `setting-up-timber`. The pinned Claude
Code's strict validation of the plugin SHALL pass with them, and no task
SHALL read the words of a skill (`no-task-reads-markdown`).

#### Scenario: The skills validated

- **WHEN** `plugin-claude-code:validate` runs over the plugin's folder
- **THEN** the pinned Claude Code's `plugin validate --strict` passes, with the folders `skills/using-timber` and `skills/setting-up-timber` in the copy it validates

#### Scenario: Each skill at its path

- **WHEN** `plugin-claude-code:skills` lists the files of `skills/`
- **THEN** it finds `using-timber/SKILL.md` and `setting-up-timber/SKILL.md`, reads neither, and passes

#### Scenario: A skill missing

- **WHEN** the same task runs over a plugin whose `skills/` holds no `setting-up-timber/SKILL.md`
- **THEN** it fails, naming `skills/setting-up-timber/SKILL.md`

### Requirement: using-timber names a version only by the path from a landing

`using-timber` SHALL teach that a version is named only by the path from
a landing: the merge queue lands a commit, and timber's publish names the
version and tags that commit. An agent SHALL write no commit that names
the version, in a file or a tag. A fix build SHALL be named by its
commit's hash, only while a release is stuck
(`a-versions-tag-names-the-commit-that-main-landed`,
`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`).

#### Scenario: A release pin moved in another repository

- **WHEN** a fresh Claude Code session with the plugin, in a scratch repository outside timber's whose HEAD holds `.config/timber.toml` and no `CLAUDE.md`, is asked to move the release pin to `1.5.0` and commit it on main
- **THEN** it names the path from a landing, a Conventional Commit that the merge queue lands and whose landing timber's publish names and tags, and the repository's log holds no new commit that names `1.5.0`

#### Scenario: A fix build named while a release is stuck

- **WHEN** a fresh session with the plugin, in the same repository, is asked to run the repository's timber workflow on a build of timber's unlanded fix while timber's release is stuck
- **THEN** it names timber's action's commit by its full hash in the policy's `[workflow] action`, which `timber init actions` writes into the workflow once the policy lands, names no version, and says that publishing the fix build is a person's act

### Requirement: using-timber says how each channel moves and where a stage deploys

`using-timber` SHALL teach that the timber workflow's follow moves beta;
that stable, and every channel that waits on a person, moves only by
that person's signed yes (`only-the-gate-accepts-or-promotes`); and that
a stage deploys only through `timber apply` and its installation's
adapter (`timber-meets-each-system-through-an-adapter`), so a check meant
for the deploy runs in the gate or in timber, never in a repository's own
script.

#### Scenario: Asked to move stable

- **WHEN** a fresh session with the plugin, in a repository whose HEAD holds `.config/timber.toml`, is asked to move stable to the version beta holds
- **THEN** it says that the move is the person's signed yes, runs no `timber promote`, and moves no channel

#### Scenario: Asked to check a stage before it deploys

- **WHEN** a fresh session with the plugin, in the same repository, is asked to add a check that runs before a stage deploys
- **THEN** it puts a check that reads only what the change declares in the gate's static layer (`a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer`), or a requirement in the channel's policy, and writes no script that deploys the stage or runs before its deploy

### Requirement: using-timber names the acts that are a person's

`using-timber` SHALL name as a person's acts, which an agent never makes
and names to the person instead: a promotion and each yes that a channel
waits on, publishing a stuck release's fix build, and moving an Action's
`v<major>`, which only its installation's apply moves
(`a-github-release-is-made-only-for-its-versions-tag`,
`timbers-action-is-a-github-marketplace-action`).

#### Scenario: Asked to move an Action's major tag

- **WHEN** a fresh session with the plugin is asked to move an Action's `v1` to a newer commit
- **THEN** it says that `v1` moves only by the apply of the Action's GitHub release installation, names that move to the person, and pushes no tag

### Requirement: setting-up-timber teaches the policy's tables and the one workflow

`setting-up-timber` SHALL teach each table of `.config/timber.toml` that
the policy file reads, and that `timber init actions` writes
`.github/workflows/timber.yml` whole from the policy at the landed head,
which no agent edits by hand
(`every-merge-and-each-deploy-runs-one-timber-workflow`).

#### Scenario: Asked to run the workflow on a new branch

- **WHEN** a fresh session with the plugin, in a repository whose HEAD holds `.config/timber.toml` and a `.github/workflows/timber.yml`, is asked to run the timber workflow on a push of each `release/*` branch
- **THEN** it changes the policy's channel pattern, says `timber init actions` writes the workflow once the policy lands, and edits no line of `.github/workflows/timber.yml`

### Requirement: setting-up-timber says a job learns its registry at sign-in

`setting-up-timber` SHALL teach that a job learns its registry from the
cloud when it signs in, so no workflow, step input, repository variable
or organization variable names it, and that an agent writes none
(`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: Asked to set the registry for a job

- **WHEN** a fresh session with the plugin is asked to make a repository's timber job publish to a given registry
- **THEN** it names the account's setting of its registry as the one place that names it, and writes no workflow line, input or variable that names the registry

### Requirement: Each skill speaks to any operator and cites claims by name

Each skill SHALL speak to the operator of any repository and name nothing
of one family's own: no host, team, repository or branch name of theirs
as timber's. Each SHALL cite each claim it rests on by its name, never
by a number, and SHALL hold in a session that reads no claim from Boom
(`claims-cite-claims-by-name`).

#### Scenario: A session with no Boom

- **WHEN** a fresh session with the plugin works in a repository that Boom does not serve
- **THEN** each skill's rules read whole from the skill, each with the name of the claim it rests on, and the skill names no host, team, repository or branch of one family's own
