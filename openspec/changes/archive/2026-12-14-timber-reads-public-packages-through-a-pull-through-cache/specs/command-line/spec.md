## ADDED Requirements

### Requirement: Sync names where each public package came from

Sync's answer SHALL name each public package held as fetched from its
upstream on this sync, naming the upstream, or read from the
pull-through cache, beside every other pin's answer, in its text and
its JSON alike (57, 99).

#### Scenario: A public package fetched, then read from the pull-through cache

- **WHEN** `timber sync --json` runs twice over the fakes in a checkout whose lockfile pins one public package, on a host that binds an upstream for its ecosystem
- **THEN** the first answer names the package held and fetched from that upstream, the second names it held and read from the pull-through cache, and both exit 0
