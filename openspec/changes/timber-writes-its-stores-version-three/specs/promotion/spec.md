## RENAMED Requirements

- FROM: `### Requirement: Only an approver asks for a channel that names approvers`
- TO: `### Requirement: A person's move of a channel that names teams is refused`

## MODIFIED Requirements

### Requirement: A person's move of a channel that names teams is refused

Where the channel's policy names teams as its approvers, timber reads no
team's members, so a person's move of it SHALL be refused, asked or
recorded, naming the channel and the teams, before anything is appended
(`a-gate-counts-an-approval-only-from-its-teams`, C.10). Where it names
none, a member that may claim a promotion SHALL sign
(`the-asker-of-a-promotion-is-a-signer-the-gate-verified`), and any
other signer SHALL be refused naming who may sign.

#### Scenario: A channel that names a team

- **WHEN** the policy for `stable` names the team `@release` as its approvers, and `timber promote --signed` is given a move of `stable` that `chuck`, a member that may claim a promotion, signed
- **THEN** the record is refused naming `stable` and `@release`, and nothing is appended

#### Scenario: An asker the policy does not name

- **WHEN** the policy for `stable` names no approvers and lets `chuck` alone among members sign a person's move of it, and `timber promote --signed` is given a move of `stable` that `dana` signed
- **THEN** the record is refused naming `dana` and `chuck`, and nothing is appended

#### Scenario: A channel that names no approvers

- **WHEN** the policy for `stable` names no approvers, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `dana`, a member that may claim a promotion, signed
- **THEN** `stable` moves, its head the move `dana` signed

### Requirement: A move brings a chain the store lacks before its first append

Before its first append to a channel whose chain the drive store lacks
while the channel's name in the store names an index, a move, the
policy's (`timber follow`) or a person's (`timber promote`), SHALL
append the chain walked back from that name through the promotion
claims attached to each index, each counted through the signers its
kind of move names (`move-checks`), as signed, in order, each after its
predecessor. A claim that does not count, or a fork, SHALL refuse the
move naming it.

#### Scenario: A chain from before the drive's store

- **WHEN** `stable` names no approvers, its name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` signed by `desk`, each naming `person` as its asker's kind, which `[signers]` lets claim a promotion, the drive store holds none of `stable`, and a person promotes `stable` to `0.3.0`
- **THEN** `stable`'s chain holds the two claims as attached and then the new one, which names the claim to `0.2.0` as its predecessor

#### Scenario: A following channel's chain from before the drive's store

- **WHEN** `beta` follows each publish, its name in the store names `0.1.0`'s index, whose attached claim promotes `beta` to it signed by one of `beta`'s promoters, the drive store holds none of `beta`, and `timber follow 0.2.0` moves `beta`
- **THEN** `beta`'s chain holds the attached claim and then the policy's move to `0.2.0`, which names it as its predecessor

#### Scenario: An attached claim no signer of its kind made

- **WHEN** the walk meets a promotion claim attached to an index whose signer the channel's policy does not name for the claim's kind of move
- **THEN** the move is refused naming that claim and its signer, and the drive store appends nothing

#### Scenario: An attached person's move by a promoter who is no approver

- **WHEN** `stable` names no approvers and lets `ops` alone among members sign a person's move of it, and the walk meets an attached person's move of `stable` signed by `ci`, one of its promoters
- **THEN** the move is refused naming that claim and `ci`, and the drive store appends nothing

#### Scenario: An attached claim that names no asker's kind

- **WHEN** `stable`'s name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` signed by `gate`, which name no asker's kind and which `[signers]` still lets claim a promotion, the drive store holds none of `stable`, and a person promotes `stable` to `0.3.0`
- **THEN** the move is refused naming the claim to `0.1.0`, the chain's first, `gate` and that it names no asker's kind, and the drive store appends nothing
