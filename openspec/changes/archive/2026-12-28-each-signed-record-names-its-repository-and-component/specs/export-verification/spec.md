# Spec Delta

## ADDED Requirements

### Requirement: A step's claim names the repository of its event

A step of timber's store whose claim names a repository SHALL hold only where
that address ends in the owner and name that its event gives, without case. A
step whose claim says that its repository has no address SHALL fail. The
failure SHALL name both.

#### Scenario: A move under another repository's event

- **WHEN** a promotion event of `acme/site` carries a move that names `https://github.com/acme/shop`
- **THEN** the step fails, naming `acme/site` and that address

#### Scenario: A repository that moved

- **WHEN** an export holds moves under `acme/shop` that name its address, and later ones under `acme/store` that name that one's
- **THEN** each step holds

### Requirement: A step without a repository comes before one that names it

A step whose claim names no repository SHALL fail where an earlier step of
the export, of the same kind and the same repository, names one.

#### Scenario: An old move after a new one

- **WHEN** a promotion of `acme/shop` that names no repository comes after one that names it
- **THEN** its step fails, saying that it names no repository
