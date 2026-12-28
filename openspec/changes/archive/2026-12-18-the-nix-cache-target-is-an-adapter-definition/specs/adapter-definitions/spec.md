## MODIFIED Requirements

### Requirement: The repository's definition stands over the host's, and the host's over timber's own

An adapter's name SHALL be answered by the repository's definition at
the landed revision where it writes one, else by the host's, else by
timber's own, a code profile or a definition timber ships. The one that
stands SHALL be taken whole; no key SHALL be taken from another
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: The repository's definition over timber's own

- **WHEN** timber ships `alchemy`, and the repository's file at the landed head defines `[adapters.alchemy]` with an apply of its own
- **THEN** an apply of an installation naming `alchemy` runs the repository's apply alone

#### Scenario: The host's definition over timber's code

- **WHEN** the host's bindings file defines `[adapters.dash0]`
- **THEN** an apply of an installation naming `dash0` runs the host's definition, and not timber's Dash0 target

#### Scenario: A name no source defines

- **WHEN** an installation names `target.fly`, and neither the repository, nor the host, nor timber defines `fly`
- **THEN** apply is absent naming `fly`, and no program is run

#### Scenario: The host's definition over timber's shipped definition

- **WHEN** timber ships `nix_cache`, and the host's bindings file defines `[adapters.nix_cache]` with an apply of its own
- **THEN** an apply of an installation naming `nix_cache` runs the host's apply alone
