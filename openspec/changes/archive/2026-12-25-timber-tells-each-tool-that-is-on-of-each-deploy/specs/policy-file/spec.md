# Spec Delta

## MODIFIED Requirements

### Requirement: A setting that timber does not read yet says so

`approvals` in a channel's, an installation's, a release's or an `agents`
table SHALL be refused as an unknown key, in words that say that this timber
does not know the setting yet, and to remove it until the timber that runs
reads it. No closest key SHALL be named for it.

#### Scenario: Integrations

- **WHEN** `[integrations.github.releases.cli]` names `approvals = 2`
- **THEN** the answer names `[integrations.github.releases.cli]` and `approvals`, and says that this timber does not know it yet

#### Scenario: A number of approvals

- **WHEN** `[channels.stable]` names `approvals = 2`
- **THEN** the answer names `[channels.stable]` and `approvals`, says that this timber does not know it yet, and does not name `approvers`
