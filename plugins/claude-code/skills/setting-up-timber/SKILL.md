---
name: setting-up-timber
description: Set timber up in a repository, writing its policy `.config/timber.toml` and the one workflow `.github/workflows/timber.yml` that timber writes from it. Use when asked to set up or adopt timber, to write, change or explain `.config/timber.toml` or `.github/workflows/timber.yml`, to run the timber workflow on more branches, or when a job's publish is refused naming its registry or its drive. Load using-timber for the rules of every session.
---

# Setting up timber

A repository is set up for timber by two files. `.config/timber.toml` is
the policy, which you write. `.github/workflows/timber.yml` is the
workflow, which timber writes from the policy in the checkout. Both go
into one change and land together through the merge queue. Each rule
below names, in backticks, the claim it rests on, and states the rule
whole.

## 1. The binary

Run `timber --version` before anything else. Where it fails, show the
person how you would install timber, from timber's flake or from the
archive for the host's system, and install it only after they say yes.

## 2. The repository first

Read what the repository already declares before you propose a line:

- its packages, and which of them its ecosystem marks public;
- its build tasks, such as moon's, and the file each task's outputs
  make;
- its merge queue, the branches it lands, and the checks each branch's
  gate requires;
- its Conventional Commits, and the tags it already carries, which give
  a component's prefix.

Then propose the file, show it to the person, and ask what to change.

## 3. The tables of `.config/timber.toml`

timber reads the policy from the file at a landed revision. Two commands
alone read the file in the checkout, committed or not: `timber check`
and `timber init actions` (`the-policy-is-read-from-a-landed-revision`).
Where the file writes none, the channels beta and stable, the policy for
a layout and `[cache]` are timber's givens.

**`[[component]]`.** Each component: its `name`, its `outputs`, the
`paths` whose changes make a version of it, the `prefix` of its tags,
and `projections`, the ecosystem each output is packed in, such as
`file`, `npm`, `cargo` or `image`. No two components share a prefix.

```toml
[[component]]
name = "api"
outputs = ["api.tar.gz"]
paths = ["src/**"]
prefix = "v"
projections = { "api.tar.gz" = "file" }
```

`withdrawn` lists the component's versions that no channel may move to, each
with why, such as `{ version = "1.0.0", reason = "Published by mistake." }`.
timber reads the list on the default branch alone. A withdrawn version stays
published, and a channel already at it stays there
(`a-withdrawn-version-stays-published-and-no-channel-moves-to-it`).

A repository of one component may declare no `[[component]]`, and write
`outputs = [...]`, `[projections]` and `[version] prefix` at the top
level instead. Then every path is that component's.

**`[version]`.** The rule git-cliff names each version by: `prefix`,
`initial`, `prerelease`, `features_always_bump_minor` and
`breaking_always_bump_major`. A breaking change bumps the minor version,
never the major, while the major version is 0, so
`breaking_always_bump_major = true` and
`features_always_bump_minor = false` are refused
(`a-breaking-change-bumps-the-minor-version-while-the-major-is-0`).

```toml
[version]
features_always_bump_minor = true
breaking_always_bump_major = false
```

**`[build.outputs."<output>"]`.** The build task that makes an output,
which the gate requires, so the publish takes what the gate built.

```toml
[build.outputs."api.tar.gz"]
task = "api:dist"
```

**`[signers.<name>]`.** One signer: exactly one key that it is verified
by, such as `ssh` for a host's key, `workflow` for a CI job's workflow
identity or `key` for a person under a root; `kinds`, the claims it
may make; and `checks`, the checks it may claim a verdict of.

```toml
[signers.main]
workflow = "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[signers.release-lead]
key = "sha256:7c2f…@acme"
kinds = ["promotion"]
```

**`[roots.<name>]`.** A trust domain, by `domain`, the digest that
`timber keys` and `timber init --key` print. A `key` signer names the
person by their principal's id, which `timber keys` prints, and the root
after the `@`. The domain's ledger tells which keys are the person's
(`who-signed-is-read-from-the-key`).

```toml
[roots.acme]
domain = "sha256:4c1f…"
```

