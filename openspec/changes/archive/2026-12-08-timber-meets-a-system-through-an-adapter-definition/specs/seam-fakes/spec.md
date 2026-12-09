## ADDED Requirements

### Requirement: The fake maker makes the target a test sets

The fake binding's maker of targets from definitions SHALL answer each
adapter's name with the fake target a test sets for it, or unreadable
with words a test gives, and SHALL record each name and definition it
is handed, in order. A name no test sets SHALL answer unreadable naming
it.

#### Scenario: A definition handed to the fake maker

- **WHEN** a test sets a fake target for `fly`, and the core hands the maker `fly` and a definition
- **THEN** the maker answers that fake target, and records `fly` and the definition as handed

#### Scenario: A definition the fake maker refuses

- **WHEN** a test sets the maker to answer `fly` unreadable with words of its own
- **THEN** the maker answers unreadable with those words, and records the call
