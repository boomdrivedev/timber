## ADDED Requirements

### Requirement: The trust domain ledger's group

The trust domain ledger's group, `domain`, SHALL hold a ledger to its
contract: entries answered in order from the first, each with its
number and a leaf that two reads give alike; an append after its head
held at the next number; an append after another head refused naming
the head; an empty ledger answering an empty list; and a ledger that
the rig makes unreachable answering unreadable with its words
(`each-principals-key-events-form-their-own-chain`, 58, 59).

#### Scenario: The group over the fake ledger

- **WHEN** the group runs over a rig binding the fake ledger of a trust domain
- **THEN** every scenario runs on a ledger of its own, and each passes

#### Scenario: The group over the store ledger_local

- **WHEN** the group runs over a rig binding the profile of the store `ledger_local` in a state folder of the test's own
- **THEN** every scenario passes, the unreachable one by a store that another opening holds past the wait

#### Scenario: A stale head

- **WHEN** two entries are appended each after the same head
- **THEN** the first is held and the second refused naming the first, and entries answers the first alone after the head
