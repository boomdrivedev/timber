# Spec Delta

## MODIFIED Requirements

### Requirement: Each channel says how it moves

The policy SHALL answer, of every channel it lists, how it moves: its
promotion policy, `auto` or `manual`; the channel of its component it is
bound to, where it is bound; the installations it comes after, where an
`after` makes it; and, for an auto channel bound to no other, whether it
takes prereleases as well as releases (37, 83, 125, 131,
`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`).

#### Scenario: Three channels, three ways

- **WHEN** a repository's policy lists `beta` auto, `edge` manual and `stable` manual and bound to `beta`
- **THEN** the channels answer says so of each, and only `stable` names a channel it is bound to

#### Scenario: Four channels, four gates

- **WHEN** a repository's policy lists `beta` auto, `edge` manual, `stable` manual and bound to `beta`, and `next` auto and bound to `beta`
- **THEN** the channels answer says so of each, and only `stable` and `next` name a channel they are bound to

#### Scenario: A following channel that takes prereleases

- **WHEN** a repository's policy lists `beta` auto and `alpha` auto with prereleases
- **THEN** the channels answer says `alpha` takes prereleases and `beta` takes releases alone

#### Scenario: A following channel that is bound

- **WHEN** a policy file declares a channel naming `promotes_from` and `prereleases = true`
- **THEN** the channels answer is unreadable naming the channel's table, and no channel of it is listed

#### Scenario: A channel spelled as before

- **WHEN** a policy file declares a channel with `on_each_publish = true`
- **THEN** the channels answer is unreadable naming the channel's table, and no channel of it is listed

### Requirement: The same line overrides a given

A key the repository writes in a given channel's table SHALL replace
the fragment's key: `policy` its promotion policy; `promotes_from` its
binding; `prereleases` whether an auto channel bound to no other takes
prereleases; `require` SHALL add claims, asked after those each version
requires; and `approvers` SHALL narrow who may sign a person's move of a
manual channel (C.10). No line SHALL widen who signs
(`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: A line that adds a claim

- **WHEN** `[channels.stable]` requires a rebuild claim from `verifier`
- **THEN** the policy for `stable` requires the rebuild alone, which a check of a move asks after the claims each version requires, and `stable` is still manual and bound to `beta`

#### Scenario: stable bound to alpha

- **WHEN** `[channels.alpha]` is written and `[channels.stable]` names `promotes_from = "alpha"`
- **THEN** `stable` is listed manual and bound to `alpha`, and its policy names `alpha` as the channel it is bound to

#### Scenario: beta made a promotion alone

- **WHEN** `[channels.beta]` names `policy = "manual"`
- **THEN** `beta` is listed manual, and no channel of the component is auto

#### Scenario: stable made auto

- **WHEN** `[channels.stable]` names `policy = "auto"`
- **THEN** `stable` is listed auto and still bound to `beta`

#### Scenario: beta taking prereleases

- **WHEN** `[channels.beta]` names `prereleases = true`
- **THEN** `beta` is listed auto with prereleases, and `stable` is still bound to `beta`

#### Scenario: A cycle of bindings

- **WHEN** `[channels.beta]` names `promotes_from = "stable"` while `stable` is bound to `beta`
- **THEN** the channels are unreadable naming a table of the cycle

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

- **WHEN** `[channels.prod]` names `promotes_from = "beta"` while the manual installation `prod` names `stable`
- **THEN** the channels are unreadable naming `[channels.prod]`

#### Scenario: The policy of a channel an after makes that soaks

- **WHEN** `us` names `stable`, `eu` names `stable` with `after = ["us"]` and `soak_time = "1h"`, and the policy for `eu` is asked
- **THEN** it requires a soak of `us` for `1h`, and names the signers `[signers]` lets claim a promotion as its promoters
