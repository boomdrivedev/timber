# Proposal

## Why

A team that plans in Jira cannot see there which version carries an issue, or
where that version runs. timber holds both facts: the commits of each version,
and each deploy. A repository turns such a tool on by name
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@2e9ed38abb8b`),
and Jira is the second tool that timber gives.

## New names

| Name | Where | What it is |
|---|---|---|
| `jira` | `[integrations.jira]` | timber's own adapter for a Jira Cloud site |
| `site` | `[integrations.jira]` | the address of the Jira site |
| `jira_version` | the target of each release of `jira` | the adapter that keeps a version in a Jira project |
| `project` | `[integrations.jira.releases.<component>]` | the key of the Jira project, such as `SHOP` |
| `TIMBER_ISSUES` | the variables of a program that tells a tool | the issue keys that the version's commits name |
| `inactive` | `TIMBER_STATE` of a program that tells a tool | the state of the version before, once a newer one runs |
| `note` | what runs, in the answer of `timber apply --json` | a line that says what the target did not do |

`site`, `project`, version, released, fix version, issue and deployment are
Jira's own words.

## The settings

```toml
[integrations.jira]
site        = "https://acme.atlassian.net"
runs        = { ci = "github-actions" }   # what makes its releases
deployments = true                        # tell Jira of each deploy
credential  = "JIRA_DEPLOYS"              # <client id>:<client secret>

[integrations.jira.releases.cli]
channel    = "stable"
project    = "SHOP"
credential = "JIRA_VERSIONS"              # <email>:<API token>
```

Either half stands without the other: a repository that wants no deploys in
Jira leaves out `deployments` and its `credential`, and one that wants no
versions leaves out the release tables and `runs`.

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
- A second run changes nothing. `jira_version` reads what Jira holds before it
  writes. Jira lets the credential for deploys send and not read, so `jira`
  names each deployment by the move that it deploys, and Jira keeps one for it.
- A program that tells another tool gets the issue keys in `TIMBER_ISSUES`.
- Once a newer version of the same installation and channel succeeded, that
  program is told `inactive` for the version before.
- The tests run against a stand-in made from the examples of Jira's
  documentation, and the guide says how a repository turns Jira on.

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
- `deploy-telling`: a program that tells a tool gets the issue keys, and the
  state `inactive` for the version before.
- `installation-apply`: the version that an apply hands over carries its
  issues.
- `seam-contracts`: a tool's settings, a deploy's number, a version's issues,
  the version before and a report's note.
- `seam-fakes`: a note that a test sets.
- `conformance-suite`: an apply's group holds the issues and the version
  before.
- `host-bindings`: `jira_version` is bound beside timber's other targets.
- `command-line`: an apply prints the note of its target.

## Impact

- Code: `timber-seams`, `timber-verify` (the policy file's reading),
  `timber-core` (the issues, `apply`), `timber-fakes`, `timber-conformance`
  and `timber-command` (Jira's client, the target, the telling, the answer).
- The registry's client and Jira's share one function that holds back an answer
  which repeats a credential. What the registry's client says stays as it is.
- timber sends requests to two places that it did not reach before, and only
  where a repository turns Jira on: the site that the policy names, and
  `api.atlassian.com`.
- Pages: `guides/integrations/targets.mdx`, `guides/self-hosting.mdx` and the
  plugin's skill `setting-up-timber`.
- No new dependency. A repository that does not name `jira` sees no difference
  but `TIMBER_ISSUES` and `inactive`, and those only in a program that tells a
  tool of deploys.

## Out of scope

- **`inactive` for a bolt's channel once its branch is deleted.** It waits on
  the change that lets an installation follow a channel pattern such as
  `alpha/*`, whose deploys end with their branch.
- **Jira Data Center and Jira Server.** They take no deploys of this form. They
  wait on a change of their own, once a repository asks for one.
- **An issue's status and comments.** timber moves no issue and writes no
  comment. No change is planned.
- **A live check against a real Jira site.** It needs a person's site and
  credentials, and waits on a change that adds one beside the other live
  checks. Until then no test shows that Jira itself takes these requests.
