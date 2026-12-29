# installation-apply Delta

## ADDED Requirements

### Requirement: An apply hands over the version's proof

Once it knows what the installation runs, and before it asks a person or tells
a tool that the deploy starts, an apply SHALL gather the version's proof
(`version-proof`) from the version's store and from the chain whose head it
judged. The verified version that it hands its target and each tool SHALL carry
that proof. An apply that applies nothing SHALL gather none.

#### Scenario: The proof handed over

- **WHEN** `production` runs `1.1.0`, and an apply hands over `1.2.0`
- **THEN** the target and each tool are handed the version with its index, its claims, and the moves to `1.1.0` and `1.2.0`

#### Scenario: The version runs already

- **WHEN** the installation runs the head's index already
- **THEN** the store is asked for no bytes of the index, and nothing is handed over

#### Scenario: A move appended while a person decides

- **WHEN** the channel is moved again after the proof was gathered
- **THEN** no version is handed over with a proof that lacks its own move or holds a later one

### Requirement: A proof that cannot be read stops no apply by itself

Where a part of the proof cannot be read, the verified version SHALL carry that
answer in the proof's place, whole, and never a proof that lacks the part. The
answer SHALL stop no apply by itself: each target and each tool that needs the
proof judges it (`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A target that needs no proof

- **WHEN** the index's bytes cannot be read a second time, and the installation's target is timber's own for Dash0
- **THEN** the target is handed the version with that unread answer, and is asked to apply it
