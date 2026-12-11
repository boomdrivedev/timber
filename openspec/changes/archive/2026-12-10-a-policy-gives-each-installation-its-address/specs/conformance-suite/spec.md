## ADDED Requirements

### Requirement: The policy's group holds each installation's address

The policy's group SHALL hold a policy to carrying each installation's
address as declared, its rig declaring at a landed revision one
installation at an address and one with none, over the fake policy and
over the policy file; its scenario SHALL cite 136.

#### Scenario: Installations at their addresses

- **WHEN** the rig declares `cache`, following `beta` at `https://cache.acme.example`, and `prod`, manual and following `stable`, with no address, at a landed revision
- **THEN** installations answers `cache` at `https://cache.acme.example` and `prod` with no address

### Requirement: The keeper's group holds each installation's address

The keeper's group SHALL hold a keeper to recording each installation's
address with its policy and answering it as recorded, and to writing a
policy again where only an installation's address moved, over the fake
keeper and over timber's store for a drive. Its scenarios SHALL cite 61
and 63, and the one that reads a policy back 60 too.

#### Scenario: A policy's addresses recorded and read back

- **WHEN** a policy declaring `srv` at `https://srv.acme.example` and `desk` with no address is recorded, and the policies are asked
- **THEN** one policy is answered, `srv` at `https://srv.acme.example` and `desk` with no address, as given

#### Scenario: An address moved by a later landing

- **WHEN** a policy declaring `srv` at `https://srv.acme.example` is recorded, and then the same policy for a later revision with `srv` at `https://srv2.acme.example`
- **THEN** the policies answer both, in that order, each with its own address
