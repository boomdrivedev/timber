# Spec Delta

## MODIFIED Requirements

### Requirement: Each archive is built on its own system

`cli:dist-<system>`, for `x86_64-linux`, `aarch64-linux` and
`aarch64-darwin`, SHALL build `timber` and `docker-credential-timber`
with `cargo zigbuild --release --locked` for its system's target in a
target folder of its own, and pack them alone into
`timber-<system>.tar.gz`. Each SHALL refuse another system, naming both,
packing nothing. Each SHALL fail unless both name their revision and, on
Linux, ask for no program interpreter, or, on macOS, link no library
outside `/usr/lib` and `/System`.

#### Scenario: Another system

- **WHEN** `sh crates/timber/dist.sh x86_64-linux` runs on an Apple-silicon Mac
- **THEN** it exits non-zero, naming `x86_64-linux` and `aarch64-darwin`, and packs nothing

#### Scenario: A Linux archive

- **WHEN** `cli:dist-x86_64-linux` runs on an `x86_64` Linux runner that proto alone set up from `.prototools`
- **THEN** `timber-x86_64-linux.tar.gz` holds `timber` and `docker-credential-timber` alone, neither asking for a program interpreter, `timber --version` beginning `timber revision ` and the checkout's HEAD, and `docker-credential-timber version` beginning `docker-credential-timber revision ` and the same HEAD

#### Scenario: The macOS archive

- **WHEN** `cli:dist-aarch64-darwin` runs on an Apple-silicon Mac
- **THEN** `timber-aarch64-darwin.tar.gz` holds `timber` and `docker-credential-timber` alone, whose `otool -L` names only libraries under `/usr/lib` and `/System`, `timber --version` beginning `timber revision ` and the checkout's HEAD, and `docker-credential-timber version` beginning `docker-credential-timber revision ` and the same HEAD

#### Scenario: A macOS binary that links a library of Nix

- **WHEN** the `timber` or the `docker-credential-timber` that `cli:dist-aarch64-darwin` built links a library under `/nix/store`
- **THEN** it exits non-zero, naming the binary and the library, and packs nothing
