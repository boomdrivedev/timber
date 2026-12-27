## MODIFIED Requirements

### Requirement: A landing on one host replays on another

A landing whose checks moon ran on one host, and whose cache entries were
pushed there, SHALL replay on a second host that shares the store and syncs
the landed revision: moon on the second host SHALL answer every task the
landing ran from the cache (52, C.3). On a sluice host the push is the
command that `.config/sluice.toml` names in `[cache]`, which ends the run
(`a-run-ends-with-the-push-of-its-cache-entries`).

#### Scenario: Every task the landing ran replays

- **WHEN** sluice lands a revision on one host whose checks run moon tasks with and without declared outputs, the push runs there, and a clone on a second host sharing the store runs `timber sync` for that revision and then moon over the same tasks
- **THEN** moon's run report on the second host names every task the landing ran as cached, and each declared output holds the bytes the first host's build wrote
