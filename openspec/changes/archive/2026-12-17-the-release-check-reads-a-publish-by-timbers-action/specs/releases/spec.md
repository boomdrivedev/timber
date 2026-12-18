## MODIFIED Requirements

### Requirement: Main's publish job publishes and follows each landing

On each push to `main` that a sluice landing made, `ci.yml`'s job
`publish` SHALL publish the pushed commit, then follow each version the
publish names, by one step of timber's action
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`). It
SHALL be the only job granted `id-token: write`, SHALL run no step of
the build or its tests, and the `publish` jobs SHALL run one at a time,
none in progress cancelled.

#### Scenario: The workflow

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** `publish` runs only where the `landing` job found a `Sluice-Tested` trailer, runs one step, `boomdrivedev/timber-action` at a full commit hash with `registry` and `drive`, and is the one job with `id-token: write`
- **AND** its group allows one at a time, with `cancel-in-progress: false`

#### Scenario: A test job given the identity

- **WHEN** the `fast` job is granted `id-token: write`
- **THEN** `root:release` fails, naming `fast`

## ADDED Requirements

### Requirement: Main's publish job is one step of timber's action

The `publish` job's one step SHALL be `boomdrivedev/timber-action` with
the inputs `registry` and `drive`, at a released tag, `v<major>` or
`v<major>.<minor>.<patch>`, or at a commit by its full 40-hex hash, the
form a stuck release's fix build takes
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).
`root:release` SHALL refuse each other step, naming it
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`).

#### Scenario: A publish by a released action

- **WHEN** the step names `boomdrivedev/timber-action@v1` in place of the full commit hash
- **THEN** `root:release` passes, and reads nothing of the timber the action installs

#### Scenario: A short hash

- **WHEN** the step names `boomdrivedev/timber-action@ac1f566`
- **THEN** `root:release` fails, naming `ac1f566` as neither a released tag nor a full commit hash

#### Scenario: No drive

- **WHEN** the step gives no input `drive`
- **THEN** `root:release` fails, naming `boomdrivedev/timber-action` and `drive`

### Requirement: Main's publish job installs nothing by hand

No step of the `publish` job SHALL run `curl`, `sha256sum` or `tar`, or
install Nix: timber's action installs timber and checks its digest, and
the job installs no Nix
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`).
`root:release` SHALL name each one it finds.

#### Scenario: A hand-written install

- **WHEN** the job checks out the repository, installs timber with `curl`, `sha256sum` and `tar`, and runs `timber publish` and `timber follow` in steps of its own
- **THEN** `root:release` fails, naming `curl`, `sha256sum` and `tar`, the step `Install timber`, and `boomdrivedev/timber-action`

#### Scenario: A publish that installs Nix

- **WHEN** a step of `cachix/install-nix-action@v31` comes before the step of timber's action
- **THEN** `root:release` fails, naming `install-nix-action` as an install of Nix, and the step `cachix/install-nix-action@v31` beside timber's action