**`[acceptance]`, `[layout]` and `[upstream]`.** Each holds `require`,
the claims in the order they are read, each with its `kind`, its `check`
where it is a verdict, and its `signers`, by their names in
`[signers]`. `[acceptance]` is what accepts
a version, `[layout]` what a consumer's layout requires, and
`[upstream]` what a public package read through the pull-through cache
requires. None names a channel.

```toml
[acceptance]
require = [
  { kind = "provenance", signers = ["main"] },
  { kind = "verdict", check = "api:dist", signers = ["pool"] },
]
```

`timber check` refuses a verdict in `[acceptance]` of a check that makes
no output, such as a lint: a landing names no signed result of it, so no
release carries it.

**`[cache]`.** `expire_after`, how long cache entries are kept from their
push, a whole number and one of `s`, `m`, `h`, `d` and `w`, given `"30d"`.
`timber check` refuses less than `"14d"`.

**`[channels.<component>.<name>]`.** A channel of a component, or
`[channels.<name>]` where no component is declared. timber gives each
component `beta`, `auto`, and `stable`, `manual` and bound to beta. A
table names `policy` (`auto` or `manual`), `promotes_from`, the channel
whose versions it takes, `require`, `approvers` (teams, `@<name>`),
`prereleases` and `followers_see`. One
that is bound to another channel and requires checks may name
`check_schedule`, the times its checks are asked for in five-field cron,
and `timezone`, their IANA time zone, UTC where it is left out. The two
start nothing by themselves: `timber qualify --due --for <channel>`, run
on a schedule of the user's own, asks for the checks. A
table whose name ends in `/*` is a channel pattern, a channel for each
branch that its `branches` names:

```toml
[channels.api.stable]
approvers = ["@release"]

[channels.api."lts/*"]
branches = "release/*"
```

**`[installations.<component>.<name>]`.** A running copy of a component,
or `[installations.<name>]` where no component is declared. It names
the `channel` it follows; `runs`, what runs its apply, one of
`{ ci = "github-actions" }`, `{ kind = "<kind>" }` or
`{ schedule = "<scheduler>" }`; `target.<adapter>`, the adapter and its
settings; `setup`, what the CI job installs first; `address`, the one
https URL where it answers; and `agents`, its rules for an agent's acts.
A `manual` installation may name its `approvers`.

```toml
[installations.api.staging]
channel = "beta"
runs = { ci = "github-actions" }
setup = "proto"
address = "https://staging.acme.example"

[installations.api.staging.target.cloudflare_workers]
folder = "site"
credentials = { CLOUDFLARE_API_TOKEN = "CF_STAGING" }
```

**`[publish]` and `[ci.codebuild]`.** `[publish] runs` names what starts a
publish after a merge, one of `{ ci = "github-actions" }`,
`{ kind = "<kind>" }`, `{ schedule = "<scheduler>" }` and
`{ ci = "codebuild" }`
(`a-publish-names-what-runs-it-as-an-apply-does`). Leave the table out where
the timber workflow publishes at each merge: that is what a policy with no
`[publish]` means.

```toml
[publish]
runs = { schedule = "launchd" }
```

- A scheduler, a kind or a person runs the one command `timber publish`, with
  no revision. It publishes the newest merged commit and then makes the
  policy's moves, and a second start does no harm. `timber publish <revision>`
  moves nothing.
- `{ kind = "timber/publish" }`, and `{ kind = "timber/apply" }` in an
  installation's `runs`, name the two kinds that timber's Boomdrive plugin gives
  flume. A computer of the drive runs them: `timber publish --params <file>` and
  `timber apply --yes --params <file>`, where the file holds the launch's
  parameters, for an apply also the id of the start that it runs under. On that
  computer:
  - `~/.config/flume/sources/timber.toml` names the source, by
    `kinds_dir = "<timber's tree>/plugins/boomdrive/flume/kinds"`.
  - `timber/publish` needs the store that the checks push to in the computer's
    bindings. A layout on another computer's disk does not serve.
  - `timber/apply` needs the installation's tools on the `PATH`, and a person who
    has run `timber init` there, which keeps what opens the place of keys.
  - A person locks the kinds, by
    `flume kinds lock --host timber/publish@1 timber/apply@1`. The lock lets the
    computer run them, so give the person the command and never run it yourself
    (`nothing-from-outside-runs-unlocked`).
