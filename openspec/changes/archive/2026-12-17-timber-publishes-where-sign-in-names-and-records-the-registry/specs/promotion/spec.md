# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A promotion finds its channel and resolves its version first`
- TO: `### Requirement: A promotion finds its channel and its version's record first`

## MODIFIED Requirements

### Requirement: A promotion finds its channel and its version's record first

A promotion SHALL find the channel among the channels the policy lists
at the branch's landed head for its component, absent naming the
channel and the component where none is listed (125, 131). Asked, it
SHALL take the version's index and store from its record
(`version-stores`) before anything else is read of it; recorded, it SHALL
judge the index the signed move names. Each SHALL read the channel's
policy at the branch's landed head (3, 65, core.4, core.22).

#### Scenario: The version resolved before it is read

- **WHEN** a move of `stable` to 0.2.0, whose record names index `D` in the store `first`, is asked
- **THEN** the ask reads 0.2.0's record before reading anything of it, reads its claims from `D` in `first`, and reads `stable`'s policy at the landed head

#### Scenario: A signed move of a channel the policy no longer lists

- **WHEN** `timber promote --signed` is given a move of `edge` a member signed, and the policy at the landed head lists no `edge` for its component
- **THEN** the answer is absent naming `edge` and the component, and nothing is appended

### Requirement: The channel's name in the store is moved after the append

After the append, the channel's name SHALL be moved, in the store that
the record of the version it moved to names (`version-stores`), from
where that store names it to the version it moved to, a race lost on it
reported and repaired from the promotion chain (109).

#### Scenario: The name follows the chain

- **WHEN** `stable` is promoted from 0.1.0 to 0.2.0, each recorded in one store
- **THEN** after the drive store's append, `stable`'s name in that store is moved from 0.1.0's index to 0.2.0's
