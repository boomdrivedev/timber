# Spec Delta

## ADDED Requirements

### Requirement: A layout holds a version's claims to its own repository

A layout SHALL count a version's claim only where the address that it names
ends in the owner and name of the repository that the version's index names,
without case, and is the one address that every counted claim of the version
names. The consumer's own repository SHALL not be asked for.

#### Scenario: A package of another repository

- **WHEN** a checkout of `acme/shop` pins a package whose index names `acme/ui`, and its build record and its move name `https://github.com/acme/ui`
- **THEN** the layout holds it

#### Scenario: A move made for another project

- **WHEN** that version's only move names `https://github.com/acme/site`
- **THEN** the version is refused, naming `acme/ui` and that address

### Requirement: A layout holds a version's claims to one component

A layout SHALL count a version's move, build record, link and layout policy
only where they name one component.

#### Scenario: A move of another component

- **WHEN** a version's build record names `lib` and its only move names `web`
- **THEN** the version is refused, naming both components

### Requirement: A layout counts old claims by the drive's own records

A layout SHALL count a version's claim that names no repository only where
the consumer's drive holds records of the repository that the version's index
names, and took the version's publish, or a move to it, before the first that
has the names. A drive that holds none SHALL refuse the version, saying that
its publisher is to publish it again.

#### Scenario: A publisher of the same drive

- **WHEN** the drive took the publish of `acme/ui`'s `1.0.0` before any that names a repository, and a checkout of `acme/shop` pins it
- **THEN** the layout holds it

#### Scenario: A publisher of another drive

- **WHEN** the consumer's drive holds no record of the publisher's repository, and the version's claims name none
- **THEN** the version is refused, saying that its claims name no repository