- `codebuild`, in `[publish]` or in an installation's `runs`, needs
  `[ci.codebuild]` with `project`, the release project's name, and `region`.
  No timber starts that build yet: `timber publish` and `timber apply` refuse
  there. Say so before you write it.
- Each apply runs under a start in timber's store. A schedule may run
  `timber apply <installation>` as often as it likes: where it applies nothing,
  it exits 0 where the channel's version is there or on its way, and 1, 3 or 4
  where it is not. A CI job is given its
  start by the cloud's dispatch, as the workflow's input `start`, so a workflow
  that an older timber wrote lacks it: write it again as below.
- A change of `[publish]` changes the workflow. Write it again with
  `timber init actions --force` in the same change, as part 6 says.

**`[integrations.<name>]`.** A tool that the repository turns on by its
name, with a table for each component that has releases there. timber gives
two: `github`, a GitHub release of each version that the channel takes, and
`jira`, a version in a Jira project
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys`).
Write this table, and not a `target.github_release` under
`[installations]`, which still reads for the repositories that have one.

```toml
[integrations.github.releases.api]
channel = "stable"
files = ["api-x86_64-linux.tar.gz"]
```

`[integrations.<name>.releases.<component>]` is the installation `<name>` of
`<component>`, and `<component>` is `repository` where none is declared. It
holds the keys of an installation but `target`, and beside them the settings
of the release: for GitHub, `files`, the outputs that it carries, `draft`,
`proof` and `credential`. `proof = true` puts `timber-proof.json` on the release,
by which anybody can check a download with `timber verify --proof`. It is off
where it is not written, and everybody can then read who signed, the checks and
how they ended, the channel's moves with their times, and the commits. A key of
AWS KMS is named by its ARN, which holds the AWS account's number. No
installation and no credential is named. A copy can't be called back, so ask the person before you write it. GitHub Actions runs it with the job's own token,
`TIMBER_GITHUB_TOKEN`, so it names no `runs` and no `credential`; one that a
host runs, by `runs = { kind = "<kind>" }`, names its `credential`.
`[integrations.<name>]` itself is optional: `on = false` turns the tool off
and keeps its tables, `adapter` names the tool where `<name>` does not,
`runs` is what runs its releases, and any setting of a release there is
taken by each release that does not name it. A `channel` there is refused,
since a release's table holds its own.

`deployments` in `[integrations.<name>]` tells the tool of each deploy, as it
starts and as it ends: `true` for each installation that is no release, or
`{ only = ["site/production"] }` for those it names. `credential` beside it
names the key that tells the tool, in the place of each such installation. A
tool that is down changes no deploy: the run names on its standard error what
the tool never took.

```toml
[integrations.tracker]
deployments = { only = ["site/production"] }
credential = "TRACKER"

[adapters.tracker.tells.deployment]
program = ["tracker", "deploys", "add"]
credentials = "value"            # or "path", of a file in memory
credential = "TRACKER_TOKEN"     # the variable that holds the key
```

`deployments` in `[integrations.github]` shows each deploy on GitHub as a
deployment of the version's tag, and needs no definition. In a job it takes
the job's own token, so write the workflow again with `timber init actions
--force` in the same change. A host's deploy needs a `credential`, a token with
GitHub's Deployments permission. GitHub shows only an installation whose
`address` has a public host. Name the others in `only` where one of them is
behind a sign-in, since timber cannot see that.

`jira` keeps each version that the channel takes as a released version of a
Jira project, on the issues that its commits name, and shows each deploy on the
same issues. Ask the person for the site and the project's key.
It serves Jira Cloud alone. Either half stands without the other.

```toml
[integrations.jira]
site = "https://acme.atlassian.net"
runs = { ci = "github-actions" }    # required for its releases, here or in their tables
deployments = true
credential = "JIRA_DEPLOYS"         # <client id>:<client secret>

