# Spec Delta

## ADDED Requirements

### Requirement: A result names its repository in its executor

The landing SHALL read the address that a run's executor gives as `repository`
among its annotations, and answer it with the result, none where it gives none.
A `repository` that is no address in timber's form SHALL make the record
unreadable, naming it.

#### Scenario: A pool that serves many repositories

- **WHEN** a run's executor holds `repository` `https://github.com/acme/shop`
- **THEN** the result carries that address

#### Scenario: A host's run

- **WHEN** a run's executor holds no `repository`
- **THEN** the result carries none, and its verdicts read as they did

### Requirement: A result for another repository counts for nothing

A verdict, a check's result and a file SHALL count only from a signed result that
names this repository's address, compared without case, or that names none. One
that names another address SHALL be passed over as any that no listed signer
made, and where a landing names it, the refusal SHALL name both addresses: one
key of a pool signs for many repositories.

#### Scenario: One commit in two repositories

- **WHEN** the pool's key signed a pass at commit `c1` for `https://github.com/acme/site`, and `c1` is published in `https://github.com/acme/shop`
- **THEN** the publish is refused naming both addresses, and no version is offered

#### Scenario: An address in other letters

- **WHEN** the result names `https://github.com/Acme/Shop`, and the repository is `https://github.com/acme/shop`
- **THEN** the result counts
