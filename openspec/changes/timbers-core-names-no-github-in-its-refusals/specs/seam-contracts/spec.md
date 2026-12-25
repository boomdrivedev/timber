# Spec Delta

## ADDED Requirements

### Requirement: The binding gives the core the words about its CI service

The binding SHALL give the core a CI service's name and what a refusal says
of it: where a person runs the setup, that it keeps no address, and what two
installations of one joined name would share on it. The seams' code SHALL
hold no such words, and the GitHub profile SHALL hold GitHub's
(`the-core-names-no-outside-system@1db04bfcca10`,
`each-tool-takes-github-where-it-already-makes-a-choice@052924dfe31f`).

#### Scenario: Another service's words

- **WHEN** the core is given the words of the CI service `builds`, and refuses a key with no store and an address that is not kept, each of an installation that `builds` runs, and two installations of one joined name
- **THEN** each refusal says the words given, and none says `GitHub`

#### Scenario: A host's binding

- **WHEN** a host binds its seams for an apply or for `timber init`
- **THEN** the words bound are the GitHub profile's

### Requirement: A CI service's words are said of what it runs alone

Of the setup and the kept address, the core SHALL say the words given only
where the service they are for runs the installation. For any other CI
service it SHALL say what it says of a host, which names no service.

#### Scenario: A service with no words

- **WHEN** the core is given the words of the CI service `builds`, and refuses a key of an installation that the CI service `other` runs, with no store and then with no kept address
- **THEN** each refusal says the words of a host, and none names `builds`

### Requirement: The core's code names no GitHub

The core's code SHALL name no GitHub, in code or in a comment
(`the-core-names-no-outside-system@1db04bfcca10`). The name of a rule that a
comment cites is the rule's and not the core's, and SHALL not count.

#### Scenario: The files are searched

- **WHEN** the core's sources `place.rs`, `setup.rs`, `apply.rs`, `lib.rs` and `output_settings.rs` are searched for `github`, in any case, the whole names of the two rules they cite left out
- **THEN** it appears nowhere
