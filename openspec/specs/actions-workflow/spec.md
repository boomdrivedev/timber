# actions-workflow Specification

## Purpose
The workflow `timber init actions` writes, `.github/workflows/timber.yml`:
the one job of one step, timber's action, that every merge, each deploy
the cloud asks for and the deletion of a branch a channel pattern names
run, made from the policy alone
(`every-merge-and-each-deploy-runs-one-timber-workflow`).

## Requirements

### Requirement: The workflow is one job of one step, timber's action

The workflow `timber` SHALL grant the workflow no permission and hold one
job, `timber`, granted `contents: write`, `deployments: write`,
`id-token: write` and `packages: write` alone, whose one step is
`boomdrivedev/timber-action` with `drive` from `TIMBER_DRIVE` alone, and
no other step (`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: A policy of no installation and no pattern

- **WHEN** `timber init actions` runs in a checkout whose policy declares no installation, no channel pattern and no `[workflow]`
- **THEN** the workflow holds `name: timber`, `permissions: {}` and the one job `timber`, whose permissions are `contents: write`, `deployments: write`, `id-token: write` and `packages: write`, and whose one step is `uses: boomdrivedev/timber-action@v1` with `drive: ${{ vars.TIMBER_DRIVE }}`, and no `credentials` and no `registry`

#### Scenario: No step but timber's action

- **WHEN** the policy declares an installation applied in CI that names a credential
- **THEN** the job's `steps:` is followed at once by `- uses: boomdrivedev/timber-action@v1`, and the job holds no other step and no line for a step of the repository's own

### Requirement: The workflow runs on a push of the governed branch and of each branch a channel pattern names

Where the checkout's policy names `github-actions` for its publish, or names
nothing, the workflow SHALL run on a push of the governed branch, the one that
`--branch` names, `main` by default, and of each branch that a channel
pattern of the policy names, where those are bolts, a pattern's `<prefix>/*`
written `'<prefix>/**'`, each once, in order by prefix after the governed branch
(`each-bolt-moves-an-alpha-channel-of-its-own`).

#### Scenario: No channel pattern

- **WHEN** the checkout's policy declares no channel pattern
- **THEN** the workflow's `push` names `branches: [main]`

#### Scenario: A publish that GitHub starts

- **WHEN** two policies differ in `[publish] runs = { ci = "github-actions" }` alone, which one writes and the other does not
- **THEN** the two workflows' bytes are the same

#### Scenario: Two patterns, one branch named twice

- **WHEN** the policy declares the components `site` and `api`, `[channels.site."alpha/*"]` and `[channels.api."alpha/*"]` each naming `branches = "bolt/*"`, and `[channels.api."lts/*"]` naming `branches = "bolt/api/*"`
- **THEN** the workflow's `push` names `branches: [main, 'bolt/**', 'bolt/api/**']`

#### Scenario: A pattern of branches that are no bolts

- **WHEN** the one channel pattern of the policy names `branches = "release/*"`
- **THEN** the workflow is that of a policy with no channel pattern

### Requirement: The workflow runs on the deletion of a branch a channel pattern names

Where the policy declares a channel pattern of bolts, and GitHub starts its publish, the
workflow SHALL run on `delete`, and its job SHALL run on a deletion only where the deleted ref
is a branch whose name begins with a pattern's prefix and `/`, and on
every other event. Where it declares none, the workflow SHALL name no
`delete` and its job no condition.

#### Scenario: A pattern's branches deleted

- **WHEN** the policy declares `alpha/*` naming `branches = "bolt/*"`
- **THEN** the workflow's `on` names `delete:`, and the job's `if` is `github.event_name != 'delete' || (github.event.ref_type == 'branch' && (startsWith(github.event.ref, 'bolt/')))`

#### Scenario: No pattern, no deletion

- **WHEN** the policy declares no channel pattern
- **THEN** the workflow's `on` names no `delete`, and its job names no `if`

### Requirement: The workflow runs on the cloud's dispatch with its inputs

The workflow SHALL run on `workflow_dispatch` with the inputs the cloud's
dispatch sends and no other: `drive`, required, and, each optional,
`component`, `environment`, the installation's name, <!-- boom: allow environment -->
`channel`, `after`, `machine` and `start`, the start that the job's apply
runs under (`timber-runs-in-a-ci-job-by-its-own-action`).

#### Scenario: The dispatch's inputs

- **WHEN** `timber init actions` writes the workflow
- **THEN** `workflow_dispatch`'s `inputs` are `drive: {required: true}`, `component: {}`, `environment: {}`, `channel: {}`, `after: {}`, `machine: {}` and `start: {}`, in that order, and no other <!-- boom: allow environment -->

### Requirement: The job runs on the machine the dispatch names

The job SHALL run on the machine that the dispatch's `machine` names, and
on `ubuntu-latest` where it names none, as on a push or a deletion
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`).

#### Scenario: The job's runner

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job names `runs-on: ${{ inputs.machine || 'ubuntu-latest' }}`

### Requirement: The job reads the dispatch's installation's secrets and records no deployment

The job SHALL name the GitHub environment of the dispatch's installation, <!-- boom: allow environment -->
`<component>-<installation>`, its component `repository` where the dispatch
names none, with `deployment: false`. So it reads that installation's
secrets alone, none on a push or a deletion, and GitHub records no
deployment of the job's; `deployments: write` is for timber's own record
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timbers-action-records-each-deploy-on-github`).

#### Scenario: The job's secrets' set

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job's `environment:` names `name: ${{ inputs.environment && format('{0}-{1}', inputs.component || 'repository', inputs.environment) || '' }}` and `deployment: false`, and nothing else <!-- boom: allow environment -->

### Requirement: Each branch publishes and each installation applies one run at a time

The job SHALL be in one concurrency group for each branch a push or a
deletion is of, one for each installation, channel and component a
dispatch applies, and one for each `after` channel, channel and
component a dispatch follows, with `cancel-in-progress: false`, so no
running publish is cancelled and no component's follow takes another's
place (`every-merge-and-each-deploy-runs-one-timber-workflow@7f26827cd36a`,
proposed).

#### Scenario: The job's concurrency

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job's `concurrency` names `group: timber-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}-${{ inputs.component }}` and `cancel-in-progress: false` <!-- boom: allow environment -->

### Requirement: Two installations applied in CI of one name are refused

Where two installations whose `runs` names `ci = "github-actions"` have
joined names, `<component>-<installation>`, that are equal ignoring case,
the command SHALL refuse naming each and the joined name, and write
nothing: GitHub keeps one of a name in a repository, whatever its case
(`timbers-setup-makes-each-installations-github-environment`). <!-- boom: allow environment -->

#### Scenario: Two installations of one name

- **WHEN** `a` declares the installation `b-c` and `a-b` declares `c`, each run by `ci = "github-actions"`
- **THEN** `timber init actions` is refused naming `b-c` of `a`, `c` of `a-b` and the name `a-b-c`, and the workflow is not written

#### Scenario: One name in two components

- **WHEN** the policy declares `site` and `api`, and each declares the installation `live` run by `ci = "github-actions"`
- **THEN** the workflow is written, since `site-live` and `api-live` differ

### Requirement: The same policy writes the same file

The workflow SHALL be made, byte for byte, from the governed branch, what
starts a publish, the channel patterns, the commit of timber's action, the names in `sign_in` and
the credentials of each `github_release` target applied in CI, as the
checkout's policy declares them, alone. It SHALL name no revision, host,
drive, registry, bindings file, installation, address, other credential or
timber version.

#### Scenario: Two heads of one policy

- **WHEN** `timber init actions` writes the workflow in a checkout, and runs again in a checkout of a later commit whose policy declares the same, on another host
- **THEN** the second run finds the file as timber writes it, leaves it and exits 0

#### Scenario: Credentials leave the file as it is

- **WHEN** two policies declare the same channel patterns, and one names an installation applied in CI with a Nix cache's credential where the other names none
- **THEN** the two workflows' bytes are the same

### Requirement: The written workflow runs on GitHub, by hand

A test tagged `check-actions-workflow` SHALL push the workflow that
`timber init actions` writes to the default branch of the boomdrivedev
repository named in `TIMBER_TOOLS_ACTIONS_WORKFLOW`, dispatch it there,
and print what GitHub did with each run, and whether GitHub took the
job's blank name on the push. It SHALL refuse to run without the
setting, naming it. No gate task SHALL run it
(`no-gate-check-needs-a-persons-sign-in`).

#### Scenario: Run without the setting

- **WHEN** `moon run command:actions-workflow` runs with `TIMBER_TOOLS_ACTIONS_WORKFLOW` unset
- **THEN** it fails naming `TIMBER_TOOLS_ACTIONS_WORKFLOW`, and nothing reaches GitHub

#### Scenario: A push and a dispatch

- **WHEN** `moon run command:actions-workflow` runs naming a repository of boomdrivedev that no channel depends on
- **THEN** it prints each run's conclusion, its job's runner and steps and GitHub's words, says whether GitHub took the job's blank name on the push, and pushes a commit that removes the files it added

### Requirement: The step names the action's commit the policy names while timber's release is stuck

Where the checkout's policy names `[workflow] action`, the step
SHALL name `boomdrivedev/timber-action@<action>`, that commit by its
full hash, in place of `v1`, and the file's header SHALL say that the
policy names the action's commit while timber's release is stuck
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`,
point 5). Where the policy names none, the step SHALL name `v1`. The
same policy SHALL write the same bytes.

#### Scenario: A fix build's commit

- **WHEN** the checkout's policy names `[workflow] action = "ac1f56638787cfcb935fb41984584ae95ca201f5"`
- **THEN** the job's one step is `uses: boomdrivedev/timber-action@ac1f56638787cfcb935fb41984584ae95ca201f5`, and no line of the file names `timber-action@v1`

#### Scenario: The commit removed after the next version

- **WHEN** the checkout's policy no longer names `[workflow]`, and `timber init actions --force` runs
- **THEN** the step names `boomdrivedev/timber-action@v1` again, and the header says nothing of a stuck release

### Requirement: The job is handed the address kept for its installation

The job SHALL set the variable `SECRETSPEC_PROVIDER` from the variable of
that name that GitHub gives the job, on every run, whatever the policy
names, so an apply in it can compare the address with the policy's
(`every-merge-and-each-deploy-runs-one-timber-workflow@95969dc919b8`).

#### Scenario: The job's variable

- **WHEN** `timber init actions` writes the workflow
- **THEN** the first line of the job's `env` is `SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}`

### Requirement: The job is handed each sign-in that the policy names

After `SECRETSPEC_PROVIDER`, the job SHALL set `TIMBER_SIGN_IN_<NAME>`, the
name in capitals, for each name in `sign_in` of the checkout's policy, in
its order, from the secret of that name that GitHub gives the job. It SHALL set
none where the policy holds no `[secrets]` or an empty `sign_in`, and SHALL
name no provider's variable
(`every-merge-and-each-deploy-runs-one-timber-workflow@95969dc919b8`).

#### Scenario: Two sign-ins

- **WHEN** the policy's `sign_in` is `["role_id", "secret_id"]`
- **THEN** the job sets `TIMBER_SIGN_IN_ROLE_ID: ${{ secrets.TIMBER_SIGN_IN_ROLE_ID }}` and then `TIMBER_SIGN_IN_SECRET_ID: ${{ secrets.TIMBER_SIGN_IN_SECRET_ID }}`, and the workflow holds no `OP_SERVICE_ACCOUNT_TOKEN`

#### Scenario: A provider with a session of its own

- **WHEN** the policy's `sign_in` is empty
- **THEN** the workflow holds no `TIMBER_SIGN_IN_`

### Requirement: The job sets each GitHub release's credential to its own token

After each sign-in, the job SHALL set, in order by name, each credential of
a `github_release` target applied in `github-actions`, and
`TIMBER_GITHUB_TOKEN` where timber's `github` is told of a deploy that runs
there, as `${{ github.token }}`, the job's own token. It SHALL name no other
credential. The answer SHALL name each installation applied in CI with the
keys that its place holds and the credentials that are the job's token
(`timber-gets-each-credential-through-secretspec@0b5dbea34b20`).

#### Scenario: One installation's place

- **WHEN** the policy's installation `cache-darwin` names `runs = { ci = "github-actions" }` and a Nix cache target with `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`
- **THEN** the workflow holds no `CACHIX_BOOMDRIVE`, and the answer names `cache-darwin` with `CACHIX_BOOMDRIVE` in its place

#### Scenario: Two installations, each its place

- **WHEN** `site`'s `live` names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }` and `api`'s `preview` names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION", AWS_SHARED_CREDENTIALS_FILE = "AWS_STAGING" }`, each run by `ci = "github-actions"`
- **THEN** the answer names `api`'s `preview` with `AWS_STAGING` and `CF_PRODUCTION`, then `site`'s `live` with `CF_PRODUCTION`, each in its own place

#### Scenario: An installation that a host applies

- **WHEN** the policy's only installation names `runs = { kind = "timber/apply" }` and a target naming `credential = "DASH0_DASHBOARDS"`
- **THEN** the answer names no installation, and the workflow holds no `DASH0_DASHBOARDS`

#### Scenario: A GitHub release's token in the job

- **WHEN** the installation `github` of `timber`, run by `ci = "github-actions"`, names `target.github_release = { credential = "TIMBER_RELEASES", files = [] }`
- **THEN** the job sets `TIMBER_RELEASES: ${{ github.token }}` after the address and each sign-in, and the answer names `github` with `TIMBER_RELEASES` as the job's token

#### Scenario: Release tables that name no credential

- **WHEN** `[integrations.github]` holds `releases.cli` and `releases.web`, each run by `github-actions` and naming no `credential`
- **THEN** the job sets `TIMBER_GITHUB_TOKEN: ${{ github.token }}` once, and the answer names `github` of `cli` and `github` of `web`, each with `TIMBER_GITHUB_TOKEN` as the job's token

#### Scenario: GitHub told of a deploy

- **WHEN** `[integrations.github]` names `deployments = true` and `credential = "DEPLOYS"`, and `site/production` is run by `ci = "github-actions"`
- **THEN** the job sets `TIMBER_GITHUB_TOKEN: ${{ github.token }}` once and holds no `DEPLOYS`, and the answer names `production` of `site` with `TIMBER_GITHUB_TOKEN` as the job's token

#### Scenario: A repository's own release that names no credential

- **WHEN** the repository defines `github_release` itself, and an installation that `github-actions` runs names it with no `credential`
- **THEN** the workflow holds no `TIMBER_GITHUB_TOKEN` and no line on a GitHub release's credential

#### Scenario: Another tool told of a deploy

- **WHEN** `[integrations.tracker]` names `deployments = true` and `credential = "TRACKER"`, and `site/production` is run by `ci = "github-actions"`
- **THEN** the workflow holds no `TRACKER`, and the answer names `production` of `site` with `TRACKER` in its place

### Requirement: The workflow says that it is written from the policy beside it

The workflow's first line SHALL say that `timber init actions` wrote it
from the policy beside it, the one that the same tree holds, and SHALL
name no landed head and no revision
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: The header's first line

- **WHEN** `timber init actions` writes the workflow
- **THEN** its first line is ``# Written by `timber init actions` from the policy beside it:``, and no line of the file names a landed head

### Requirement: The GitHub profile alone writes the workflow

The workflow's text, its path, timber's action, the CI service's name
`github-actions` and each GitHub expression SHALL be in the GitHub profile
of the command line. `timber init actions` SHALL write the profile's text,
and `timber check` SHALL hold the checkout's file to the same text
(`the-core-names-no-outside-system@1db04bfcca10`,
`each-tool-takes-github-where-it-already-makes-a-choice@052924dfe31f`).

#### Scenario: The command and the check read one text

- **WHEN** `timber init actions` writes the workflow in a checkout, and `timber check` runs there
- **THEN** the check refuses nothing of `.github/workflows/timber.yml`

### Requirement: The core gives the installations and what runs each one

For the workflow, the core SHALL give each installation that a CI service
runs, by component and then name, with what runs it, the keys that its place
holds, and the credentials that what runs it gives, those of its target apart
from those of the tools told of its deploys. It SHALL give no text of
a workflow, and its code for this SHALL name no GitHub
(`the-core-names-no-outside-system@1db04bfcca10`).

#### Scenario: What runs each installation

- **WHEN** the policy declares `live` of `site` and `preview` of `api`, each run by `ci = "github-actions"`, and `deneb` run by `kind = "timber/apply"`
- **THEN** the core gives `preview` of `api` and then `live` of `site`, each with the CI service `github-actions` as what runs it, and not `deneb`, whose target it asks nothing

#### Scenario: The core's code names no GitHub

- **WHEN** the core's source `actions.rs` is searched for `github`, in any case
- **THEN** it appears nowhere

### Requirement: A test holds the workflow's bytes

A test SHALL hold the whole text of the workflow, byte for byte, for a policy
with none of the parts that the text is made from, and for policies that
name them: a channel pattern, a commit of timber's action, sign-ins, and a
GitHub release's credential, each alone or beside others, and all of them at
once.

#### Scenario: Every part at once

- **WHEN** the policy names the pattern `alpha/*` for `bolt/*`, a commit of timber's action, the sign-in `access_token` and an installation `github` whose GitHub release names `FLAKE_RELEASES`
- **THEN** the workflow's text is the recorded one, byte for byte

#### Scenario: A release, and GitHub told of a deploy

- **WHEN** the same policy also tells GitHub of the deploys of `site/production`, which `github-actions` runs
- **THEN** the workflow's text is the recorded one of its own, whose header says each use of the job's token

#### Scenario: One byte of the text changed

- **WHEN** a change to the profile writes one byte of the workflow another way
- **THEN** the test fails, showing the line

### Requirement: Only GitHub's installations are read for its workflow

GitHub's workflow SHALL be made from the installations that `github-actions`
runs alone. An installation that anything else runs SHALL have neither its
name held to theirs nor its target asked.

#### Scenario: An installation of another CI service

- **WHEN** `live` of `site` is run by `ci = "github-actions"`, `c` of `a-b` and `b-c` of `a` are run by another CI service, and their target is bound nowhere
- **THEN** the workflow is written, and names `live` of `site` alone

### Requirement: A workflow whose publish runs elsewhere runs on the dispatch alone

Where the checkout's policy names `codebuild`, a kind or a scheduler for its
publish, the workflow SHALL run on `workflow_dispatch` alone, with no `push` and
no `delete`, and its job SHALL name no condition. Its header SHALL name what
starts a publish (`a-publish-names-what-runs-it-as-an-apply-does`).

#### Scenario: A publish in AWS and a deploy on GitHub

- **WHEN** the policy names `codebuild` for its publish, declares `alpha/*` moved by `bolt/*`, and an installation that `github-actions` applies
- **THEN** the workflow's `on` holds `workflow_dispatch` with its inputs and nothing else, the job names no `if`, and the header names `codebuild`

#### Scenario: The publish goes back to GitHub

- **WHEN** the policy names `github-actions` again, and `timber init actions --force` runs
- **THEN** the file is the one that a policy with no `[publish]` gives

### Requirement: The workflow serves the installations of its own service

The workflow, and the answer of `timber init actions`, SHALL hold only the
installations whose `runs` names `ci = "github-actions"`. One that names
`codebuild` SHALL be no part of either: neither its credentials nor its joined
name counts there, and its target is asked nothing.

#### Scenario: One installation on GitHub and one in AWS

- **WHEN** `live` names `github-actions` and the credential `CF_PRODUCTION`, and `staging` names `codebuild` and the credential `CF_STAGING`
- **THEN** the answer names `live` with `CF_PRODUCTION` alone, and neither it nor the file names `staging` or `CF_STAGING`

### Requirement: The job ends within an hour

The job SHALL name `timeout-minutes: 60`, so no run of an apply in it goes on after
its start lapsed (`one-apply-of-an-installation-runs-at-a-time`).

#### Scenario: The job's bound

- **WHEN** `timber init actions` writes the workflow
- **THEN** its one job holds `timeout-minutes: 60`
