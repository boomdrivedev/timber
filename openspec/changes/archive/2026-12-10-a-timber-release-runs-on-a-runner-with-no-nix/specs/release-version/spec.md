# Spec Delta

## ADDED Requirements

### Requirement: Each release carries Linux binaries that need no Nix

Each timber release SHALL carry `timber-x86_64-linux.tar.gz` and
`timber-aarch64-linux.tar.gz`, each holding a `timber` linked static
against musl, which runs on a GitHub-hosted runner with no Nix and needs
no library under `/nix/store`
(`a-timber-release-runs-on-a-runner-with-no-nix`). CI's binaries job
SHALL install no Nix, and SHALL fail unless each binary runs on the
runner that built it and, on Linux, asks for no program interpreter.

#### Scenario: The Linux binaries' targets

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job builds `x86_64-unknown-linux-musl` on `ubuntu-latest` as `x86_64-linux` and `aarch64-unknown-linux-musl` on `ubuntu-24.04-arm` as `aarch64-linux`, installs `musl-tools` on Linux, and packs `timber-${{ matrix.system }}.tar.gz` from `target/$TARGET/release`

#### Scenario: No Nix in the binaries job

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job uses no `install-nix-action` and runs no `nix build`, `nix eval` or `nix shell`, so its run of each binary is on a runner with nothing in `/nix/store`

#### Scenario: A Linux binary that asks for an interpreter

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job, on Linux, writes `readelf -lW` of the binary it built to a file, and fails where the file names a program interpreter

#### Scenario: The release waits on every binary

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the release job needs the binaries job, and publishes the `timber-*.tar.gz` assets it made

## MODIFIED Requirements

### Requirement: The release's binaries are built from the release commit with nothing given

CI's binaries job SHALL make the release commit with
`release-commit.sh`, refuse unless its id is the version job's, and
build it with `cargo build --release --locked -p timber` for the job's
target, by the Rust that `rust-toolchain.toml` names, given no variable
and no version. It SHALL fail unless the binary's `timber --version`
names that commit as its revision and names no version
(`timbers-binary-names-its-revision-and-its-build`).

#### Scenario: The binaries job

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job runs `sh release-commit.sh "${TAG#v}"`, compares its commit with the version job's, runs `rustup toolchain install` and `cargo build --release --locked -p timber --target "$TARGET"`, names no `TIMBER_REVISION`, and fails unless `timber --version` begins `timber revision <that commit>, built by `

#### Scenario: The macOS binary

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job builds `aarch64-apple-darwin` on `macos-latest` as `aarch64-darwin` by the same cargo build, and packs `timber-aarch64-darwin.tar.gz`

### Requirement: A build takes its version from its tree alone

timber's flake SHALL version its package by `Cargo.toml`'s
`[workspace.package]` version and nothing else, and no part of the
release SHALL hand a build a version by a variable, an argument or an
impure read.

#### Scenario: Nothing hands a build a version

- **WHEN** `root:release` reads `flake.nix` and `.github/workflows/ci.yml`
- **THEN** neither names `TIMBER_VERSION`, `flake.nix` calls no `getEnv`, and the workflow passes `--impure` to no `nix build`

#### Scenario: The flake's package names the tree's version

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the build job fails unless `nix eval --raw .#default.version` gives `0.0.0`, and the version job fails unless, on the release commit it makes, it gives `${tag#v}`
