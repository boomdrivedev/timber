## ADDED Requirements

### Requirement: Policy shows the trust domains it pins

`timber policy` SHALL show, beneath the keeping time, each root that
pins a trust domain, with its name and the domain's digest, or that the
policy pins none, and its JSON SHALL carry them as `domains`, value for
value with the core's answer
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A pinned domain shown

- **WHEN** `timber policy` runs at a head whose policy file holds `[roots.local]` with `domain = "sha256:9be0…"`
- **THEN** it shows the root `local` pinning `sha256:9be0…`, and with `--json` the document's `domains` names `local` with that digest, and the exit is 0

#### Scenario: No domain pinned

- **WHEN** `timber policy --json` runs at a head whose policy file pins no domain
- **THEN** the document's `domains` answers `ok` with an empty list as its value, in the form of `cache` and `channels` beside it

### Requirement: Init takes no repository and no drive

`timber init` SHALL take `--key`, `--second-key` and `--json`, read no
repository and no landing, and make or answer the host's local trust
domain whatever folder it runs in and whatever drive `TIMBER_DRIVE`
names.

#### Scenario: init outside any repository

- **WHEN** the built binary runs `timber init` in a folder that is no git repository, on a host whose ledger holds no entry
- **THEN** it is refused naming `--key` and exits 1, and reads no repository

## MODIFIED Requirements

### Requirement: Each command calls the one core and renders its answer

`timber publish`, `timber verify`, `timber status`, `timber
sync`, `timber push`, `timber rebuild`, `timber promote`,
`timber policy` and `timber init` SHALL each turn their arguments into
one question to the core and render the core's answer; no command SHALL
read a seam, a file of the record or the history itself, or compute a
version, a digest, a signer or a channel of its own (56, core.31).

#### Scenario: The same answer through the command line

- **WHEN** a version is published over the fakes through the command line with `--json`, and the same question is put to the core directly over an identical binding
- **THEN** the printed JSON is the core's answer, value for value
