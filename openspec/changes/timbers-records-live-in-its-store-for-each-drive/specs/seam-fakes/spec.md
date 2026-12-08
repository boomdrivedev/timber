## ADDED Requirements

### Requirement: The fake keeper keeps publishes, reports and refusals

The fake keeper SHALL keep in memory each publish, report and refusal
it is given, answer them back as the keeper's contract says, record
each call, and answer the sync a test sets, no backend where it sets
none. It SHALL answer its read from the source until a test makes it
unreachable, then as last read at the latest moment it answered from
the source, unreadable where it answered none. A test SHALL be able to
script any of these acts refused or unreadable.

#### Scenario: A refusal kept

- **WHEN** the core records a refused promotion through the fake keeper
- **THEN** the fake keeper's calls name the refusal with its act, its source and its words

#### Scenario: A record scripted unreadable

- **WHEN** a test scripts the fake keeper's record of a publish unreadable with the words `disk full`
- **THEN** recording a publish answers unreadable with `disk full`, the fake keeper holds no publish, and a refusal recorded meanwhile is held
