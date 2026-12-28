# Spec Delta

## ADDED Requirements

### Requirement: The job is handed each sign-in that the policy names

After `SECRETSPEC_PROVIDER`, the job SHALL set `TIMBER_SIGN_IN_<NAME>`, the
name in capitals, for each name in `sign_in` at the landed head, in its
order, from the secret of that name that GitHub gives the job. It SHALL set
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

After each sign-in, the job SHALL set, in order by name, each credential
that a `github_release` target applied in `github-actions` names, as
`${{ github.token }}`, the job's own token. It SHALL name no other
credential, and the answer SHALL name each installation applied in CI with
the keys that its place holds and the credentials that are the job's token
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

- **WHEN** the installation `github` of `timber`, run by `ci = "github-actions"`, names `target.github_release = { credential = "TIMBER_RELEASES", assets = [] }`
- **THEN** the job sets `TIMBER_RELEASES: ${{ github.token }}` after the address and each sign-in, and the answer names `github` with `TIMBER_RELEASES` as the job's token

## MODIFIED Requirements

### Requirement: The same policy writes the same file

The workflow SHALL be made, byte for byte, from the governed branch, the
channel patterns, the commit of timber's action, the names in `sign_in` and
the credentials of each `github_release` target applied in CI at the landed
head alone: it names no revision, host, drive, registry, bindings file,
installation, address, other credential or timber version.

#### Scenario: Two heads of one policy

- **WHEN** `timber init actions` writes the workflow at one landed head, and runs again at a later landed head whose policy answers the same, on another host
- **THEN** the second run finds the file as timber writes it, leaves it and exits 0

#### Scenario: Credentials leave the file as it is

- **WHEN** two policies declare the same channel patterns, and one names an installation applied in CI with a Nix cache's credential where the other names none
- **THEN** the two workflows' bytes are the same

## REMOVED Requirements

### Requirement: The job names the store's address and token, and a GitHub release's token

**Reason**: The job hands timber the place's sign-in under timber's own variable, and names no provider's. What it says of a GitHub release's token stands in a requirement of its own.
**Migration**: Run `timber init`, then `timber init actions --force`, and land the workflow.
