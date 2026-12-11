## MODIFIED Requirements

### Requirement: Every branch's gate requires check-static alone

timber's `.config/sluice.toml` SHALL require `#check-static` alone of
every branch it names, for the projects a candidate affects, so no test,
and no nix or site build, runs in any gate. The tasks tagged
`check-static` SHALL be the tree's format, lint and typecheck tasks and
`cli:schema-generated`, which builds and runs a program that checks the
drive profile's events against weir's generator, and no other, each
keeping its layer's tag, so agents and people run every layer by hand
(core.25).

#### Scenario: timber's policy

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** `[branches."bolt/*"]` and `[branches.main]` each require `#check-static` and nothing else

#### Scenario: The static checks

- **WHEN** moon lists every project's tasks tagged `check-static`
- **THEN** they are `root:format`, `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`, `nix:lint`, `nix:typecheck`, `typecheck` and `lint` of `seams`, `core`, `verify`, `fakes`, `conformance` and `cli`, and `cli:schema-generated`, each tagged `check-fast` too, and no test among them

#### Scenario: The flake's evaluation builds nothing

- **WHEN** `nix:typecheck` runs
- **THEN** it evaluates the flake's packages and modules offline and read-only against a dummy store, and builds nothing
