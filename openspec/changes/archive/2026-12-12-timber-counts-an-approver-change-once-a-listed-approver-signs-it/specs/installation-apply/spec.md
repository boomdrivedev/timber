## ADDED Requirements

### Requirement: Apply counts a person's head through the counted approvers

Apply SHALL count the person's move at its channel's head through the
counted approvers, read from the policy seam and the keeper with no
service. Its answer SHALL name a change that waits, in its text beneath
its first line and in its JSON
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`,
`a-reconciler-verifies-before-every-apply`).

#### Scenario: A counted approver's head applied while a change waits

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and the head of `stable`'s chain is a move `chuck` signed
- **THEN** the apply hands the target the head's version, and its answer names the head's revision, `alice` added and `chuck` as who may sign the change that waits

#### Scenario: A head an approver of the head alone signed

- **WHEN** the same change waits, and the head of `stable`'s chain is a move `alice` signed
- **THEN** the apply is refused naming `alice`, `chuck` and the change that waits, and the target is asked nothing
