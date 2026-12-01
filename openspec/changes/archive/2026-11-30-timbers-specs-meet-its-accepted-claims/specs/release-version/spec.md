## MODIFIED Requirements

### Requirement: The release's binaries are built from the release commit with nothing given

CI's binaries job SHALL make the release commit with
`release-commit.sh`, refuse unless its id is the version job's, and
build it with `nix build .#default` given no variable, no `--impure` and
no argument. It SHALL fail unless the binary's `timber --version` names
that commit as its revision and names no version
(`timbers-binary-names-its-revision-and-its-build`).

#### Scenario: The binaries job

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job runs `sh release-commit.sh "${TAG#v}"`, compares its commit with the version job's, runs `nix build .#default` with no `--impure`, and fails unless `timber --version` begins `timber revision <that commit>, built by `

## ADDED Requirements

### Requirement: Main's binary names the commit built and no version

CI's build job SHALL build main's package with `nix build .#default`
and fail unless the binary's `timber --version` names the commit built
as its revision and names no version
(`timbers-binary-names-its-revision-and-its-build`,
`the-scaffold-is-sluices-and-the-binary-names-its-revision`).

#### Scenario: The build job

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the build job runs `nix build .#default` and fails unless `timber --version` begins `timber revision $(git rev-parse HEAD), built by `, and neither it nor the binaries job matches a version before `revision`

