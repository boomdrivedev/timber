## MODIFIED Requirements

### Requirement: The repository binds the build and the projections

The binding SHALL take the build, the projections and the targets from
the repository, not the host (92): moon is bound as the build, its tasks
named per output in the policy file at the landed revision (C.3), and
the file and image projections are bound by their ecosystem names, the
policy file naming each output's (C.10, C.11). The policy seam SHALL be
bound to the policy file at the landed revision (C.10).

#### Scenario: The bindings file names no build

- **WHEN** the bindings file names a store, a landing and a signer and nothing else
- **THEN** publish asks moon to ensure the outputs the policy file declares where the landing carries no verdicts, and to restore them from their entries where it carries verdicts, and packs each with the projection the policy file names for it

#### Scenario: A build named in the host's file

- **WHEN** the bindings file holds a `[build]` table
- **THEN** publish and verify answer unreadable naming the table, since the build is the repository's to bind

#### Scenario: The targets are the repository's

- **WHEN** the bindings file names a store, a landing and a signer and nothing else, and `timber apply` runs
- **THEN** the binding holds the target `nix_cache`, reading through a store binding of its own that is not made
