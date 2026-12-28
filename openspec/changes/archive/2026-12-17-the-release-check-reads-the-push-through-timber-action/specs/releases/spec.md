## REMOVED Requirements

### Requirement: The pool's run job pushes each archive's cache entry

**Reason**: The run job pushes by timber's action, and no accepted claim
asks that the push run the timber that the publish runs. The design's
ruling of 2026-12-17: "The one-timber sentence stands on a withdrawn
decision, and no accepted claim carries it."

**Migration**: "The pool's run job pushes each archive's cache entry by
timber's action" takes its place.

## ADDED Requirements

### Requirement: The pool's run job pushes each archive's cache entry by timber's action

Among the repository's own steps, the pool's run job SHALL run
`boomdrivedev/timber-action/push` at any ref. Its `checkout` SHALL be
the output `checkout` of the job's step of `boomdrivedev/sluice-action`.
The step pushes each archive's cache entry from the checkout the checks
ran in (`timbers-action-pushes-a-checks-jobs-cache-entries@d03bba119e99`).
A step that runs timber by hand is no such push
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`).

#### Scenario: The run job's own steps

- **WHEN** `root:release` reads `.github/workflows/sluice.yml`
- **THEN** its run job's own steps run `boomdrivedev/timber-action/push` with `checkout: ${{ steps.sluice.outputs.checkout }}`, where `sluice` is the id of the job's step of `boomdrivedev/sluice-action`

#### Scenario: A push at another ref

- **WHEN** the push names `boomdrivedev/timber-action/push` at a full commit hash in place of `v1`
- **THEN** `root:release` passes, and reads no timber version of the push or of the publish

#### Scenario: A push with no checkout

- **WHEN** the push names no `checkout`
- **THEN** `root:release` fails, naming the push and the sluice step's `${{ steps.sluice.outputs.checkout }}`

#### Scenario: A checkout that is not the sluice step's

- **WHEN** the push's `checkout` is `${{ github.workspace }}`
- **THEN** `root:release` fails, naming that checkout and the sluice step's `${{ steps.sluice.outputs.checkout }}`

#### Scenario: No push

- **WHEN** the run job's own steps hold no step of `boomdrivedev/timber-action/push`
- **THEN** `root:release` fails, naming `boomdrivedev/timber-action/push`

#### Scenario: A push that runs timber by hand

- **WHEN** the run job's own step runs `nix run "$TIMBER" -- push --left` in the sluice step's checkout
- **THEN** `root:release` fails, naming `boomdrivedev/timber-action/push`

#### Scenario: A cache entry the publish's timber cannot render

- **WHEN** the push ran timber 0.18.0 through `timber-action/push@v1`, the `publish` job runs timber v0.16.1, and the publish renders no cache entry of `timber-x86_64-linux.tar.gz`'s build from the store
- **THEN** the publish refuses the version whole, naming the output and its build, and claims, packs and names nothing (`a-version-with-one-refused-artifact-is-refused-whole@9f2e272be4b5`; the conformance case "an entry missing from the store")
