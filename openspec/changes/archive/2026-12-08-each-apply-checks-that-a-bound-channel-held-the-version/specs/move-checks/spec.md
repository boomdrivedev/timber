## ADDED Requirements

### Requirement: A bound channel's move is to a version its bound channel held

Where the channel's policy binds it to another channel, each check SHALL
count a move of it only where the bound channel's chain holds a
promotion to the index the move moves to, whether or not the bound
channel is still at it, and otherwise SHALL refuse the move naming the
channel and the channel it is bound to (37, 83,
`a-channel-is-its-component-and-its-name`). A bound channel's chain read
as last read SHALL serve, since a chain only grows.

#### Scenario: A head to a version the bound channel never held

- **WHEN** `stable` is bound to `beta`, and the head of `stable`'s chain, signed by one of `stable`'s approvers and moving from where its predecessor moved to, moves it to `0.3.0`, which no promotion in `beta`'s chain moved to
- **THEN** an apply of an environment on `stable` is refused naming `stable` and `beta`, and the target is asked to apply nothing

#### Scenario: A head to a version the bound channel has since left

- **WHEN** `stable` is bound to `beta`, `beta`'s chain moved to `0.2.0` and then to `0.3.0`, and the head of `stable`'s chain moves it to `0.2.0`
- **THEN** the check counts `0.2.0` as held by `beta`

#### Scenario: The head of a channel an after makes

- **WHEN** `second` names `after = ["first"]`, so its channel `second` is bound to `first`'s channel, and the head of `second`'s chain is a policy's move to an index no promotion in `first`'s chain moved to
- **THEN** an apply of `second` is refused naming `second` and `first`, and the target is asked to apply nothing

#### Scenario: A person's move to a version the bound channel never held

- **WHEN** `stable` is bound to `beta`, and the host signing as one of `stable`'s approvers runs `timber promote 0.3.0 --to stable` for a version `beta` was never promoted to
- **THEN** the move is refused naming `stable` and `beta`, before it is signed, and nothing is appended
