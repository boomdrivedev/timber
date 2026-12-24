# Spec Delta

## ADDED Requirements

### Requirement: A copied index keeps what it says of a break

Copying a version SHALL put its index into the target saying what the
source's says of a breaking change, yes, no or nothing, under the
source's digest.

#### Scenario: A version that breaks something, copied

- **WHEN** a version whose index says yes is copied into an empty store
- **THEN** the target holds the index under the source's digest, and its read says yes
