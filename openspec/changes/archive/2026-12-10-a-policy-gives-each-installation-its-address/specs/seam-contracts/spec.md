## ADDED Requirements

### Requirement: The policy's installations carry each one's address

The policy's installations answer SHALL carry, for each installation, the
address the policy gives it, as written, or none where the policy gives
none (`an-installations-address-is-declared-in-its-policy`). The policy
SHALL carry it and act on none of it: no apply, publish, check or move
reads an installation's address.

#### Scenario: An installation at its address

- **WHEN** the policy at a revision declares `staging` of `web`, following `beta`, at the address `https://staging.acme.example`
- **THEN** installations answers `staging` of `web` following `beta`, at the address `https://staging.acme.example`

#### Scenario: An installation the policy gives no address

- **WHEN** the policy at a revision declares `prod`, to which it gives no address
- **THEN** installations answers `prod` with no address

### Requirement: An installation's address, written and read back

The installations answer's machine-readable form SHALL write an
installation's address under `address`, as text, as the policy file
writes it, and SHALL write no `address` for an installation that has
none. It SHALL read an installation written with no `address` as having
none (57).

#### Scenario: Written and read back

- **WHEN** an installations answer holding `staging` at `https://staging.acme.example` is written in its machine-readable form and read back
- **THEN** `staging` is written with `address` `"https://staging.acme.example"`, and reads back the same

#### Scenario: An answer written before addresses

- **WHEN** an installations answer whose installations carry no `address` is read
- **THEN** each installation reads as having no address, and writes back with no `address`

### Requirement: The keeper records each installation's address with its policy

The keeper SHALL record, with each installation of a policy it is given,
the installation's address, or none, and SHALL answer the policies it
holds with each installation's address as recorded
(`an-installations-address-is-declared-in-its-policy`, 65, 136). A
policy recorded with no address, as one recorded before addresses,
SHALL answer each of its installations with none.

#### Scenario: A policy with an address recorded and read back

- **WHEN** a policy of revision `4f2a9c1` on `main` declaring `staging` of `web`, following `beta` at `https://staging.acme.example`, and `prod` of `web` with no address, is recorded, and the policies are asked
- **THEN** the record answers held, and the keeper answers that policy as it was given, `staging` at `https://staging.acme.example` and `prod` with no address

### Requirement: A policy that moves an installation's address is another policy

The keeper SHALL count an installation's address in what a policy
declares, so a policy that differs from the repository's newest only in
an installation's address SHALL be written, and one whose addresses are
all the same as the newest's SHALL be answered held and written once
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: An address moved by a later landing

- **WHEN** a policy declaring `staging` at `https://staging.acme.example` is recorded for revision `4f2a9c1`, and the same policy with `staging` at `https://stage.acme.example` for revision `7b0e3d9`
- **THEN** both answer held, and the keeper answers two policies, the first naming `4f2a9c1` and `https://staging.acme.example`, the second `7b0e3d9` and `https://stage.acme.example`

#### Scenario: An address given where there was none

- **WHEN** a policy declaring `prod` with no address is recorded, and then the same policy with `prod` at `https://acme.example`
- **THEN** the keeper answers two policies, `prod` with no address and then `prod` at `https://acme.example`

#### Scenario: The same address declared by two landings

- **WHEN** a policy declaring `staging` at `https://staging.acme.example` is recorded for revision `4f2a9c1` and then for revision `7b0e3d9`
- **THEN** both answer held, and the keeper answers one policy, naming `4f2a9c1`
