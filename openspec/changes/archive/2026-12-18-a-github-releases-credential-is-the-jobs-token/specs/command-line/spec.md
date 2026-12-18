## MODIFIED Requirements

### Requirement: Init actions names what each installation's secret holds

Where it writes the file or leaves it as timber writes it, `timber init
actions` SHALL name each installation applied in CI, by component and
then name, with each credential that its secret `TIMBER_CREDENTIALS`
holds a line `<name>=<value>` of, or that it holds none, and each
credential that is the job's own token, and print no value
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`timber-keeps-no-credential`).

#### Scenario: The cache's credential named

- **WHEN** the policy's installation `cache-darwin`, run by `ci = "github-actions"`, names a Nix cache target with `credential = "cachix-boomdrive"`
- **THEN** it names `cache-darwin` and `cachix-boomdrive` with `TIMBER_CREDENTIALS`, and its words hold no value of the credential

#### Scenario: A GitHub release's credential named

- **WHEN** the policy's installation `github`, run by `ci = "github-actions"`, names a GitHub release target with `credential = "gh-release"`
- **THEN** it says `github`'s `TIMBER_CREDENTIALS` holds no line and `gh-release` is the job's own token
