## MODIFIED Requirements

### Requirement: Each Linux archive is built on its own system

`cli:dist-<system>` SHALL build `timber` with `cargo zigbuild`,
`--release --locked`, for its system's musl target, in a target folder
of its own, and pack it alone into `timber-<system>.tar.gz` as the
task's output. Each task SHALL refuse to run on another system, naming
both, and pack nothing. Each SHALL fail unless the binary prints its
revision line and asks for no program interpreter
(`a-timber-release-runs-on-a-runner-with-no-nix@333abd580bb6`).

#### Scenario: Another system

- **WHEN** `sh crates/timber/dist.sh x86_64-linux` runs on an Apple-silicon Mac
- **THEN** it exits non-zero, naming `x86_64-linux` and `aarch64-darwin`, and packs nothing

#### Scenario: A Linux archive

- **WHEN** `cli:dist-x86_64-linux` runs on an `x86_64` Linux runner that proto alone set up from `.prototools`
- **THEN** `timber-x86_64-linux.tar.gz` holds `timber` alone, which asks for no program interpreter and whose `timber --version` begins `timber revision ` and the checkout's HEAD

## ADDED Requirements

### Requirement: The Linux archives link with the tree's zig

`cli:dist-<system>` SHALL compile the C code of timber's crates and link
the binary with the zig and cargo-zigbuild that `.prototools` pins, on
a host and on a pool set up by proto alike, and SHALL fail, naming both
releases, where the zig or the cargo-zigbuild it runs is another
release. The devenv shell SHALL give no C compiler of its own for the
archives
(`the-linux-archives-build-with-zig-from-the-trees-pins@abbffdfad5ef`).

#### Scenario: A zig other than the pin

- **WHEN** the zig that `dist.sh` runs answers a release other than the one `.prototools` pins
- **THEN** it exits non-zero, naming both releases, and builds nothing

#### Scenario: The shell's tools

- **WHEN** `moon run root:toolchain` runs in the devenv shell
- **THEN** it names zig and cargo-zigbuild at their `.prototools` pins, and fails naming the tool where either is another release
