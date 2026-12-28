## ADDED Requirements

### Requirement: withVersion writes the version beside the binary

Each system's package `default` SHALL give `withVersion`, which takes
three release numbers and gives the package `timber` at that version:
each file of the package copied, `bin/timber` the same bytes, and
`bin/timber.version` holding the version. It SHALL compile nothing. A
text that is not three release numbers SHALL fail its evaluation, naming
it (`whatever-installs-timber-writes-timber-version-beside-its-binary`).

#### Scenario: A version's tag

- **WHEN** `nix:test` evaluates `packages.<system>.default.withVersion "98.76.54"` for each system
- **THEN** its `pname` is `timber`, its `version` is `98.76.54`, its build copies the package's files and writes `98.76.54` to `bin/timber.version`, and it builds nothing of timber's ("withVersion writes the version beside the binary" in `nix/tests/version.nix`)

#### Scenario: Not a version

- **WHEN** `nix:test` evaluates `packages.<system>.default.withVersion "0.88"`
- **THEN** the evaluation fails, naming `0.88`
