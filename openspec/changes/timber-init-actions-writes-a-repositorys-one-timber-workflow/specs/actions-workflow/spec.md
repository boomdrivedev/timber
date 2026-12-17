# Spec Delta

## Purpose

The workflow `timber init actions` writes, `.github/workflows/timber.yml`:
the one job of one step, timber's action, that every merge, each deploy
the cloud asks for and the deletion of a branch a channel pattern names
run, made from the policy alone
(`every-merge-and-each-deploy-runs-one-timber-workflow`).

## ADDED Requirements

### Requirement: The workflow is one job of one step, timber's action

The workflow SHALL be named `timber`, grant the workflow no permission,
and hold one job, `timber`, granted `contents: write`, `id-token: write`
and `packages: write` alone, whose one step is
`boomdrivedev/timber-action@v1`, its `registry` and `drive` read from the
repository's variables `TIMBER_REGISTRY` and `TIMBER_DRIVE`
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-runs-in-a-ci-job-by-its-own-action`).

#### Scenario: A policy of no installation and no pattern

- **WHEN** `timber init actions` runs at a landed head whose policy declares no installation and no channel pattern
- **THEN** the workflow holds `name: timber`, `permissions: {}` and the one job `timber`, whose permissions are `contents: write`, `id-token: write` and `packages: write`, and whose one step is `uses: boomdrivedev/timber-action@v1` with `registry: ${{ vars.TIMBER_REGISTRY }}` and `drive: ${{ vars.TIMBER_DRIVE }}` and no `credentials`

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
on `ubuntu-latest` where it names none, as on a push or a deletion; and
in the GitHub environment named for the dispatch's installation, which <!-- boom: allow environment -->
holds its secrets, none on a push or a deletion
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`,
`timber-runs-in-a-ci-job-by-its-own-action`).

#### Scenario: The job's runner and its secrets' set

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job names `runs-on: ${{ inputs.machine || 'ubuntu-latest' }}` and `environment: ${{ inputs.environment }}` <!-- boom: allow environment -->

### Requirement: Each branch publishes and each installation applies one run at a time

The job SHALL be in one concurrency group for each branch a push or a
deletion is of, one for each installation and channel a dispatch
applies, and one for each channel an `after` of a dispatch names, each
of its component, with `cancel-in-progress: false`, so no run in progress
is cancelled (`every-merge-and-each-deploy-runs-one-timber-workflow`).

#### Scenario: The job's concurrency

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job's `concurrency` names `group: timber-${{ inputs.component }}-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}` and `cancel-in-progress: false` <!-- boom: allow environment -->

### Requirement: The step passes each credential an installation applied in CI names

The step SHALL take `credentials`, one line for each credential that an
installation whose `runs` names `ci = "github-actions"` names through its
target, once each, in order by name; none where no such installation
names one. A line SHALL give its credential only on a dispatch of an
installation that names it, of its component where the policy declares
two or more, and be blank on every other run.

#### Scenario: One installation's credential

- **WHEN** the policy declares the one component `flake`, and its installation `cache-darwin` names `runs = { ci = "github-actions" }` and `target.nix_cache = { cachix = "boomdrive", credential = "cachix-boomdrive", closures = ["set-aarch64-darwin"] }`
- **THEN** the step's `credentials` is one line, `${{ (inputs.environment == 'cache-darwin') && format('cachix-boomdrive={0}', env.TIMBER_CACHIX_BOOMDRIVE || secrets.TIMBER_CACHIX_BOOMDRIVE) || '' }}` <!-- boom: allow environment -->

#### Scenario: Two components, two installations naming one credential

- **WHEN** the policy declares `site` and `api`, and `site`'s `live` and `api`'s `live`, each run by `ci = "github-actions"`, each name `credentials = { CLOUDFLARE_API_TOKEN = "cf-production" }` through an adapter that takes credentials
- **THEN** the step's `credentials` is one line for `cf-production`, given where the dispatch names `api` and `live` or `site` and `live`

#### Scenario: An installation a host applies

- **WHEN** the policy's only installation names `runs = { kind = "timber/apply" }` and a target naming `credential = "dash0-dashboards"`
- **THEN** the step names no `credentials`

### Requirement: A credential's value is the job's variable or the repository's secret

A credential's line SHALL give `<name>=` and the value of the job's
variable `TIMBER_<NAME>` where a step before timber's set it, else of
the secret `TIMBER_<NAME>`, where `<NAME>` is the credential's name in
capitals with each `-` as `_`. timber writes no value: the line reads
both when the job runs (`no-credential-in-the-repository`,
`timber-keeps-no-credential`).

#### Scenario: A name with a dash

- **WHEN** an installation applied in CI names the credential `gh-release`
- **THEN** its line reads `env.TIMBER_GH_RELEASE || secrets.TIMBER_GH_RELEASE`, and the workflow holds no token

### Requirement: A credential the workflow cannot pass is refused

Where two credentials' names give one `TIMBER_<NAME>`, or a credential's
name holds a character other than letters, digits, `-` and `_`, the
command SHALL refuse, naming each such credential and the installations
that name it, and write nothing.

#### Scenario: Two names, one secret

- **WHEN** one installation applied in CI names the credential `cf-prod` and another `cf_prod`
- **THEN** `timber init actions` exits 1 naming `cf-prod`, `cf_prod`, `TIMBER_CF_PROD` and each installation, and the workflow is not written

### Requirement: The same policy writes the same file

The workflow SHALL be made, byte for byte, from the policy's answers at
the landed head, the governed branch and the targets' credentials alone:
it names no revision, host, drive, bindings file or timber version.

#### Scenario: Two heads of one policy

- **WHEN** `timber init actions` writes the workflow at one landed head, and runs again at a later landed head whose policy answers the same, on another host
- **THEN** the second run finds the file as timber writes it, leaves it and exits 0

### Requirement: The job leaves room for one step of the repository's own

The job's steps SHALL begin with `# timber: your own step, before
timber's action` and `# timber: end of your own step`, at the steps'
indentation, nothing between them as timber writes them, before timber's
action. The repository MAY write one step between them, and timber SHALL
write nothing there and name no tool there.

#### Scenario: The room as written

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job's `steps:` is followed by the two `# timber:` lines, at six spaces, with nothing between, and then by `- uses: boomdrivedev/timber-action@v1`

### Requirement: The room holds one step of the job's, pinned by its commit

The lines between the two `# timber:` lines SHALL read as one entry of
the job's steps at most, reaching nothing beyond that list, and a `uses`
among them SHALL name a local action, `./…`, or an action at a full
commit hash, `@` and 40 hexadecimal digits. A file whose room breaks any
of this SHALL be left, `--force` or not, its line named.

#### Scenario: Two steps in the room

- **WHEN** the room holds two steps
- **THEN** `timber init actions --force` leaves the file, names the second step's first line as a second step of the repository's own, and exits 1

#### Scenario: A line that leaves the steps

- **WHEN** the room's lines end with `    environment: production`, at the job's indentation <!-- boom: allow environment -->
- **THEN** `timber init actions --force` leaves the file, names that line as leaving the job's steps, and exits 1

#### Scenario: An action at a tag

- **WHEN** the room holds `- uses: 1password/load-secrets-action@v2`
- **THEN** `timber init actions` leaves the file, names the line and says the action is named at a full commit hash, and exits 1

#### Scenario: An action at its commit

- **WHEN** the room holds one step, `- uses: 1password/load-secrets-action@` and 40 hexadecimal digits, with its `with` and `env`
- **THEN** `timber init actions` says the file is as timber writes it, with the repository's own step, and exits 0
