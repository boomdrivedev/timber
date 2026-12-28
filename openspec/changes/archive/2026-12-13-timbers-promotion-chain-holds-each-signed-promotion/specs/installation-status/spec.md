# Spec Delta

## MODIFIED Requirements

### Requirement: What an installation should run is its channel's head as status shows it

What an installation should run SHALL be the head of the chain of the
channel it follows, as the channels part of the same status answers
it: a version and its index, empty, or that chain's own answer, read
once for both parts (40, 88, rule core.50).

#### Scenario: The head the channels part shows

- **WHEN** `stable` is at 0.4.0 and `srv` follows it
- **THEN** `srv` should run 0.4.0 at the index the channels part names for `stable`'s head

#### Scenario: A chain that cannot be read

- **WHEN** the keeper answers the chain of the channel `srv` follows unreadable with its words
- **THEN** what `srv` should run carries that answer verbatim, and its state is unread naming it
