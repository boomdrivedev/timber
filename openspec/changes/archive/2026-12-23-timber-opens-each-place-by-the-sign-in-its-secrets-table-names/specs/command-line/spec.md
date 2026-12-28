# Spec Delta

## MODIFIED Requirements

### Requirement: Init actions names what each installation's store holds

Where it writes the file or leaves it as timber writes it, `timber init
actions` SHALL name each installation applied in CI, by component and
then name, with each key that its place holds, or that it names none, and
each credential that is the job's own token and needs no place. It SHALL
print no value and name no provider
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-keeps-no-credential`).

#### Scenario: The cache's credential in its store

- **WHEN** the policy's installation `cache-darwin`, run by `ci = "github-actions"`, names a Nix cache target with `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`
- **THEN** it names `cache-darwin`, its place and `CACHIX_BOOMDRIVE`, and its words hold no value of the credential

#### Scenario: A GitHub release's token

- **WHEN** the policy's installation `github`, run by `ci = "github-actions"`, names a GitHub release target with `credential = "GH_RELEASE"`
- **THEN** it says that `GH_RELEASE` is the job's own token, and its words name no `SECRETSPEC_PROVIDER` for `github`
