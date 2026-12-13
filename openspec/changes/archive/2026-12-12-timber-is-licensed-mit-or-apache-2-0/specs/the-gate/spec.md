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
- **THEN** they are `root:format`, `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`, `root:lint-cargo-deny`, `nix:lint`, `nix:typecheck`, `typecheck` and `lint` of `seams`, `core`, `verify`, `fakes`, `conformance` and `cli`, and `cli:schema-generated`, each tagged `check-fast` too, and no test among them

#### Scenario: The flake's evaluation builds nothing

- **WHEN** `nix:typecheck` runs
- **THEN** it evaluates the flake's packages and modules offline and read-only against a dummy store, and builds nothing

## ADDED Requirements

### Requirement: No dependency binds timber's license

`root:lint-cargo-deny` SHALL read, by the cargo-deny `devenv.nix` pins,
the license of each crate that the workspace's build resolves, for every
target and every feature, against the list and the exceptions that
`deny.toml` holds, and SHALL fail naming each crate with no license or
with only licenses that neither allows. Each license that `deny.toml`
allows SHALL leave timber free to be MIT OR Apache-2.0
(a-tools-dependencies-leave-its-license-free).

#### Scenario: The tree as it is

- **WHEN** `root:lint-cargo-deny` runs over the tree
- **THEN** each crate's license, or one side of an OR in it, is on the list, `option-ext`'s MPL-2.0 is its exception, and it passes

#### Scenario: A crate whose license is off the list

- **WHEN** `root:lint-cargo-deny-cases` runs cargo-deny with the tree's `deny.toml` over a scratch workspace whose crate takes a crate under GPL-3.0
- **THEN** cargo-deny fails naming the crate and GPL-3.0

#### Scenario: A crate with no license

- **WHEN** `root:lint-cargo-deny-cases` runs cargo-deny with the tree's `deny.toml` over a scratch workspace whose crate takes a crate that names no license
- **THEN** cargo-deny fails naming the crate

#### Scenario: A crate that one side of an OR leaves free

- **WHEN** `root:lint-cargo-deny-cases` runs cargo-deny with the tree's `deny.toml` over a scratch workspace whose crate takes a crate under MIT OR GPL-3.0
- **THEN** cargo-deny passes

#### Scenario: A crate that only a feature or another platform takes

- **WHEN** `root:lint-cargo-deny-cases` runs cargo-deny with the tree's `deny.toml` over a scratch workspace whose crate takes a crate under LGPL-2.1 by a feature alone, and over one whose crate takes a crate under AGPL-3.0 for another platform alone
- **THEN** cargo-deny fails each, naming the license

#### Scenario: A crate under MPL-2.0

- **WHEN** `root:lint-cargo-deny-cases` runs cargo-deny with the tree's `deny.toml` over a scratch workspace whose crate takes a crate named `option-ext` under MPL-2.0, and over one whose crate takes a crate of another name under MPL-2.0
- **THEN** cargo-deny passes the first, and fails the second naming MPL-2.0
