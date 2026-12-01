## MODIFIED Requirements

### Requirement: The push writes the entries of a landing's passing builds

Given a revision its branch has landed, the push SHALL read the
landing's verdicts, ask the build what the checkout it runs in left
(139), and write the cache entry of each build identity that a passing
verdict names and that the checkout's run left with a pass, once, in
the order the verdicts name them (52, 78, C.3,
`a-host-pushes-only-the-cache-entries-of-its-own-tasks`). A build
identity named only by verdicts that did not pass SHALL NOT be written.

#### Scenario: A landing's archives pushed

- **WHEN** a revision is landed with verdicts that pass on two build identities and fail on a third, the checkout's run left all three, and the push is asked for it
- **THEN** the store's cache names of the two passing build identities name the bytes packed for them, and nothing is packed or written for the third

#### Scenario: One build identity named by two verdicts

- **WHEN** two passing verdicts name one build identity
- **THEN** its entry is written once and answered once

#### Scenario: A build the checkout's run did not leave

- **WHEN** a landing's verdicts pass on two build identities, the checkout's run left only the first, and the push is asked
- **THEN** the first is written, the second is answered absent naming the checkout, nothing is packed for the second, and the push is no refusal

#### Scenario: A checkout that ran nothing

- **WHEN** a landing's verdicts pass on two build identities, the build answers that the checkout left nothing, and the push is asked
- **THEN** both are answered absent naming the checkout, the store is asked to put nothing, and the push is no refusal

### Requirement: Each build identity is answered on its own

The push SHALL answer each build identity it is asked on its own:
written with the entry's digest, held already naming the digest the
store's name is at, absent where the checkout's run did not leave it or
this host holds no archive for it, or the refusal or unreadable answer
its write gave; one build identity's answer SHALL NOT stop the next. An
absent build identity SHALL refuse nothing (54).

#### Scenario: An archive not on this host

- **WHEN** one of a landing's passing build identities, which the checkout's run left, has no archive on the host and the push is asked
- **THEN** that build identity is answered absent naming where it looked, every other is written, and the push is no refusal

#### Scenario: A write that is refused

- **WHEN** the write of one build identity's entry is refused
- **THEN** that build identity's answer is the refusal with the source's words, and the next build identity is still written

### Requirement: A landing on one host replays on another

A landing whose checks moon ran on one host, pushed there from the
checkout that ran them, SHALL replay on a second host that shares the
store and syncs the landed revision: moon on the second host SHALL
answer every task the landing ran from the cache (52, C.3). On a sluice
host that checkout is the candidate's place, and the push runs there
from sluice's release command once the landing is made
(`a-host-pushes-only-the-cache-entries-of-its-own-tasks`).

#### Scenario: Every task the landing ran replays

- **WHEN** sluice lands a revision on one host whose checks run moon tasks with and without declared outputs, the push runs there, and a clone on a second host sharing the store runs `timber sync` for that revision and then moon over the same tasks
- **THEN** moon's run report on the second host names every task the landing ran as cached, and each declared output holds the bytes the first host's build wrote
