## ADDED Requirements

### Requirement: A person's move is asked and recorded through the counted approvers

The ask of a person's move SHALL refuse it where the counted policy lets no
member sign it, and the ask's answer SHALL name a change that waits. The
record of a signed person's move SHALL count it through the counted
approvers, and its answer SHALL name a change that waits
(`a-persons-move-is-asked-then-recorded-as-its-member-signed-it`,
`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

#### Scenario: Asked while a change waits

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and `timber promote 0.2.0 --to stable` runs
- **THEN** the answer is the move for a member to sign and names the change that waits, with `chuck` as who may sign it

#### Scenario: Recorded by an approver of the head alone

- **WHEN** the same change waits, and `timber promote --signed` is given a move of `stable` that `alice` signed
- **THEN** the record is refused naming `alice`, `chuck` and the head's revision as the change that waits, and nothing is appended

#### Scenario: Recorded once the change is signed

- **WHEN** the keeper then holds `chuck`'s signed policy over the head, and the move `alice` signed is recorded
- **THEN** `stable` moves, its head the move `alice` signed, and the answer names no change that waits

### Requirement: A walked chain counts a person's move through the counted approvers

The walk of a channel's attached chain SHALL count each attached person's
move through the channel's counted approvers, as each check does. A walked
person's move that a signer who is no counted approver signed SHALL count
for nothing, and nothing SHALL be appended
(`a-move-brings-a-channels-attached-chain-before-its-first-append`).

#### Scenario: An attached move by an approver of the head alone

- **WHEN** the keeper lacks `stable`'s chain, the claim attached to the index `stable`'s name names is a person's move `alice` signed, and `alice` is an approver at the head alone, whose change waits
- **THEN** the walk counts that claim for nothing, naming `alice` and the change that waits, and nothing is appended
