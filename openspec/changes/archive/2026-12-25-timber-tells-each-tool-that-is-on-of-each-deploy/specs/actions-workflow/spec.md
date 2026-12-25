# Spec Delta

## MODIFIED Requirements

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

#### Scenario: Another tool told of a deploy

- **WHEN** `[integrations.tracker]` names `deployments = true` and `credential = "TRACKER"`, and `site/production` is run by `ci = "github-actions"`
- **THEN** the workflow holds no `TRACKER`, and the answer names `production` of `site` with `TRACKER` in its place
