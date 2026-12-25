# Proposal

## Why

A team that plans in Jira cannot see there which version carries an issue, or
where that version runs. timber holds both facts: the commits of each version,
and each deploy. A repository turns such a tool on by name
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@9fecc35b2274`),
and Jira is the second tool that timber gives.

## New names

| Name | Where | What it is |
|---|---|---|
| `jira` | `[integrations.jira]` | timber's own adapter for Jira Cloud |
| `site` | `[integrations.jira]` | the address of the Jira site, `https://acme.atlassian.net` |
| `jira_version` | the target of each release of `jira` | the adapter that makes a version in a Jira project |
| `project` | `[integrations.jira.releases.<component>]` | the key of the Jira project, `SHOP` |
| `TIMBER_ISSUES` | the variables of a program that tells a tool | the issue keys that the version's commits name |

## What Changes

- timber finds the issues of a version: the keys, such as `SHOP-142`, in the
  messages of the commits that its notes were rendered from.
- The adapter `jira_version` makes each version that a release's channel takes
  a released version of a Jira project, and ties it to those issues. It marks
  the newer versions unreleased when the channel moves back.
- The adapter `jira` tells Jira of each deploy, with its installation and the
  same issues.
- A version whose commits name no issue is not sent, nor is a deploy of an
  installation with no address. The run says so.
- Each adapter reads what Jira holds before it writes, so a second run changes
  nothing.
- A program that tells another tool gets the issue keys in `TIMBER_ISSUES`.
- The tests run against a stand-in for Jira's service, and the guide says how a
  repository turns Jira on.

## Capabilities

### New Capabilities

- `version-issues`: which issues a version has, and what timber answers where
  it cannot read the version's commits.
- `jira-version-target`: the version that timber keeps in a Jira project for
  each version that a channel takes.
- `jira-deployments`: what timber tells Jira of each deploy, and which deploys
  it leaves out.

### Modified Capabilities

- `integrations`: timber gives the adapter `jira`, and an integration's table
  holds the settings that its tell takes.
- `deploy-telling`: a program that tells a tool gets the issue keys.
- `installation-apply`: the version that an apply hands over carries its
  issues.
- `seam-contracts`: a tool's settings, a deploy's number, a version's issues
  and a report's note.
- `seam-fakes`: a note that a test sets.
- `conformance-suite`: an apply's group holds the issues.
- `host-bindings`: `jira_version` is bound beside timber's other targets.
- `command-line`: an apply prints the note of its target.

## Impact

- Code: `timber-seams`, `timber-verify` (the policy file's reading),
  `timber-core` (the issues, `apply`), `timber-fakes`, `timber-conformance`
  and `timber-command` (Jira's client, the target, the telling, the answer).
- timber sends requests to two places that it did not reach before, and only
  where a repository turns Jira on: the site that the policy names, and
  `api.atlassian.com`.
- Pages: `guides/integrations/targets.mdx`, `guides/self-hosting.mdx` and the
  plugin's skill `setting-up-timber`.
- No new dependency. A repository that does not name `jira` sees no difference
  but `TIMBER_ISSUES`.

## Out of scope

- **The state `inactive` for a program that tells a tool.** Jira has no such
  state. It waits on the change that lets an installation follow a channel
  pattern such as `alpha/*`, whose deploys end with their branch.
- **Jira Data Center and Jira Server.** They take no deploys of this form. They
  wait on a change of their own, once a repository asks for one.
- **An issue's status and comments.** timber moves no issue and writes no
  comment. No change is planned.
- **A live check against a real Jira site.** It needs a person's site and
  credentials, and waits on a change that adds one beside the other live
  checks. Until then no test shows that Jira itself takes these requests.
