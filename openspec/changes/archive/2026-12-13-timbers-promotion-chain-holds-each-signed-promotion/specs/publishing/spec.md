# Spec Delta

## MODIFIED Requirements

### Requirement: Each carried chain goes on from its head

A carry SHALL read each channel's chain from the root left as the
source holds it, a chain answered as last read being unreadable. Where
the channel's name at the bound root is elsewhere than the head left,
the bound chain SHALL hold that head, or the carry SHALL be refused as
a fork naming both heads (105). After the carry, each bound chain's head
SHALL be the head left or a claim after it.

#### Scenario: A chain as last read

- **WHEN** the root left's keeper answers `beta`'s chain as last read
- **THEN** the carry is unreadable with its words, and the record still names the root left

#### Scenario: A channel moved on after an earlier carry

- **WHEN** a carry runs again after `beta` was promoted at the bound root past the head left
- **THEN** `beta`'s name is left where it is, and the carry goes on

#### Scenario: Two heads

- **WHEN** `beta`'s name at the bound root is at an index whose chain does not hold the head left
- **THEN** the carry is refused as a fork naming both heads, and the record still names the root left

### Requirement: A moved repository's chains are read across its roots

The keeper SHALL read a channel's chain across the roots the record of
claimed versions names, oldest first, each root's promotions in the
order they were appended, and SHALL append under the bound root alone.
A carry SHALL hand the keeper those roots, the bound one last, before
it reads any chain, and SHALL append nothing to the promotion chain (105, 120,
121).

#### Scenario: A move read across its roots

- **WHEN** a repository that moved `beta` to `v1.2.0` under `acme/app` publishes from a checkout whose remote now names `acme/site`, through a keeper the host's bindings bind for `acme/site` with no roots, and the policy's move then moves `beta` again
- **THEN** the carry appends no promotion, and `beta`'s chain answers the promotion appended under `acme/app` and then the one under `acme/site`, which names it as its predecessor
