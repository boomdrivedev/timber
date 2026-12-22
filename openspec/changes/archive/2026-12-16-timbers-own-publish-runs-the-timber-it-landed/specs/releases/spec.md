## MODIFIED Requirements

### Requirement: The pool's run job pushes each archive's cache entry

The run job of timber's pool SHALL run `timber push --left` as the
repository's own step, after the checks, in the checkout that they ran
in, so each archive's cache entry is in timber's store before the
landing
(`a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`).
The step SHALL run the timber of the combination the checks ran,
`github:boomdrivedev/timber/${{ inputs.combination }}`, never a release
(`timbers-own-publish-runs-the-timber-it-landed`).

#### Scenario: The run job's own steps

- **WHEN** `root:release` reads `.github/workflows/sluice.yml`
- **THEN** its run job's own steps run `timber push --left` in `$SLUICE_CHECKOUT`, with timber at `github:boomdrivedev/timber/${{ inputs.combination }}`

#### Scenario: Two timbers

- **WHEN** the run job's step runs `github:boomdrivedev/timber/v0.16.1`, and the `publish` job the timber of the commit it publishes
- **THEN** `root:release` fails, naming the run job, `github:boomdrivedev/timber/v0.16.1` and `github:boomdrivedev/timber/${{ inputs.combination }}`

### Requirement: Main's publish job publishes and follows each landing

On each push to `main` that a sluice landing made, `ci.yml`'s job
`publish` SHALL run `timber publish` on the pushed commit, then `timber
follow` with the version it named, each by that commit's timber,
`github:boomdrivedev/timber/${{ github.sha }}`. It SHALL be the only job
granted `id-token: write`, SHALL run no step of the build or its tests,
and the `publish` jobs SHALL run one at a time, none in progress
cancelled (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`).

#### Scenario: The workflow

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** `publish` runs only where the `landing` job found a `Sluice-Tested` trailer, runs `timber publish` and then `timber follow`, each with timber at `github:boomdrivedev/timber/${{ github.sha }}`, and is the one job with `id-token: write`
- **AND** its group allows one at a time, with `cancel-in-progress: false`

#### Scenario: A test job given the identity

- **WHEN** the `fast` job is granted `id-token: write`
- **THEN** `root:release` fails, naming `fast`

#### Scenario: A publish at a release

- **WHEN** the `publish` job runs `github:boomdrivedev/timber/v0.16.1`
- **THEN** `root:release` fails, naming `publish`, `github:boomdrivedev/timber/v0.16.1` and `github:boomdrivedev/timber/${{ github.sha }}`
