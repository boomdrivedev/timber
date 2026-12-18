## RENAMED Requirements

- FROM: `### Requirement: The step reads every credential from one secret`
- TO: `### Requirement: The step reads each credential from one secret, and a GitHub release's from the job's token`

## MODIFIED Requirements

### Requirement: The step reads each credential from one secret, and a GitHub release's from the job's token

The step SHALL take `${{ secrets.TIMBER_CREDENTIALS }}` as its
`credentials` on every run, a line `<name>=<value>` for each credential
the dispatch's installation names. Each credential that a `github_release`
target applied in `github-actions` names SHALL be a line
`<name>=${{ github.token }}` after it, in order by name: the job's own
token, which `contents: write` lets release in its repository
(`timber-keeps-no-credential`).

#### Scenario: One installation's credential

- **WHEN** the policy declares the one component `flake`, and its installation `cache-darwin` names `runs = { ci = "github-actions" }` and `target.nix_cache = { cachix = "boomdrive", credential = "cachix-boomdrive", closures = ["set-aarch64-darwin"] }`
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
