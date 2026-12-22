## ADDED Requirements

### Requirement: The job names the store's address and token, and a GitHub release's token

The job SHALL set `SECRETSPEC_PROVIDER` from the variable, and
`OP_SERVICE_ACCOUNT_TOKEN` from the secret, of that name that GitHub
gives the dispatch's installation, and then, in order by name, each
credential that a `github_release` target applied in `github-actions`
names as `${{ github.token }}`, the job's own token. It SHALL name no
other credential
(`timber-gets-each-credential-through-secretspec@d5d0a6b47446`).

#### Scenario: One installation's store

- **WHEN** the policy's installation `cache-darwin` names `runs = { ci = "github-actions" }` and a Nix cache target with `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`
- **THEN** the job sets `SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}` and `OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}` alone, the workflow holds no `CACHIX_BOOMDRIVE`, and the answer names `cache-darwin` with `CACHIX_BOOMDRIVE` in its store

#### Scenario: Two installations, each its store

- **WHEN** `site`'s `live` names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }` and `api`'s `preview` names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION", AWS_SHARED_CREDENTIALS_FILE = "AWS_STAGING" }`, each run by `ci = "github-actions"`
- **THEN** the answer names `api`'s `preview` with `AWS_STAGING` and `CF_PRODUCTION`, then `site`'s `live` with `CF_PRODUCTION`, each in its own store

#### Scenario: An installation that a host applies

- **WHEN** the policy's only installation names `runs = { kind = "timber/apply" }` and a target naming `credential = "DASH0_DASHBOARDS"`
- **THEN** the answer names no installation, and the workflow holds no `DASH0_DASHBOARDS`

#### Scenario: A GitHub release's token in the job

- **WHEN** the installation `github` of `timber`, run by `ci = "github-actions"`, names `target.github_release = { credential = "TIMBER_RELEASES", assets = [] }`
- **THEN** the job sets `TIMBER_RELEASES: ${{ github.token }}` after the store's two lines, and the answer names `github` with `TIMBER_RELEASES` as the job's token

## MODIFIED Requirements

### Requirement: The workflow is one job of one step, timber's action

The workflow `timber` SHALL grant the workflow no permission and hold one
job, `timber`, granted `contents: write`, `deployments: write`,
`id-token: write` and `packages: write` alone, whose one step is
`boomdrivedev/timber-action` with `drive` from `TIMBER_DRIVE` alone, and
no other step (`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: A policy of no installation and no pattern

- **WHEN** `timber init actions` runs at a landed head whose policy declares no installation, no channel pattern and no `[workflow]`
- **THEN** the workflow holds `name: timber`, `permissions: {}` and the one job `timber`, whose permissions are `contents: write`, `deployments: write`, `id-token: write` and `packages: write`, and whose one step is `uses: boomdrivedev/timber-action@v1` with `drive: ${{ vars.TIMBER_DRIVE }}`, and no `credentials` and no `registry`

#### Scenario: No step but timber's action

- **WHEN** the policy declares an installation applied in CI that names a credential
- **THEN** the job's `steps:` is followed at once by `- uses: boomdrivedev/timber-action@v1`, and the job holds no other step and no line for a step of the repository's own

## REMOVED Requirements

### Requirement: The step reads each credential from one secret, and a GitHub release's from the job's token

**Reason**: The job holds no credential's value; it holds the store's address and token.

**Migration**: "The job names the store's address and token, and a GitHub release's token".
