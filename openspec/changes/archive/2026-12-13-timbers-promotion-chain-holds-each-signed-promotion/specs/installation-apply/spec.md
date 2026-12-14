# Spec Delta

## MODIFIED Requirements

### Requirement: Apply reads what the installation should run from its channel's chain

The core SHALL hand the target, as the head `desired` is given, the
digest of the index the head promotion of the installation's channel
moved to, read from its promotion chain, never from resolving the
channel's store name (88, rules core.4, core.50). An empty chain SHALL
answer absent naming the channel, and no target SHALL be asked to apply
(31).

#### Scenario: An empty channel

- **WHEN** the installation follows `beta` of `web`, and the chain of `beta` of `web` holds no promotion
- **THEN** the answer is absent naming `beta` of `web`, and the target is asked to apply nothing
