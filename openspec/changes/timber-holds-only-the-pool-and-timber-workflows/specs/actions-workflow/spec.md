## MODIFIED Requirements

### Requirement: The workflow is one job of one step, timber's action

The workflow SHALL be named `timber`, grant the workflow no permission,
and hold one job, `timber`, granted `contents: write`,
`deployments: write`, `id-token: write` and `packages: write` alone,
whose one step is `boomdrivedev/timber-action`, at `v1`, or at the
commit the policy's `[workflow] action` names, with `drive` from the
variable `TIMBER_DRIVE`, `credentials` from the secret
`TIMBER_CREDENTIALS` and no `registry`, and no other step
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: A policy of no installation and no pattern

- **WHEN** `timber init actions` runs at a landed head whose policy declares no installation, no channel pattern and no `[workflow]`
- **THEN** the workflow holds `name: timber`, `permissions: {}` and the one job `timber`, whose permissions are `contents: write`, `deployments: write`, `id-token: write` and `packages: write`, and whose one step is `uses: boomdrivedev/timber-action@v1` with `drive: ${{ vars.TIMBER_DRIVE }}` and `credentials: ${{ secrets.TIMBER_CREDENTIALS }}`, and no `registry`

#### Scenario: No step but timber's action

- **WHEN** the policy declares an installation applied in CI that names a credential
- **THEN** the job's `steps:` is followed at once by `- uses: boomdrivedev/timber-action@v1`, and the job holds no other step and no line for a step of the repository's own

## ADDED Requirements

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
