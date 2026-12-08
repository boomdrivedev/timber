## MODIFIED Requirements

### Requirement: The promotion claim records the move

The promotion claim SHALL be about the index of the version moved to,
name the revision that version's tag names and no build identity, and
record the channel, the component, the version and index moved to, the
version and index moved from or that the channel was empty, the digest
of the promotion it follows or that it is the channel's first, who
asked and its kind, the revision the policy was read at and the digests
of the claims that satisfied it, and when (33, 39, 105, core.9).

#### Scenario: The claim read back

- **WHEN** a promotion of `stable` from 0.1.0 to 0.2.0 has been made
- **THEN** the chain's head is a promotion claim about 0.2.0's index naming `stable`, 0.1.0 and its index, the digest of the claim before it, the asker and its kind, `person`, the policy's revision, the counted claims and the time

#### Scenario: A claim that names no asker's kind

- **WHEN** the chain's head is a promotion claim made before the asker's kind, whose body names none
- **THEN** it is read naming no asker's kind, the channel is read at the version it moved to, and it counts for no move (`move-checks`)

### Requirement: A move brings a chain the store lacks before its first append

Before its first append to a channel whose chain the keeper holds none
of while the channel's name in the store names an index, a move, the
policy's (`timber follow`) or a person's (`timber promote`), SHALL
append the chain walked back from that name through the promotion
claims attached to each index, each counted through the signers its
kind of move names (`move-checks`), as signed, in order, each after its
predecessor. A claim that does not count, or a fork, SHALL refuse the
move naming it.

#### Scenario: A chain from before the drive's store

- **WHEN** `stable` names no approvers, its name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` signed by `desk`, each naming `person` as its asker's kind, which `[signers]` lets claim a promotion, the keeper holds none of `stable`, and a person promotes `stable` to `0.3.0`
- **THEN** `stable`'s chain holds the two claims as attached and then the new one, which names the claim to `0.2.0` as its predecessor

#### Scenario: A following channel's chain from before the drive's store

- **WHEN** `beta` follows each publish, its name in the store names `0.1.0`'s index, whose attached claim promotes `beta` to it signed by one of `beta`'s promoters, the keeper holds none of `beta`, and `timber follow 0.2.0` moves `beta`
- **THEN** `beta`'s chain holds the attached claim and then the policy's move to `0.2.0`, which names it as its predecessor

#### Scenario: An attached claim no signer of its kind made

- **WHEN** the walk meets a promotion claim attached to an index whose signer the channel's policy does not name for the claim's kind of move
- **THEN** the move is refused naming that claim and its signer, and the keeper appends nothing

#### Scenario: An attached person's move by a promoter who is no approver

- **WHEN** `stable` names `ops` as its one approver, and the walk meets an attached person's move of `stable` signed by `ci`, one of its promoters
- **THEN** the move is refused naming that claim and `ci`, and the keeper appends nothing

#### Scenario: An attached claim that names no asker's kind

- **WHEN** `stable`'s name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` signed by `gate`, which name no asker's kind and which `[signers]` still lets claim a promotion, the keeper holds none of `stable`, and a person promotes `stable` to `0.3.0`
- **THEN** the move is refused naming the claim to `0.1.0`, the chain's first, `gate` and that it names no asker's kind, and the keeper appends nothing
