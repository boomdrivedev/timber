## MODIFIED Requirements

### Requirement: A move's signer is one the channel's policy names for its kind

Each check SHALL count a move only where its signer is on the list the
channel's policy names for its kind, else refuse it naming the signer
and the list (9, `a-channel-move-is-signed-by-whoever-makes-it`): for
`ci`, an auto channel's promoters, its cause a publish, or reports where
an `after` makes the channel; for `person`, the approvers, or each
member that may claim a promotion where none is named, never of a
channel an `after` makes. A move naming no asker's kind counts through
none.

#### Scenario: The policy's move by a signer that is no promoter

- **WHEN** the policy lets only `main` claim a promotion, and the head of `beta`'s chain is a move naming `ci` as its asker's kind and signed by `desk`
- **THEN** an apply of an installation on `beta` is refused naming `desk` and `main` as who may sign, and the target is asked to apply nothing

#### Scenario: A cause that does not fit how the channel moves

- **WHEN** `stable` is manual, and the head of its chain is a move naming `ci` with a publish as its cause, signed by one of `stable`'s promoters
- **THEN** an apply of an installation on `stable` is refused naming the cause and that `stable` is manual, and the target is asked to apply nothing

#### Scenario: The policy's move of an auto channel bound to another

- **WHEN** `stable` is auto and bound to `beta`, and the head of its chain is a move naming `ci` with a publish as its cause, signed by one of `stable`'s promoters
- **THEN** the check of the move's signer counts it, and the check goes on to where it moves from

#### Scenario: A person's move by an approver

- **WHEN** `[channels.stable]` names `approvers = ["chuck"]`, a member under `acme`, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `chuck` signed
- **THEN** `stable` moves, its claim the one `chuck` signed, naming `person` as its asker's kind

#### Scenario: A person's move by a promoter who is no approver

- **WHEN** `[channels.stable]` names `approvers = ["chuck"]`, and `timber promote --signed` is given a move of `stable` that `main`, one of `stable`'s promoters, signed
- **THEN** the promotion is refused naming `main` and `chuck`, and nothing is appended

#### Scenario: A person's move by a member who is no approver

- **WHEN** `[channels.stable]` names `approvers = ["chuck"]`, and `timber promote --signed` is given a move of `stable` that `dana`, another member under `acme`, signed
- **THEN** the promotion is refused naming `dana` and `chuck`, and nothing is appended

#### Scenario: A person's move where the channel names no approvers

- **WHEN** `stable` names no approvers, `[signers.chuck]` is a member that may claim a promotion, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `chuck` signed
- **THEN** `stable` moves, its claim the one `chuck` signed, naming `person` as its asker's kind

#### Scenario: A person's move at the head of a channel an after makes

- **WHEN** `second` is made by an installation's `after`, and the head of its chain is a move naming `person`
- **THEN** an apply of an installation on `second` is refused naming the move's signer and `second`, and the target is asked to apply nothing

#### Scenario: A host's move from before

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy still lets `gate` claim a promotion
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A host's move whose signer the policy no longer names

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy no longer lets `gate` claim a promotion
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A promoter's move that names no kind, of a channel that waits on a person

- **WHEN** `stable` names `desk` as its one approver and `main` as its promoter, and the head of its chain names no asker's kind and is signed by `main` in a run on the governed branch
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `main` and that it names no asker's kind, and the target is asked to apply nothing
