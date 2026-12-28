# Spec Delta

## ADDED Requirements

### Requirement: Qualify binds as status does, with a landing that can ask

The binding for `timber qualify` SHALL hold what status' holds: the landing,
the policy and the drive store, a store never made, and each signer to
verify alone, reaching none. In a CI job, whatever drive it names, its
landing SHALL answer each read as bound and refuse each ask for checks,
saying that timber runs in a CI job.

#### Scenario: A host

- **WHEN** a host whose repository sluice gates is bound for `timber qualify`
- **THEN** no layout is made, no signer is reached, and an ask for a check runs `sluice`

#### Scenario: A CI job

- **WHEN** `GITHUB_ACTIONS` is `true`, the binding is made for `timber qualify`, and a check is asked for
- **THEN** the ask is refused saying that timber runs in a CI job, no `sluice` is run, and landed answers as on a host
