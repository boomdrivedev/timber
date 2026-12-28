# Spec Delta

## ADDED Requirements

### Requirement: timber's store refuses a policy that requires a check

timber's store for a drive SHALL refuse the record of a policy a channel
of which requires a check, naming the channel, its component and the
check. Its words SHALL say that timber's store cannot keep a required
check yet, and to take the entry out until a timber that can, and SHALL
name no unit or plan of timber's. It SHALL write no event, and the policy
it held before SHALL stay its newest.

#### Scenario: A policy requiring a check

- **WHEN** the store holds a policy of `acme/app`, and a policy whose `stable` requires `cli:test-tools` from `forge` is recorded
- **THEN** the record is refused naming `stable`, its component and `cli:test-tools`, and saying to take the entry out, no `Declared` event is appended, and the store answers the policy it held before

#### Scenario: A policy requiring none

- **WHEN** a policy that requires no check is recorded after that refusal
- **THEN** it is held as any policy is
