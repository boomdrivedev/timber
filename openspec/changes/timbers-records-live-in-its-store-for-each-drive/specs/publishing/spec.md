## ADDED Requirements

### Requirement: A carry appends the chains it carries

A carry SHALL, after the versions and before it makes each channel's
name at the bound root, append to each of the bound root's chains in
the drive's store each promotion of the root left's chain that it
lacks, in order, each claim as signed, each after its predecessor, so
the bound chain's head is the head left or a claim after it (105).

#### Scenario: A move carried into the drive's store

- **WHEN** a repository that moved `beta` to `v1.2.0` under `acme/app` publishes from a checkout whose remote now names `acme/site`
- **THEN** the drive's store holds `beta`'s chain of `acme/site` with the promotions of `acme/app`'s, byte for byte, before the new version is claimed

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
