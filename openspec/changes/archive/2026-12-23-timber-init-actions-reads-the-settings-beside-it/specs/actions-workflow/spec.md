# Spec Delta

## ADDED Requirements

### Requirement: The workflow says that it is written from the policy beside it

The workflow's first line SHALL say that `timber init actions` wrote it
from the policy beside it, the one that the same tree holds, and SHALL
name no landed head and no revision
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: The header's first line

- **WHEN** `timber init actions` writes the workflow
- **THEN** its first line is ``# Written by `timber init actions` from the policy beside it:``, and no line of the file names a landed head

## MODIFIED Requirements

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

The workflow SHALL run on a push of the governed branch, the one that
`--branch` names, `main` by default, and of each branch that a channel
pattern of the policy names, a pattern's `<prefix>/*` written
`'<prefix>/**'`, each once, in order by prefix after the governed branch
(`each-bolt-moves-an-alpha-channel-of-its-own`).

#### Scenario: No channel pattern

- **WHEN** the checkout's policy declares no channel pattern
- **THEN** the workflow's `push` names `branches: [main]`

#### Scenario: Two patterns, one branch named twice

- **WHEN** the policy declares the components `site` and `api`, `[channels.site."alpha/*"]` and `[channels.api."alpha/*"]` each naming `branches = "bolt/*"`, and `[channels.api."lts/*"]` naming `branches = "release/*"`
- **THEN** the workflow's `push` names `branches: [main, 'bolt/**', 'release/**']`

### Requirement: The same policy writes the same file

The workflow SHALL be made, byte for byte, from the governed branch, the
channel patterns, the commit of timber's action and the credentials of
each `github_release` target applied in CI, as the checkout's policy
declares them, alone. It SHALL name no revision, host, drive, registry,
bindings file, installation, other credential or timber version.

#### Scenario: Two heads of one policy

- **WHEN** `timber init actions` writes the workflow in a checkout, and runs again in a checkout of a later commit whose policy declares the same, on another host
- **THEN** the second run finds the file as timber writes it, leaves it and exits 0

#### Scenario: Credentials leave the file as it is

- **WHEN** two policies declare the same channel patterns, and one names an installation applied in CI with a Nix cache's credential where the other names none
- **THEN** the two workflows' bytes are the same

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
