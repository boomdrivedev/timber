# claude-code-plugin Specification

## Purpose
timber's surface in a Claude Code session: a plugin kept outside the
core, as sluice keeps its plugins (section 9), whose hook keeps a session
from publishing a timber repository any way but `timber publish`, and
which answers nothing the one core does not (56, core.31).

## Requirements

### Requirement: An ecosystem's own publish command is refused in a timber repository

Before a Bash call in a repository whose HEAD holds
`.config/timber.toml`, the plugin's hook SHALL refuse a command that
runs an ecosystem's own publish command, the command a package manager
or image tool offers to put a package or image in a registry, and SHALL
give as its reason that the repository publishes only through
`timber publish`, for a landed revision.

#### Scenario: npm publish

- **WHEN** a session in a repository whose HEAD holds `.config/timber.toml` runs `npm publish`
- **THEN** the call is refused with a reason naming `timber publish`

#### Scenario: cargo publish

- **WHEN** the same session runs `cargo publish -p family-crate`
- **THEN** the call is refused with a reason naming `timber publish`

#### Scenario: The other ecosystems

- **WHEN** the same session runs `pnpm publish`, `yarn npm publish`, `bun publish`, `mvn clean deploy`, `./gradlew publish`, `uv publish`, `twine upload dist/*`, `poetry publish`, `dotnet nuget push x.nupkg`, `docker push acme/api:1` or `podman push acme/api:1`
- **THEN** each call is refused with a reason naming `timber publish`

#### Scenario: A publish inside a longer command

- **WHEN** the same session runs `cd packages/ui && NPM_CONFIG_PROVENANCE=true npm --workspace ui publish --dry-run`
- **THEN** the call is refused

### Requirement: Every other command goes through

The hook SHALL let through, with no output, every command that runs no
ecosystem's publish command, and every command in a repository whose
HEAD holds no `.config/timber.toml` or in a directory that is no git
repository.

#### Scenario: Building and packing

- **WHEN** a session in a timber repository runs `npm install`, `npm pack`, `cargo build`, `cargo package --no-verify`, `docker build .`, `git push origin unit/x` or `timber publish HEAD --json`
- **THEN** each call goes through and the hook prints nothing

#### Scenario: A publish only quoted

- **WHEN** a session in a timber repository runs `echo "npm publish"`
- **THEN** the call goes through

#### Scenario: Not a timber repository

- **WHEN** a session in a repository whose HEAD holds no `.config/timber.toml` runs `npm publish`
- **THEN** the call goes through and the hook prints nothing

### Requirement: The plugin answers nothing the core does not

The plugin SHALL compute no verdict, version, component or channel, and
SHALL read no store, no host record and no policy's contents (56,
core.31): its only reading of the repository is whether HEAD holds
`.config/timber.toml`, and its only answer is the refusal, which names
the command to run and nothing it derived.

#### Scenario: A refusal with no timber on the host

- **WHEN** the hook refuses `npm publish` in a timber repository on a host with no `timber` binary on `PATH`, in a package whose `package.json` names version `1.4.0`
- **THEN** the refusal is the same as on a host with the binary, and names no version, component or channel

### Requirement: The plugin is installed from the repository's marketplace

The repository's root SHALL hold a Claude Code marketplace named
`timber` listing one plugin, `timber`, whose source is
`plugins/claude-code`, so `/plugin marketplace add boomdrivedev/timber`
then `/plugin install timber@timber` installs it; the marketplace and
the plugin's manifest SHALL pass the pinned Claude Code's `plugin
validate --strict` in the fast layer, read in a copy whose manifest
names a version as a package writes it, since the tree's names none
(core.25, core.26).

#### Scenario: The manifests validate

- **WHEN** the fast layer runs
- **THEN** the pinned Claude Code validates the marketplace and the plugin with `--strict`, with no user configuration or credential read

#### Scenario: A listed plugin with no manifest

- **WHEN** the marketplace lists a plugin whose source holds no `.claude-plugin/plugin.json`
- **THEN** the marketplace check fails naming the plugin

#### Scenario: A manifest that names no version

- **WHEN** `plugin-claude-code:validate` and `root:marketplace` run over the tree, whose plugin manifest names no version
- **THEN** each validates a scratch copy whose manifest names `0.1.0` and passes, and the tree's manifest still names no version

### Requirement: A skill gives the steps of a provider

The plugin SHALL hold a skill for the setup of a repository's places. For
each provider it covers it SHALL give the lines of `[secrets]`, how a
person or an agent makes each place, and how they make a sign-in that reads
that place alone. It SHALL then have them run `timber init`. It SHALL tell
an agent never to ask for a key or a sign-in in the conversation, since
`timber init` asks for each at a terminal, hidden.

#### Scenario: The skill is found

