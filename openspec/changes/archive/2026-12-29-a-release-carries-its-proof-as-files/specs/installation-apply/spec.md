# Spec Delta

## ADDED Requirements

### Requirement: An apply hands over every move of the channel

The verified version that an apply hands its target SHALL carry, beside its
proof, every move of the installation's channel under the address that the last
one names, oldest first, up to and including the move that the apply judged,
whatever the installation runs. The proof's own moves SHALL stay as
`version-proof` gives them.

#### Scenario: Three moves, and the second runs

- **WHEN** a channel moved to `1.0.0`, `1.1.0` and `1.2.0`, and an installation that runs `1.1.0` applies `1.2.0`
- **THEN** the target is handed the three moves, and the proof holds the last two

### Requirement: A target that keeps the moves is handed the version that runs

Where the target's `current` answers the head and the target says that it keeps
the version's moves, the core SHALL gather the proof and hand the target the
version to bring them up to date, with no apply and no tool told. What stops the
target SHALL stand in its report's place in the answer, and no report SHALL be
signed.

#### Scenario: A way back that no apply followed

- **WHEN** a release's table names `proof = true`, its version runs, and the channel moved away and back since its last apply
- **THEN** the target is handed the version with every move, no apply is asked, and the answer says that the version runs already

#### Scenario: A target that cannot

- **WHEN** the target answers unreadable with words of its own
- **THEN** the apply's answer holds those words where the target's report stands, no report is signed, and no tool is told of a deploy

#### Scenario: Any other target

- **WHEN** the target keeps no moves, and its version runs already
- **THEN** the store is asked for no bytes of the index, and nothing is handed over

## MODIFIED Requirements

### Requirement: An apply hands over the version's proof

Once it knows what the installation runs and which move its deploy tool last took, and before it asks a person or tells
a tool that the deploy starts, an apply SHALL gather the version's proof
(`version-proof`) from the version's store and from the chain whose head it
judged. The verified version that it hands its target and each tool SHALL carry
that proof. An apply that hands nothing over SHALL gather none.

#### Scenario: The proof handed over

- **WHEN** `production` runs `1.1.0`, and an apply hands over `1.2.0`
- **THEN** the target and each tool are handed the version with its index, its claims, and the moves to `1.1.0` and `1.2.0`

#### Scenario: The version runs already

- **WHEN** the installation runs the head's index already, and its target keeps no moves
- **THEN** the store is asked for no bytes of the index, and nothing is handed over

#### Scenario: A move appended while a person decides

- **WHEN** the channel is moved again after the proof was gathered
- **THEN** no version is handed over with a proof that lacks its own move or holds a later one
