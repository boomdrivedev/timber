## ADDED Requirements

### Requirement: A person's move counts through the counted approvers

Each check SHALL take the approvers of a person's move from the channel's
counted policy. It SHALL take every other list and claim, the promoters
among them, from the policy at the landed head. So a change of the
approvers that waits for a signature widens no list
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`,
`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: A person's move by an approver of the head alone

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and the head of `stable`'s chain is a move `alice` signed
- **THEN** an apply of an installation on `stable` is refused, naming `alice`, `chuck` as who may sign and the head's revision as the change that waits, and the target is asked nothing

#### Scenario: A person's move by a counted approver while a change waits

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and the head of `stable`'s chain is a move `chuck` signed that every other check counts
- **THEN** an apply of an installation on `stable` hands the target the head's version, and its answer names the change that waits

#### Scenario: The policy's move while a change waits

- **WHEN** `stable`'s change of approvers waits, and `beta`'s head is the policy's move `main` signed, one of the promoters at the landed head
- **THEN** `beta`'s move is counted through the promoters at the landed head, and no change that waits is named for it
