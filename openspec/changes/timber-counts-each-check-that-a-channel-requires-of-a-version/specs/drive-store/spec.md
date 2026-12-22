# Spec Delta

## ADDED Requirements

### Requirement: timber's store refuses a policy that requires a check

timber's store for a drive SHALL refuse the record of a policy a channel
of which requires a check, naming the channel, its component and the
check, and saying that the store takes one with the unit
`timber-keeps-in-its-store-each-signed-run-that-it-counts`. It SHALL
write no event, and the policy it held before SHALL stay its newest.

#### Scenario: A policy requiring a check

- **WHEN** the store holds a policy of `acme/app`, and a policy whose `stable` requires `#check-tools` from `forge` is recorded
- **THEN** the record is refused naming `stable`, `#check-tools` and that unit, no `Declared` event is appended, and the store answers the policy it held before

#### Scenario: A policy requiring none

- **WHEN** a policy that requires no check is recorded after that refusal
- **THEN** it is held as any policy is
