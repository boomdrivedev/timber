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
`boomdrivedev/timber-action` with `drive` from `TIMBER_DRIVE`,
`credentials` from `TIMBER_CREDENTIALS` and no `registry`, and no
other step (`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: A policy of no installation and no pattern

- **WHEN** `timber init actions` runs at a landed head whose policy declares no installation, no channel pattern and no `[workflow]`
- **THEN** the workflow holds `name: timber`, `permissions: {}` and the one job `timber`, whose permissions are `contents: write`, `deployments: write`, `id-token: write` and `packages: write`, and whose one step is `uses: boomdrivedev/timber-action@v1` with `drive: ${{ vars.TIMBER_DRIVE }}` and `credentials: ${{ secrets.TIMBER_CREDENTIALS }}`, and no `registry`

#### Scenario: No step but timber's action

- **WHEN** the policy declares an installation applied in CI that names a credential
- **THEN** the job's `steps:` is followed at once by `- uses: boomdrivedev/timber-action@v1`, and the job holds no other step and no line for a step of the repository's own

### Requirement: The workflow runs on a push of the governed branch and of each branch a channel pattern names

The workflow SHALL run on a push of the governed branch, and of each
branch that a channel pattern of the policy names, a pattern's
`<prefix>/*` written `'<prefix>/**'`, each once, in order by prefix after
the governed branch (`each-bolt-moves-an-alpha-channel-of-its-own`).

#### Scenario: No channel pattern

- **WHEN** the policy at main's landed head declares no channel pattern
- **THEN** the workflow's `push` names `branches: [main]`

#### Scenario: Two patterns, one branch named twice

- **WHEN** the policy declares the components `site` and `api`, `[channels.site."alpha/*"]` and `[channels.api."alpha/*"]` each naming `branches = "bolt/*"`, and `[channels.api."lts/*"]` naming `branches = "release/*"`
- **THEN** the workflow's `push` names `branches: [main, 'bolt/**', 'release/**']`

### Requirement: The workflow runs on the deletion of a branch a channel pattern names

Where the policy declares a channel pattern, the workflow SHALL run on
`delete`, and its job SHALL run on a deletion only where the deleted ref
is a branch whose name begins with a pattern's prefix and `/`, and on
every other event. Where it declares none, the workflow SHALL name no
`delete` and its job no condition.

#### Scenario: A pattern's branches deleted

- **WHEN** the policy declares `alpha/*` naming `branches = "bolt/*"`
- **THEN** the workflow's `on` names `delete:`, and the job's `if` is `github.event_name != 'delete' || (github.event.ref_type == 'branch' && (startsWith(github.event.ref, 'bolt/')))`

#### Scenario: No pattern, no deletion

- **WHEN** the policy declares no channel pattern
- **THEN** the workflow's `on` names no `delete`, and its job names no `if`

### Requirement: The workflow runs on the cloud's dispatch with its six inputs

The workflow SHALL run on `workflow_dispatch` with the inputs the cloud's
dispatch sends and no other: `drive`, required, and, each optional,
`component`, `environment`, the installation's name, <!-- boom: allow environment -->
`channel`, `after` and `machine`
(`timber-runs-in-a-ci-job-by-its-own-action`).

#### Scenario: The dispatch's inputs

- **WHEN** `timber init actions` writes the workflow
- **THEN** `workflow_dispatch`'s `inputs` are `drive: {required: true}`, `component: {}`, `environment: {}`, `channel: {}`, `after: {}` and `machine: {}`, in that order, and no other <!-- boom: allow environment -->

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

### Requirement: The step reads each credential from one secret, and a GitHub release's from the job's token

The step SHALL take `${{ secrets.TIMBER_CREDENTIALS }}` as its
`credentials` on every run, a line `<name>=<value>` for each credential
the dispatch's installation names. Each credential that a `github_release`
target applied in `github-actions` names SHALL be a line
`<name>=${{ github.token }}` after it, in order by name: the job's own
token, which `contents: write` lets release in its repository
(`timber-keeps-no-credential`).

#### Scenario: One installation's credential

- **WHEN** the policy declares the one component `flake`, and its installation `cache-darwin` names `runs = { ci = "github-actions" }` and `target.nix_cache = { cachix = "boomdrive", build = "packages", list = "set-aarch64-darwin", credentials = { CACHIX_AUTH_TOKEN = "cachix-boomdrive" } }`
- **THEN** the step's `credentials` is `${{ secrets.TIMBER_CREDENTIALS }}`, the workflow holds no `cachix-boomdrive` and no `cache-darwin`, and the answer names `cache-darwin` with the credential `cachix-boomdrive` in its secret

#### Scenario: Two installations, each its credentials

- **WHEN** the policy declares `site` and `api`, `site`'s `live` names `credentials = { CLOUDFLARE_API_TOKEN = "cf-production" }` and `api`'s `preview` names `credentials = { CLOUDFLARE_API_TOKEN = "cf-production", AWS_SHARED_CREDENTIALS_FILE = "aws-staging" }`, each through an adapter that takes credentials and each run by `ci = "github-actions"`
- **THEN** the answer names `api`'s `preview` with `aws-staging` and `cf-production`, then `site`'s `live` with `cf-production`, each in its secret

#### Scenario: An installation a host applies

- **WHEN** the policy's only installation names `runs = { kind = "timber/apply" }` and a target naming `credential = "dash0-dashboards"`
- **THEN** the answer names no installation, and the step's `credentials` is `${{ secrets.TIMBER_CREDENTIALS }}`

#### Scenario: A GitHub release's credential

- **WHEN** the installation `github` of `timber`, run by `ci = "github-actions"`, names `target.github_release = { credential = "timber-releases", assets = [] }`
- **THEN** the step's `credentials` holds the lines `${{ secrets.TIMBER_CREDENTIALS }}` and `timber-releases=${{ github.token }}`, and the answer names `github` with `timber-releases` as the job's token and nothing in its secret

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

The workflow SHALL be made, byte for byte, from the governed branch, the
channel patterns, the commit of timber's action and the credentials of
each `github_release` target applied in CI at the landed head alone: it
names no revision, host, drive, registry, bindings file, installation,
other credential or timber version.

#### Scenario: Two heads of one policy

- **WHEN** `timber init actions` writes the workflow at one landed head, and runs again at a later landed head whose policy answers the same, on another host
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

- **WHEN** `moon run cli:actions-workflow` runs with `TIMBER_TOOLS_ACTIONS_WORKFLOW` unset
- **THEN** it fails naming `TIMBER_TOOLS_ACTIONS_WORKFLOW`, and nothing reaches GitHub

#### Scenario: A push and a dispatch

- **WHEN** `moon run cli:actions-workflow` runs naming a repository of boomdrivedev that no channel depends on
- **THEN** it prints each run's conclusion, its job's runner and steps and GitHub's words, says whether GitHub took the job's blank name on the push, and pushes a commit that removes the files it added

### Requirement: The step names the action's commit the policy names while timber's release is stuck

Where the policy at the landed head names `[workflow] action`, the step
SHALL name `boomdrivedev/timber-action@<action>`, that commit by its
full hash, in place of `v1`, and the file's header SHALL say that the
policy names the action's commit while timber's release is stuck
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`,
point 5). Where the policy names none, the step SHALL name `v1`. The
same policy SHALL write the same bytes.

#### Scenario: A fix build's commit

- **WHEN** the policy at main's landed head names `[workflow] action = "ac1f56638787cfcb935fb41984584ae95ca201f5"`
- **THEN** the job's one step is `uses: boomdrivedev/timber-action@ac1f56638787cfcb935fb41984584ae95ca201f5`, and no line of the file names `timber-action@v1`

#### Scenario: The commit removed after the next version

- **WHEN** a later landed head's policy names no `[workflow]`, and `timber init actions --force` runs
- **THEN** the step names `boomdrivedev/timber-action@v1` again, and the header says nothing of a stuck release

### Requirement: The job is handed the address kept for its installation

The job SHALL set the variable `SECRETSPEC_PROVIDER` from the variable of
that name that GitHub gives the job, on every run, whatever the policy
names, so an apply in it can compare the address with the policy's
(`every-merge-and-each-deploy-runs-one-timber-workflow@95969dc919b8`).

#### Scenario: The job's variable

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job's `env` is `SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}`, and nothing else
