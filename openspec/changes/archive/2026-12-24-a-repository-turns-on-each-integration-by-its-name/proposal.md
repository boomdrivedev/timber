# Proposal

## New names

- `[integrations.<name>]`: the table that turns on a tool, such as
  `[integrations.github]`. Its keys are `on`, `adapter` and `runs`. The
  table `releases` holds one table for each component.
- `[integrations.<name>.releases.<component>]`: the installation that makes
  that tool's release of each version of the component.
- `release`: in an adapter's definition, the adapter that an integration's
  release tables install, such as `github_release`.
- `files`: in a GitHub release's table, the outputs that the release
  carries, in place of `assets`.
- `TIMBER_GITHUB_TOKEN`: the name of the job's own token for a GitHub
  release whose table names no `credential`.

## Why

A repository that wants a GitHub release of each version declares an
installation by hand, with its target, its credential and what runs it.
The accepted decision
`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@9fecc35b2274`
has a repository turn on a tool by its name instead. timber refuses
`[integrations]` today as a setting that it does not know yet.

## What Changes

- **A table turns on a tool.** The name is an adapter's, or any name beside
  `adapter = "<adapter>"`. `on = false` turns off its releases, keeps its
  settings, and is to turn off its deploys once timber tells of any.
- **Each release table is an installation**, named by its component and its
  integration, such as `cli/github`. The adapter that the tool's definition
  names in `release` applies it. timber follows, signs, shows and runs it
  again as each installation.
- **GitHub's adapter** is timber's own definition. It makes a GitHub release
  of each version that the table's channel takes, in GitHub Actions unless
  the table says otherwise, with the files that the table lists. In a job
  the table needs no `credential`.
- **Refusals by name**: an integration that asks for what its adapter does
  not give, and a release whose name an installation has.
- **Where it is read**: the tables at the default branch's landed head, and
  a release's files at the version's judging revision.
- **BREAKING: `files` takes the place of `assets`** in the `github_release`
  adapter. A `target.github_release` that a repository wrote with `assets`
  still reads. A host's or a repository's own definition with
  `code = "github_release"` renames the setting.

## Capabilities

### New Capabilities

- `integrations`: the tables that turn a tool on and off, what each adapter
  gives an integration, and each release table read as an installation.

### Modified Capabilities

- `policy-file`: `[integrations]` is read and held to its keys; an
  installation is also declared by a release table; a definition may name
  `release`; a GitHub release's `assets` is read as `files`.
- `adapter-definitions`: a definition that names `release` is an
  integration's, and no installation's target.
- `github-release-target`: the table's `files`, empty where it names none,
  and a `credential` that a job's table may leave out.
- `installation-credentials`: the job's token of a release that names no
  credential.
- `actions-workflow`: the job sets that token's name.
- `seam-contracts`: what the GitHub release target answers of its table.

## Impact

- `timber-verify` (the policy's reader and timber's own definitions of
  integrations), `timber-core` (the job's token), `timber` (the
  `github_release` definition and code, and the reader of definitions).
- The site's pages on targets and on self-hosting, and the skill
  `setting-up-timber`.
- No command, seam operation, stored record or dependency is new.

## Out of scope

- **Telling a tool of deploys.** `deployments` and an integration's
  `credential` are refused until the change that builds
  `[adapters.<name>.tells.deployment]`.
- **Jira's adapters**, `jira` and `jira_version`, which wait on their own
  change.
- **A checksum file beside each file of a release**, which waits on the rule
  for it. The design leaves its place and builds none.
- **Our repositories' own policies.** Each changes once the timber that its
  workflow runs holds this change, timber's own first.
- **The end of the old way to name a GitHub release.** The change that takes
  `target.github_release` in an `[installations]` table, and the reading of
  `assets`, from timber's code waits until each of our repositories has
  changed.
