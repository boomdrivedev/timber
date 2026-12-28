## MODIFIED Requirements

### Requirement: The step reads every credential from one secret

The step SHALL take `credentials: ${{ secrets.TIMBER_CREDENTIALS }}` on
every run: the one secret that the dispatch's installation's secrets
hold, a line `<name>=<value>` for each credential that installation
names. The answer SHALL name each installation whose `runs` names
`ci = "github-actions"`, by component and then name, with the
credentials its target names, once each, in order by name; the workflow
names none of them (`timber-keeps-no-credential`).

#### Scenario: One installation's credential

- **WHEN** the policy declares the one component `flake`, and its installation `cache-darwin` names `runs = { ci = "github-actions" }` and `target.nix_cache = { cachix = "boomdrive", build = "packages", list = "set-aarch64-darwin", credentials = { CACHIX_AUTH_TOKEN = "cachix-boomdrive" } }`
- **THEN** the step's `credentials` is `${{ secrets.TIMBER_CREDENTIALS }}`, the workflow holds no `cachix-boomdrive` and no `cache-darwin`, and the answer names `cache-darwin` with the credential `cachix-boomdrive`

#### Scenario: Two installations, each its credentials

- **WHEN** the policy declares `site` and `api`, `site`'s `live` names `credentials = { CLOUDFLARE_API_TOKEN = "cf-production" }` and `api`'s `preview` names `credentials = { CLOUDFLARE_API_TOKEN = "cf-production", AWS_SHARED_CREDENTIALS_FILE = "aws-staging" }`, each through an adapter that takes credentials and each run by `ci = "github-actions"`
- **THEN** the answer names `api`'s `preview` with `aws-staging` and `cf-production`, then `site`'s `live` with `cf-production`

#### Scenario: An installation a host applies

- **WHEN** the policy's only installation names `runs = { kind = "timber/apply" }` and a target naming `credential = "dash0-dashboards"`
- **THEN** the answer names no installation, and the step's `credentials` is `${{ secrets.TIMBER_CREDENTIALS }}`
