## ADDED Requirements

### Requirement: Every gate requires the static and fast layers, and main's adds the archives

timber's `.config/sluice.toml` SHALL require `#check-static` and
`#check-fast` of `bolt/*`, and of `main` those two and each Linux
archive's `cli:dist-<system>`. No gate SHALL require `#check-tools` or a
live check's tag, which agents and people run by hand
(`each-gate-requires-the-layers-that-the-changes-risk-tier-asks-for`).
The tasks tagged `check-static` SHALL be the tree's format, lint and
typecheck tasks, `root:commits` and `cli:schema-generated`, each tagged
`check-fast` too (core.25).

#### Scenario: timber's policy

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** `[branches."bolt/*"]` requires `#check-static` and `#check-fast` and nothing else, and `[branches.main]` requires `#check-static`, `#check-fast`, `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` and nothing else

#### Scenario: The static checks

- **WHEN** moon lists every project's tasks tagged `check-static`
- **THEN** they are `root:format`, `root:commits`, `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`, `root:lint-cargo-deny`, `nix:lint`, `nix:typecheck`, `typecheck` and `lint` of `seams`, `core`, `verify`, `fakes`, `conformance` and `cli`, and `cli:schema-generated`, each tagged `check-fast` too, and no test among them

#### Scenario: The flake's evaluation builds nothing

- **WHEN** `nix:typecheck` runs
- **THEN** it evaluates the flake's packages and modules offline and read-only against a dummy store, and builds nothing

## REMOVED Requirements

### Requirement: A bolt's gate requires check-static alone, and main's adds the archives

**Reason**: The fast layer is in every gate. The person, 2026-12-17:
"Agents shouldn't be running by hand. They need to be part of the merge
sluice gate and then they could run by hand using sluice exec."

**Migration**: "Every gate requires the static and fast layers, and
main's adds the archives" gives each branch's required tasks.