[integrations.jira.releases.api]
channel = "stable"
project = "SHOP"
credential = "JIRA_VERSIONS"        # <email>:<API token>
```

Each credential is one entry with a `:` between its parts, and `timber init`
asks the person for both. `JIRA_VERSIONS` goes in the place of `api/jira`: an
API token of an account that administers that one project. It expires within a
year. `JIRA_DEPLOYS` goes in the place of each installation whose deploys Jira
is told of: an OAuth credential with the permission for deployments, which an
administrator of the site makes in Jira's settings. The job's own token serves
neither. Jira is told of a deploy only where the installation has an `address`,
which may be inside a network, and the version's commits name an issue. The
run says what was not sent.

A `[adapters.<name>.tells.deployment]` program is run as written, with no
shell, in the checkout. It reads the
deploy from `TIMBER_STATE` (`started`, `succeeded`, `failed` or `inactive`),
`TIMBER_INSTALLATION`, `TIMBER_CHANNEL`, `TIMBER_VERSION`, `TIMBER_DRIVE`,
`TIMBER_ADDRESS`, `TIMBER_RUN`, `TIMBER_WHY` and `TIMBER_ISSUES`, the keys of
the version's issues with a space between, each unset where it has no value.
`TIMBER_WHY` is a line of timber's own, the step that failed and how it ended: the words of the target's program are in the run's output alone.
`TIMBER_PROOF` names a file with what was signed for the version, for a tool
that checks it with a policy of its own: the file never says whom to trust. It
is unset where the apply gathered no proof or could not read it.
`inactive` comes after `succeeded`, for the version that ran before from the
same channel: `TIMBER_VERSION`, `TIMBER_TAG`, `TIMBER_INDEX` and
`TIMBER_ISSUES` are that version's, and `TIMBER_FILES` and `TIMBER_PROOF` are
unset. A tool with no such state exits zero for it.
timber tries for a minute for each state, so the program must stand
being run twice with the same variables. The version's files are read in a
minute of their own before it: where they are not, the program is not run
for that state, and the run says so. Tools are told one after another.

**`[adapters.<name>]`.** The repository's own definition of an adapter:
the program the apply runs, as a list of runs with no shell, its
`settings`, its credentials and how to read what runs. timber gives its
own adapters, such as `github_release`, `jira_version`, `cloudflare_workers`,
`nix_cache` and `alchemy`, and a repository defines one only for a
system those do not meet. An installation names an adapter and its
settings, never a command line
(`timber-meets-each-system-through-an-adapter`). A definition with
`release`, the adapter that each release of an integration installs, or
`tells.deployment`, the program that tells a tool of a deploy, is an
integration's: it holds those and, beside `release`, `runs`, what runs a
release where no table says, and no installation's target names it.
Under `keys.<variable>` a definition may say whose key goes in that variable:
`provider`, `rights`, what the key must be allowed, and `page`, the `https`
address that makes one. `timber init` says them as it asks for the key. It may
name nothing that makes a thing, such as `place` or `programs`: those are
timber's own definitions' alone.

**`[secrets]`.** `store`, the address of each installation's place of keys,
with `{installation}` in it for `<component>-<installation>`, and
`sign_in`, the names of what opens a place, `[]` for a provider with a
session of its own. A policy with an installation that reads a key and no
`[secrets]` is refused; a GitHub release in a job reads none. The table
holds no key and no sign-in itself
(`a-repository-names-once-where-its-deploys-keys-are`).

**`[workflow]`.** `action`, the full 40-hex commit of timber's action,
written only while timber's release is stuck, and removed once the next
version publishes
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`).

The list is the one that `File` in
`crates/timber-command/src/profiles/policy/file/mod.rs` of timber's repository
reads, each table as timber's `policy-file` spec states it. Where the
binary refuses a key, its words name the table and the form to use.

## 4. The check of the policy

`timber check` refuses a `.config/timber.toml` that timber could not
apply, before it merges. It reads the checkout's file, committed or not,
with no bindings file, no key and no network, and `timber apply` refuses
the same policy in the same words. It also refuses each rule of a release
below that the checkout breaks, for which it reads `.config/sluice.toml`,
`timber.yml`, `sluice.yml` and each workflow that a signer of the policy
names. So write no check of the policy or of the workflows of the
repository's own.

