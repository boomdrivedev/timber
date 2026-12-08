## ADDED Requirements

### Requirement: A moved repository's chains are read across its roots

The keeper SHALL read a channel's chain across the roots the record of
claimed versions names, oldest first, each root's promotions in the
order they were appended, and SHALL append under the bound root alone.
A carry SHALL hand the keeper those roots, the bound one last, before
it reads any chain, and SHALL append nothing to the ledger (105, 120,
121).

#### Scenario: A move read across its roots

- **WHEN** a repository that moved `beta` to `v1.2.0` under `acme/app` publishes from a checkout whose remote now names `acme/site`, through a keeper the host's bindings bind for `acme/site` with no roots, and the gate then promotes `beta` again
- **THEN** the carry appends no promotion, and `beta`'s chain answers the promotion appended under `acme/app` and then the one under `acme/site`, which names it as its predecessor

### Requirement: A refused publish is recorded

A publish the core answers refused SHALL be recorded through the keeper
as a refusal of the act `publish`, naming the branch, the revision, the
component and version where the refusal names them, the refusing source
and its words verbatim, after the answer is made and before it is
returned. A keeper that cannot record it SHALL leave the publish's
answer as it is, with the keeper's words beside it.

#### Scenario: A revision the branch has not landed

- **WHEN** a revision the fake landing has not landed on the branch is published
- **THEN** the answer is refused naming the branch and the revision, the fake build, projections, signer and store record no call, and the fake keeper records one refusal of the act `publish` naming them

#### Scenario: A publish that offered nothing more

- **WHEN** a publish is refused because the store answers an artifact's put with another digest
- **THEN** the fake keeper records the refusal naming the store and its words, and no publish