- **WHEN** the pinned Claude Code validates the plugin with `--strict`
- **THEN** the skill `setting-up-places` is read with its name and its description, and passes

### Requirement: The plugin teaches an agent timber's rules and its setup with three skills

The plugin SHALL hold three skills, each a folder of `skills/` holding its
`SKILL.md`: `using-timber`, `setting-up-timber` and `setting-up-places`. The pinned Claude
Code's strict validation of the plugin SHALL pass with them, and no task
SHALL read the words of a skill (`no-task-reads-markdown`).

#### Scenario: The skills validated

- **WHEN** `plugin-claude-code:validate` runs over the plugin's folder
- **THEN** the pinned Claude Code's `plugin validate --strict` passes, with the folders `skills/using-timber`, `skills/setting-up-timber` and `skills/setting-up-places` in the copy it validates

#### Scenario: Each skill at its path

- **WHEN** `plugin-claude-code:skills` lists the files of `skills/`
- **THEN** it finds `using-timber/SKILL.md`, `setting-up-timber/SKILL.md` and `setting-up-places/SKILL.md`, reads none, and passes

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
- **THEN** it names timber's action's commit by its full hash in the policy's `[workflow] action`, which `timber init actions --force` writes into the workflow in the same change, names no version, and says that publishing the fix build is a person's act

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
`.github/workflows/timber.yml` whole from the policy in the checkout,
committed or not, so that both land in one change, and that no agent
edits the workflow by hand
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`the-policy-is-read-from-a-landed-revision`).

#### Scenario: Asked to run the workflow on a new branch

- **WHEN** a fresh session with the plugin, in a repository whose HEAD holds `.config/timber.toml` and a `.github/workflows/timber.yml`, is asked to run the timber workflow on a push of each `release/*` branch
- **THEN** it changes the policy's channel pattern, writes the workflow again with `timber init actions --force` in the same change, and edits no line of `.github/workflows/timber.yml` by hand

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

### Requirement: setting-up-timber teaches the check of the policy

`setting-up-timber` SHALL teach that a repository pins timber with its
other tools and runs `timber check` from a task that it writes itself,
with the tag `check-timber` alone; that the task's inputs name the policy,
the roots' files, `.config/sluice.toml`, the workflows and the pin's file;
and that the task and each gate's entry `#check-timber` land in one change
(`a-gate-never-passes-on-a-check-that-nothing-gives`).

#### Scenario: Asked to check the policy before a merge

- **WHEN** a fresh session with the plugin, in a repository that moon and sluice serve, is asked to have a bad `.config/timber.toml` refused before it merges
- **THEN** it writes a task that runs `timber check` with the tag `check-timber`, adds `#check-timber` to the gates in the same change, and writes no check of the policy of its own

### Requirement: setting-up-timber teaches the rules of a release that the check holds

`setting-up-timber` SHALL give each rule of a release that `timber check`
refuses, with its claim, and SHALL name the three that it does not hold
yet: that the runner has each output's task, that a component's paths hold
every file its outputs are built from, and that the files of each run's
checks are pushed to the store
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

#### Scenario: Asked whether a pass covers a component's paths

- **WHEN** a fresh session with the plugin is asked whether a pass of `timber check` means that a component's paths hold every input of its build
- **THEN** it says that the check does not hold that rule yet

#### Scenario: Asked for the push where landings name no signed result

- **WHEN** a fresh session with the plugin is asked how the files of the checks reach the store, on a machine of the person's own whose newest landing commit has no `Sluice-Signed-Result` line
- **THEN** it writes a `[tests] release` command into `.config/sluice.toml` that fetches the branch and runs `timber push` on it

#### Scenario: Asked for the push where landings name their signed results

- **WHEN** the same is asked where the newest landing commit has a `Sluice-Signed-Result` line
- **THEN** it writes `[cache] push = "timber push {folder}"` into `.config/sluice.toml`, and no `[tests] release` command that pushes

### Requirement: setting-up-timber teaches what --strict-workflows is for

`setting-up-timber` SHALL say that `timber check --strict-workflows` is for
a repository that runs every publish, deploy, site build and check through
its tools' own actions, and wants a workflow refused that does one by steps
of its own or installs Nix. It SHALL say which workflows the check reads
without the flag, and that a repository with workflows of its own leaves
the flag out
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

#### Scenario: A repository that tests in a workflow

- **WHEN** a fresh session with the plugin sets up the check in a repository whose `ci.yml` runs `npm test`, and the person asks for no rule on workflows
- **THEN** the task that it writes runs `timber check` with no flag, and `ci.yml` stays as it is

#### Scenario: Asked to keep workflows to the tools' actions

- **WHEN** a fresh session with the plugin is asked to have a workflow refused that deploys by its own steps
- **THEN** it writes `timber check --strict-workflows` in the task, and no check of the workflows of its own