`timber check` names each key of the file that timber does not know, with
its table and the closest key that timber knows there. Write that key in
its place where it is what the file means, and take the unknown one away
where it is not
(`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

1. Pin timber with the repository's other tools, and write a task in the
   repository's own runner that runs `timber check`
   (`a-plugins-check-is-a-program-that-its-project-pins-and-runs`).
   `timber init` writes no task.
2. Give the task the tag `check-timber` and no other, the tag that
   timber's Boomdrive plugin requires of each gate
   (`a-plugin-gives-policies-that-require-its-own-checks`).
3. Name among the task's inputs the policy, the roots' files,
   `.config/sluice.toml`, the workflows and the file that holds the pin,
   so that it runs again when any of them changes.
4. Require `#check-timber` in each gate of the merge queue in the same
   change as the task. sluice lands no tree whose gate requires a check
   that no task gives (`a-gate-never-passes-on-a-check-that-nothing-gives`).
5. End each run of the merge queue with the push of its cache entries.
   Write into `.config/sluice.toml`, as it stands, on every machine and in
   every pool:

   ```toml
   [cache]
   push = "timber push {folder}"
   ```

   sluice hands it the files that the run's passed checks made and the
   run's signed result, and no pass counts before it exits 0
   (`a-run-ends-with-the-push-of-its-cache-entries`). Write no `[tests]`
   command that fetches the branch and pushes after a landing.

   timber needs a sluice later than 0.150.1 for this. After a landing, run
   `git log -1` on the branch, as its remote holds it, and look for a line
   that starts with `Sluice-Signed-Result:`. With no such line, an older
   sluice made the landing and timber reads no result of it: tell the person
   to update sluice.

In moon, with timber pinned by devenv:

```yaml
tasks:
  policy:
    command: 'timber check'
    inputs:
      - '/.config/timber.toml'
      - '/.config/timber/roots/**/*'
      - '/.config/sluice.toml'
      - '/.github/workflows/**/*'
      - '/devenv.nix'
      - '/devenv.lock'
    tags: [check-timber]
    options: {runFromWorkspaceRoot: true}
```

The command has no flag here. `timber check --strict-workflows` reads
every workflow of `.github/workflows/`, and refuses one that publishes,
deploys, builds a site or runs a check by steps of its own, or installs
Nix. It is for a repository that runs all of these through its tools' own
actions and wants any other workflow refused
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

- Write the flag in the task only where the person asks to hold the
  repository's workflows to that.
- Leave it out of a repository with workflows of its own, such as a
  `ci.yml` that runs `npm test` or a `pages.yml` that deploys. The check
  opens neither without the flag, so leave them as they are.

An adapter that only a host's file defines is absent to the check, which
fails what it cannot judge (`a-gate-check-fails-what-it-cannot-read`).
Write its definition in the repository's own `[adapters]`.

Each rule of a release that the check refuses, with its claim
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`):

- `timber.yml` means what `timber init actions` writes from the policy,
  and a checkout holds it where `[publish]` or an installation names
  `github-actions`, or a signer is a workflow `timber.yml`
  (`every-merge-and-each-deploy-runs-one-timber-workflow`).
- With `--strict-workflows` alone, no other workflow publishes or deploys
  by steps of its own
  (`every-merge-and-each-deploy-runs-one-timber-workflow`), or builds a
  site by them
  (`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).
- With `--strict-workflows` alone, no other workflow runs a check by steps
  of its own: a check is a task that a gate requires
  (`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).
- With `--strict-workflows` alone, no step of a workflow installs Nix: a
  job gets it from the setup that its policy names
  (`a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names`).
- Each output of a component is packed as `file` and has its `task` in
  `[build.outputs]`
  (`a-publish-with-verdicts-asks-the-build-seam-for-nothing`).
- Main's gate and each bolt's gate require each output's task by its name.
  A tag counts for no task, so name the task beside it
  (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`).
- `[acceptance]` requires provenance, and the verdict of each output's own
  task (`the-policy-names-the-artifacts-each-claim-is-asked-of`).
- No `require` has a `verdict` of a check that makes no file, one whose task
  declares no `outputs`: take the line out, since the merge queue judges the
  check before the landing
  (`timber-carries-sluices-signed-results-into-its-store`). A publish and a
  channel's move refuse it too. A channel requires a check that runs after
  the release by an entry of the kind `check`.
- `[cache]` keeps entries for at least 14 days, or writes no `expire_after`
  (`prune-removes-each-cache-entry-once-its-keeping-time-has-passed`).
- A workflow signer of provenance or promotions is `timber.yml`, one of
  verdicts is the workflow that a pool signs as, and a ref is
  `refs/heads/main` (`timber-signs-in-a-ci-job-by-its-workflow-identity`).
