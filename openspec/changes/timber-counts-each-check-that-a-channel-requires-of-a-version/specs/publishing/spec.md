# Spec Delta

## ADDED Requirements

### Requirement: A policy that names a check is refused and stops no component

Where the drive store refuses the landed policy because a channel of it
requires a check, the publish's policy SHALL be that refusal with its
reason, every component SHALL be published as it would be otherwise, and
no refusal of an act SHALL be recorded for it. `timber publish` SHALL
exit 1 where every component was published.

#### Scenario: stable requiring a check

- **WHEN** the drive store refuses a policy whose `stable` requires `#check-tools`, and a revision is published as `0.2.0` of `lib`
- **THEN** `0.2.0` is published and recorded, the publish's policy answers refused naming `stable`, `#check-tools` and the reason, no refusal is recorded, and the command exits 1
