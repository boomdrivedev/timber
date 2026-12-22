## MODIFIED Requirements

### Requirement: Main's publish job publishes and follows each landing

On each push to `main` that a sluice landing made, `ci.yml`'s job
`publish` SHALL run `timber publish` on the pushed commit, then `timber
follow` with the version it named. It SHALL be the only job granted
`id-token: write`, SHALL run no step of the build or its tests, and the
`publish` jobs SHALL run one at a time, none in progress cancelled
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`).

#### Scenario: The workflow

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** `publish` runs only where the `landing` job found a `Sluice-Tested` trailer, runs `timber publish` and then `timber follow`, and is the one job with `id-token: write`
- **AND** its group allows one at a time, with `cancel-in-progress: false`

#### Scenario: A test job given the identity

- **WHEN** the `build` job is granted `id-token: write`
- **THEN** `root:release` fails, naming `build`