- A computer that builds, or that moves an auto channel, is a signer by its
  `ssh` key, with `provenance` or `promotion` in its `kinds`, and counts as a
  workflow does. `promotion` there lets whatever runs as that computer's user
  move each auto channel, so ask the person before you write it
  (`a-channels-policy-says-which-executors-it-trusts`).

The check does not hold three rules yet. A pass says nothing of them, so
say so when asked, and look at each by hand:

- that the runner has the task that `[build.outputs]` names;
- that a component's paths hold every file its outputs are built from;
- that each run of the merge queue ends with the push that
  `.config/sluice.toml` names, `[cache] push = "timber push {folder}"`.

`timber apply` judges no rule of a release.

## 5. The host's file is the operator's

`~/.config/timber/config.toml` binds a host's store, landing and signer,
each seam's table naming its profile by one key. The repository binds
the build, the projections and the policy
(`the-host-binds-its-seams-in-one-file`). Write the host's file only
when the person asks you to.

## 6. The workflow

One workflow, `timber.yml`, runs at every merge into main or into a
bolt and at each deploy that the cloud asks for. Where `[publish]` names anything but `github-actions`, it runs
at the cloud's deploys alone. Its one job runs one step, timber's action, and timber
writes the workflow from the policy
(`every-merge-and-each-deploy-runs-one-timber-workflow`).

1. Write the policy in the checkout. It need not be committed or landed.
2. Run `timber init actions` in the same checkout. It reads the policy
   there and writes `.github/workflows/timber.yml` whole.
3. Run again on the same policy, it leaves the file as it is. Where the
   file differs from what timber writes, it names the first line that
   differs and exits 1, and `timber init actions --force` writes
   timber's file in its place.
4. Commit the policy and the workflow in one change, and land them
   together through the merge queue.

No one edits a line of `.github/workflows/timber.yml` by hand. A change
of its triggers, its branches or its action's commit is a change of the
policy: `[publish]`, a channel pattern's `branches`, or
`[workflow] action`. In the
same change, write the workflow again with `timber init actions --force`,
and land both together. To run the workflow on a push of each `release/*`
branch, declare a channel pattern whose `branches` is `release/*`, as in
part 3.

`timber init actions` also names each credential that each
installation's place holds, and prints no value. An apply reads each
through SecretSpec, by its name of letters, digits and underscores
(`timber-gets-each-credential-through-secretspec`). The policy's
`[secrets]` says where the places are and what opens them
(`a-repository-names-once-where-its-deploys-keys-are`), and the skill
`setting-up-places` gives the steps to make them. For 1Password the person runs
`timber init` at a terminal of their own, which makes each vault and its sign-in
once they agree. The job takes the
address from the variable `SECRETSPEC_PROVIDER` and each name in `sign_in`
from the secret `TIMBER_SIGN_IN_<NAME>`, which `timber init` puts in the
installation's GitHub environment, and the drive from the variable <!-- boom: allow environment -->
`TIMBER_DRIVE`. A change of `sign_in` changes the workflow, so write it
again in the same change. A GitHub release's credential in the job is the
job's own token: `TIMBER_GITHUB_TOKEN`, one line for every release that
names no `credential`, or the name that a table gives. The same line tells
GitHub of each deploy, where `[integrations.github]` names `deployments`. The places and their values are the operator's.

## 7. The registry

timber publishes a checkout's versions under its drive's path in the
account's registry. A job, or an attached host, learns that registry
only from the cloud, when it signs in. A drive of no account publishes
to the registry its host's file names, else to an OCI layout on that
host (`timber-binds-the-registry-of-the-checkouts-drive`).

So the account's setting of its registry is the one place that names
it. No workflow line, no step input, no repository variable and no
organization variable names it, and you write none. When you are asked
to make a job publish to a given registry, tell the person to set it as
the account's registry.

Where the action that a workflow runs still asks for an input that
`timber init actions` does not write, such as `registry`, that line is
the person's. Say so, and do not write it.

## 8. Read back

Once the policy lands, run `timber policy` at the landed head and read
its answer against what the person asked for: what acceptance and a
layout require, how long cache entries are kept, and each channel, with
how it moves, its claims and its promoters.
