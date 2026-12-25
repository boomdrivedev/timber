# Spec Delta

## ADDED Requirements

### Requirement: The binding gives the core the words about its CI service

The binding SHALL give the core what a refusal says of the CI service: where
a person who sets up an installation that it runs runs the setup, that it
keeps no address, and what two installations of one joined name would share
on it. The core SHALL say them as given. The seams' code SHALL hold no such
words, and the GitHub profile SHALL hold GitHub's
(`the-core-names-no-outside-system@1db04bfcca10`,
`each-tool-takes-github-where-it-already-makes-a-choice@052924dfe31f`).

#### Scenario: Another service's words

- **WHEN** the core is given the words of a CI service `Builds`, and refuses a key with no store, an address that is not kept and two installations of one joined name
- **THEN** each refusal says the words of `Builds`, and none says `GitHub`

#### Scenario: A host's binding

- **WHEN** a host binds its seams for an apply or for `timber init`
- **THEN** the words bound are the GitHub profile's

### Requirement: The core's refusals name no GitHub in its code

The core's code that places an installation's keys, sets an installation up
and applies it SHALL name no GitHub, in code or in a comment
(`the-core-names-no-outside-system@1db04bfcca10`).

#### Scenario: The three files are searched

- **WHEN** the core's sources `place.rs`, `setup.rs` and `apply.rs` are searched for `github`, in any case
- **THEN** it appears nowhere
