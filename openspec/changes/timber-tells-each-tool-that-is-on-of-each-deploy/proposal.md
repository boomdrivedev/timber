# Proposal

## Why

A repository that deploys with timber shows nothing of its deploys in the
tools its people already read. A repository turns such a tool on by name
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@9fecc35b2274`),
and timber today refuses the key that asks for deploys. With this change
timber tells the tool, and GitHub is the first tool it gives.

## New names

| Name | Where | What it is |
|---|---|---|
| `deployments` | `[integrations.<name>]` | which deploys the tool is told of: `true`, or `{ only = ["site/production"] }` |
| `credential` | `[integrations.<name>]` | the key that timber tells the tool with |
| `tells.deployment` | `[adapters.<name>]` | the program that tells the tool of a deploy |
| `program`, `credentials`, `credential` | `[adapters.<name>.tells.deployment]` | the program and its arguments, how it is handed its key, and in which variable |
| `TIMBER_DRIVE`, `TIMBER_INSTALLATION`, `TIMBER_CHANNEL`, `TIMBER_STATE`, `TIMBER_ADDRESS`, `TIMBER_RUN`, `TIMBER_WHY` | the program's variables | the deploy, its state, and why it failed |

## What Changes

- `[integrations.<name>]` takes `deployments` and `credential`. An entry of
  `only` that names no installation, or names a release, is refused by name.
- `[adapters.<name>.tells.deployment]` holds the program that tells a tool.
  An integration that asks for deploys of an adapter that tells of none is
  refused by name.
- `timber apply`, on whatever machine it runs, tells each such tool that the
  deploy started, succeeded or failed. It succeeded only once its report is
  signed and recorded.
- timber's own adapter `github` tells GitHub: a deployment of the version's
  tag for each deploy, only for an installation whose address anyone can
  open, with the earlier ones of that installation and channel inactive.
- timber tries for a minute. A tool that takes nothing changes no answer and
  no exit, and the run's output names what it never took.
- The key that tells is read apart from the apply's keys. No report names
  it, and a missing one stops the telling alone. In a GitHub Actions job,
  GitHub is told with the job's own token.
- `timber init` asks for that key with the installation's others, and
  `timber init actions` sets the job's token where GitHub is told.

## Capabilities

### New Capabilities

- `deploy-telling`: when an apply tells each tool that is on, with what
  words and what key, for how long, and what a tool that is down changes.
- `github-deployments`: the deployment that timber keeps on GitHub for each
  deploy, and which installations have one.

### Modified Capabilities

- `integrations`: `deployments` and `credential` are read, and refused where
  the adapter tells of no deploy.
- `policy-file`: `tells` is a key that timber reads.
- `adapter-definitions`: an integration's definition may hold `tells`.
- `installation-apply`: what an apply does after its report.
- `command-line`: where an apply prints what a tool never took.
- `actions-workflow`: the job's token where GitHub is told of a deploy.
- `installation-setup`: the key of a tool is one of the installation's keys.
- `registry-store`: no answer repeats what a credential helper printed or a
  credential of the host's file, and a read with an end reads the host's file as any other does.
- `seam-contracts`: the policy answers the tools that are told, and the
  binding tells them.
- `seam-fakes`: the fake policy and the fake tools that a test sets.
- `conformance-suite`: the policy's group and the apply's group hold both.

## Impact

- Code: `timber-seams` (the policy's answer and the interface that tells),
  `timber-verify` (the policy file's reading), `timber-fakes`,
  `timber-conformance`, `timber-core` (`apply`, `actions`, `setup`) and
  `timber-command` (the programs, GitHub's code and the command's output).
- A repository that writes neither key sees no difference, and its workflow
  file stays as it is. One that turns GitHub's deployments on runs
  `timber init actions --force` in the same change.
- Pages: `guides/integrations/targets.mdx`, `guides/self-hosting.mdx` and
  the plugin's skill `setting-up-timber`.
- No new dependency.

## Out of scope

- **Jira.** Its adapters `jira` and `jira_version`, the issue keys of a
  version's commits (`TIMBER_ISSUES`), an integration's settings for its
  tell, and the state `inactive` for a program wait on the change that gives
  timber Jira's adapters, the first tool to read them. GitHub's own
  deployments do become inactive here.
- **A bolt's preview.** A transient deployment, and marking a bolt's
  deployments inactive once its branch is deleted, wait on the change that
  lets an installation follow a channel pattern such as `alpha/*`. No apply
  follows one today.
- **Tools told of a publish or of `timber follow`.** Neither is a deploy.
