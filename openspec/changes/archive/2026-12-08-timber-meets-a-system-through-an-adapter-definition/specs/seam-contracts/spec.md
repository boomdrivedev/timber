## MODIFIED Requirements

### Requirement: The policy's environments

The policy SHALL answer environments, given a landed revision, with
every environment declared there, ordered by component and then name,
each with the channel it follows, the one made for it where it waits or
comes after another (41, C.10), whether it waits, whom it waits on, and
its target where it names one: its adapter, its settings and the
repository's definition of it, as written (136, C.10). Where none is
declared, the answer SHALL be an empty list, never absent.

#### Scenario: A manual environment and its target

- **WHEN** the policy at a revision declares `prod` of `web`, manual, following `stable`, approved by `box`, its target naming the profile `nix_cache` with settings
- **THEN** environments answers `prod` of `web` following the channel `prod` made for it, waiting on `box`, with its target's profile `nix_cache` and those settings

#### Scenario: No environment declared

- **WHEN** the policy at a revision declares no environment
- **THEN** environments answers an empty list

#### Scenario: Written and read back

- **WHEN** an environments answer with a target's settings is written in its machine-readable form and read back
- **THEN** it is the same, the settings included

#### Scenario: A target with the repository's definition, written and read back

- **WHEN** an environments answer whose target carries the repository's definition of its adapter is written in its machine-readable form and read back
- **THEN** it is the same, the definition included, and an answer whose target carries none reads back with none

### Requirement: The core is handed one binding

The core SHALL be handed the seams as one binding holding exactly one
store, one build, one landing, one policy, one keeper and one maker of
targets from definitions, the signers bound for the host, and any
number of projections by ecosystem and targets by the adapter each is
bound as (92), and SHALL reach no seam except through it (core.2). An
environment SHALL name its target's adapter, and the core SHALL find
that target by it.

#### Scenario: A binding with two projections

- **WHEN** a binding is made with two projections and one target
- **THEN** each projection is found by its ecosystem and the target by its profile, and the binding holds one store, one landing and one keeper

#### Scenario: Two environments of one profile

- **WHEN** two environments of two components both name the profile `nix_cache`, each with settings of its own
- **THEN** both reach the one target bound for `nix_cache`, each handed its own settings

## ADDED Requirements

### Requirement: The maker of targets from definitions

The binding's maker SHALL answer, given an adapter's name and the
repository's definition of it as written, a target that applies through
that definition, or unreadable naming the definition's table and what
it cannot read, before any target is asked anything
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A definition the maker reads

- **WHEN** the maker is handed `fly` and a definition that reads
- **THEN** it answers a target, which answers desired, current, apply and report as the definition gives them

#### Scenario: A definition the maker cannot read

- **WHEN** the maker is handed `fly` and a definition holding `command`
- **THEN** it answers unreadable naming `[adapters.fly]` and `command`
