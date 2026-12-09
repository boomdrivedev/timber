## MODIFIED Requirements

### Requirement: A move's signer is one the channel's policy names for its kind

Each check SHALL count a move only where its signer is on the list the
channel's policy names for the move's kind, and otherwise SHALL refuse
it naming the signer and that list (9,
`a-channel-move-is-signed-by-whoever-makes-it`): for `ci`, the
promoters, with a cause that fits how the channel moves; for `person`,
the approvers, or each signer `[signers]` lets claim a promotion where
it names none, never of a channel an `after` makes. A move that names
no asker's kind SHALL count through no list.

#### Scenario: The policy's move by a signer that is no promoter

- **WHEN** the policy lets only `main` claim a promotion, and the head of `beta`'s chain is a move naming `ci` as its asker's kind and signed by `desk`
- **THEN** an apply of an environment on `beta` is refused naming `desk` and `main` as who may sign, and the target is asked to apply nothing

#### Scenario: A cause that does not fit how the channel moves

- **WHEN** `stable` moves by a promotion alone, and the head of its chain is a move naming `ci` with a publish as its cause, signed by one of `stable`'s promoters
- **THEN** an apply of an environment on `stable` is refused naming the cause and that `stable` follows no publish, and the target is asked to apply nothing

#### Scenario: A person's move by an approver

- **WHEN** `[channels.stable]` names `approvers = ["desk"]`, and the host signing as `desk` runs `timber promote 0.2.0 --to stable` for a version `beta` has held
- **THEN** `stable` moves, its claim made by `desk` and naming `person` as its asker's kind

#### Scenario: A person's move by a promoter who is no approver

- **WHEN** `[channels.stable]` names `approvers = ["desk"]`, and the host signing as `main`, one of `stable`'s promoters, runs `timber promote 0.2.0 --to stable`
- **THEN** the promotion is refused naming `main` and `desk`, and nothing is signed or appended

#### Scenario: A person's move where the channel names no approvers

- **WHEN** `stable` names no approvers, `[signers.desk]` may claim a promotion, and the host signing as `desk` promotes to `stable` a version `beta` has held
- **THEN** `stable` moves, its claim made by `desk` and naming `person` as its asker's kind

#### Scenario: A person's move at the head of a channel an after makes

- **WHEN** `second` is made by an environment's `after`, and the head of its chain is a move naming `person`
- **THEN** an apply of an environment on `second` is refused naming the move's signer and `second`, and the target is asked to apply nothing

#### Scenario: A host's move from before

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy still lets `gate` claim a promotion
- **THEN** an apply of an environment on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A host's move whose signer the policy no longer names

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy no longer lets `gate` claim a promotion
- **THEN** an apply of an environment on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A promoter's move that names no kind, of a channel that waits on a person

- **WHEN** `stable` names `desk` as its one approver and `main` as its promoter, and the head of its chain names no asker's kind and is signed by `main` in a run on the governed branch
- **THEN** an apply of an environment on `stable` is refused naming the head's claim, `main` and that it names no asker's kind, and the target is asked to apply nothing

### Requirement: A move's claim names its asker's kind

Each move SHALL sign a promotion claim naming its asker's kind: `ci`
for the policy's move, with its cause, the publish by the version's
revision and the index its name resolved to, or the reports by their
digests; `person` for a person's move, with no cause
(`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`).
The kind SHALL be the act's, never an asker's word. A claim naming no
asker's kind SHALL still be read, and SHALL count for no move.

#### Scenario: The policy's move on a publish

- **WHEN** `timber follow 0.2.0` moves `beta`
- **THEN** `beta`'s promotion names `ci` as its asker's kind and, as its cause, the publish, naming `0.2.0`'s revision and its index

#### Scenario: The policy's move on reports

- **WHEN** `timber follow` moves `second` on `first`'s report
- **THEN** `second`'s promotion names `ci` as its asker's kind and, as its cause, the reports, naming the digest of `first`'s report

#### Scenario: A person's move

- **WHEN** `timber promote 0.2.0 --to stable` moves `stable`
- **THEN** `stable`'s promotion names `person` as its asker's kind and no cause

#### Scenario: A claim from before

- **WHEN** `stable`'s chain holds a promotion the gate's signer made, which names no asker's kind
- **THEN** the channel is read at the version that promotion moved it to and is not unreadable, and a check of that move refuses it

## ADDED Requirements

### Requirement: Every check refuses a move that names no asker's kind

Each check of a move SHALL refuse a promotion whose body names no
asker's kind, naming the claim, the signer its envelope names and that
it names no kind, before it tells the signature: an apply of a
channel's head, the walk of a chain the keeper lacks by `timber follow`
or `timber promote`, and a layout's admission of a version by a
promotion (`offering-is-never-trusting`,
`a-channel-move-is-signed-by-whoever-makes-it`). No check SHALL read it
as a host's move.

#### Scenario: One refusal for every check

- **WHEN** a promotion of `stable` names no asker's kind, signed by `gate`, which the policy lets claim a promotion, and it is met in turn as the head of the keeper's chain of `stable` that an apply checks, as the claim attached in the store that `timber promote` walks where the keeper holds none of `stable`, and as the one promotion on the index by which a layout admits its version
- **THEN** the apply and the move are each refused naming that claim, `gate` and that it names no asker's kind, the layout refuses the version naming the promotion as the claim found wanting with words naming that claim, and nothing is signed, appended, applied or held

#### Scenario: A kindless move refused before its signature is told

- **WHEN** the head of `stable`'s chain names no asker's kind
- **THEN** an apply of an environment on `stable` is refused naming that it names no asker's kind, and the signer seam was asked to verify nothing of it
