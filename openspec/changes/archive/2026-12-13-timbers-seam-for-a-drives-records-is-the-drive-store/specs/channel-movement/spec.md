## RENAMED Requirements

- FROM: `### Requirement: The policy's move and the keeper learn a channel through the answer`
- TO: `### Requirement: The policy's move and the drive store learn a channel through the answer`

## MODIFIED Requirements

### Requirement: A channel is its component and its name

A channel SHALL be known everywhere by its component and its name
together: two components' channels of one name SHALL be two channels,
with two chains, two store names and two policies (125). In a
repository that declares no component a channel SHALL be spelled by its
name alone, and in one that declares components by its component, a
slash and its name.

#### Scenario: Two components' `beta`

- **WHEN** a repository declares `lib` and `web` and both components' `beta` are promoted
- **THEN** the drive store holds two chains and the store two names, `channel/lib/beta` and `channel/web/beta`, and neither chain holds the other's claims

#### Scenario: No component declared

- **WHEN** a repository declares no component and its `beta` is promoted
- **THEN** the chain and the store name are spelled `beta` and `channel/beta`, as before components were spelled

### Requirement: The policy's move and the drive store learn a channel through the answer

The policy's move SHALL find the auto channels it moves, and each move
the channel, its promotion policy, its binding and who may sign it,
only through the policy seam's channels answer and policy for each
channel, reading no key of the policy file themselves (131, core.1,
core.2).

#### Scenario: The policy's move over a fake policy

- **WHEN** `timber follow` runs on a published version over a fake policy that lists `edge` auto, and a repository whose history holds no policy file
- **THEN** `edge` moves, and nothing of the repository's history but its landed head and its tags is read
