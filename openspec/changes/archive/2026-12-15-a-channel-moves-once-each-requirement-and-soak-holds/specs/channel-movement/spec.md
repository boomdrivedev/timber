## MODIFIED Requirements

### Requirement: An installation's channel is read as any channel

A channel an installation's words make SHALL be listed, judged and moved
like a given channel: its policy requires the claims its installation's
`require` and its line add, then, for one an `after` makes, a report of
each installation it comes after, a soak where its installation names
`soak_time`, and its promoters are the signers `[signers]` lets claim a
promotion (131, C.10). A line under it naming another way it moves
SHALL be unreadable naming its table (C.10).

#### Scenario: Promoting prod

- **WHEN** `prod` is made by a manual installation bound to `stable`, and the host signing as a signer `[signers]` lets claim a promotion promotes to `prod` a version `stable` has held
- **THEN** `prod` moves, and its chain holds the promotion

#### Scenario: The policy of a channel an after makes

- **WHEN** `us` names `stable` with `policy = "manual"`, `eu` names `stable` with `after = ["us"]`, and the policy for `eu` is asked
- **THEN** it requires a report of `us` and no acceptance, and names the signers `[signers]` lets claim a promotion as its promoters

#### Scenario: A line under prod that rebinds it

- **WHEN** `[channels.prod]` names `bound_to = "beta"` while the manual installation `prod` names `stable`
- **THEN** the channels are unreadable naming `[channels.prod]`

#### Scenario: The policy of a channel an after makes that soaks

- **WHEN** `us` names `stable`, `eu` names `stable` with `after = ["us"]` and `soak_time = "1h"`, and the policy for `eu` is asked
- **THEN** it requires a soak of `us` for `1h`, and names the signers `[signers]` lets claim a promotion as its promoters

### Requirement: A made channel takes its installation's policy

A channel a manual installation makes SHALL be manual, moved by a
person's move alone, and one an `after` makes SHALL be auto, moved by
the policy's move alone: on its installations' reports, or, where its
installation names `soak_time`, on its requirements, its installations'
soaks among them (41, 43, 97, C.10).

#### Scenario: prod's channel is manual

- **WHEN** the installation `prod` names `stable` and `policy = "manual"`
- **THEN** the channels answer lists `prod` manual and bound to `stable`

#### Scenario: eu's channel is auto

- **WHEN** `us` names `stable` with `policy = "manual"`, and `eu` names `stable` with `after = ["us"]`
- **THEN** the channels answer lists `eu` auto, bound to `us` and coming after `us`, and `us` manual and bound to `stable`
