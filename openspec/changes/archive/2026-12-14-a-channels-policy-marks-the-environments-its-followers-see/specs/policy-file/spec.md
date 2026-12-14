## ADDED Requirements

### Requirement: A channel names the installations its followers see

A channel's table in force MAY name `followers_see`, a list of
installations of the channel's component that the file declares,
whichever channel each follows; its followers SHALL see those, in the
order written, each once, and none where it names none
(`a-follow-carries-where-the-publisher-runs-each-version`, C.10). A
line under a channel an installation makes MAY name it, as it changes
nothing of how that channel moves.

#### Scenario: Stable's followers see two installations

- **WHEN** the file declares `production`, following `stable`, and `staging`, following `beta`, and `[channels.stable]` names `followers_see = ["production", "staging"]`
- **THEN** the channels answer `stable` with `production` and `staging` as the installations its followers see, in that order, and `beta` with none

#### Scenario: A channel that names none

- **WHEN** the file declares `production`, following `stable`, and no channel's table names `followers_see`
- **THEN** every channel is answered with no installation its followers see

#### Scenario: A name written twice

- **WHEN** `[channels.stable]` names `followers_see = ["production", "production"]`
- **THEN** `stable` is answered with `production` once

#### Scenario: A component's channel

- **WHEN** the file declares `lib` and `web`, `[installations.web.site]` names `channel = "stable"`, and `[channels.web.stable]` names `followers_see = ["site"]`
- **THEN** `stable` of `web` is answered with `site`, and `stable` of `lib` with none

#### Scenario: A line under a manual installation's channel

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `followers_see = ["prod"]`
- **THEN** `prod` is listed manual and bound to `stable`, with `prod` as the installation its followers see

### Requirement: A `followers_see` outside its form is unreadable

A `followers_see` that is no list of text SHALL make the channels and
the installations unreadable naming the channel's table and
`followers_see`. A name in it that is no installation of the channel's
component that the file declares SHALL make them unreadable naming the
table, `followers_see` and the name (C.10).

#### Scenario: A word in place of a list

- **WHEN** `[channels.stable]` names `followers_see = "production"`
- **THEN** the channels are unreadable naming `[channels.stable]` and `followers_see`

#### Scenario: An installation the file does not declare

- **WHEN** the file declares no installation `demo`, and `[channels.stable]` names `followers_see = ["demo"]`
- **THEN** the channels are unreadable naming `[channels.stable]`, `followers_see` and `demo`

#### Scenario: An installation of another component

- **WHEN** the file declares `lib` and `web`, `[installations.web.site]` names `channel = "stable"`, and `[channels.lib.stable]` names `followers_see = ["site"]`
- **THEN** the channels are unreadable naming `[channels.lib.stable]`, `followers_see` and `site`

### Requirement: The givens' fragment names no installation a follower sees

A table of the givens' fragment that names `followers_see` SHALL make
every answer unreadable naming the fragment and the key, as any key a
given's table does not hold, since a fragment knows no repository's
installations; the givens' channels SHALL show their followers none
until the repository's line names some (C.10).

#### Scenario: A fragment naming followers_see

- **WHEN** the fragment's `[channels.stable]` names `followers_see = ["production"]`
- **THEN** the channels are unreadable naming the givens' `[channels.stable]` and `followers_see`

#### Scenario: The givens as shipped

- **WHEN** the file at the revision holds `[acceptance]` and no `[channels]`, over the fragment shipped
- **THEN** `beta` and `stable` are each answered with no installation their followers see

## MODIFIED Requirements

### Requirement: Each audience lists the claims it requires, in order

`[acceptance]` and `[layout]` SHALL each hold `require`, a list of
claims in the order the verdict reads them, each with its `kind`, its
`check` where it is a verdict, and the `signers` by their names in
`[signers]` (82). A channel's table SHALL hold such a list in
`require` or leave it out, requiring nothing of its own, and MAY name
`policy`, `approvers`, `bound_to`, `prereleases` or `followers_see`
(83, 37, C.10). The acceptance and layout tables SHALL name no channel.

#### Scenario: Acceptance requires two claims

- **WHEN** `[acceptance]` requires provenance from `laptop`, then a verdict of the check `cli:test` from `box`
- **THEN** the acceptance policy, the claims each version requires, answers those two claims in that order, each with its signers as `[signers]` names them

#### Scenario: A bound channel

- **WHEN** `[channels.next]` names `bound_to = "edge"` and `[channels.edge]` is declared
- **THEN** the policy for the channel `next` names `edge` as the channel it is bound to

#### Scenario: Acceptance naming a channel

- **WHEN** `[acceptance]` names `bound_to`
- **THEN** the answer is unreadable, naming the file and the table

#### Scenario: A signer no table names

- **WHEN** a required claim names a signer `[signers]` does not hold
- **THEN** the answer is unreadable, naming the file, the revision and the signer

#### Scenario: A table naming followers_see alone

- **WHEN** the file declares `production`, following `beta`, and `[channels.edge]` names only `followers_see = ["production"]`
- **THEN** `edge` is listed auto and bound to no channel, with `production` as the installation its followers see

### Requirement: The profile lists the channels the file declares

The profile SHALL answer channels with every channel the table in force
lists, the givens of every component among them, and each channel an
installation's words make, once each, ordered by name and then
component, each with its component, how it moves and the installations
its followers see (131, C.10). Where the revision holds no policy file
the answer SHALL be the givens the fragment declares, of the one
component.

#### Scenario: Two components' channels

- **WHEN** the file declares `lib` and `web`, `[channels.lib.next]` names `bound_to = "beta"` and `policy = "manual"`, and `[channels.web.edge]` names `policy = "auto"`
- **THEN** the channels answer `beta` of `lib` and of `web` auto, `edge` of `web` auto, `next` of `lib` manual and bound to `beta`, and `stable` of each manual and bound to its `beta`, in that order

#### Scenario: No channel declared

- **WHEN** the file at the revision holds `[acceptance]` and no `[channels]` or `[installations]`, or the revision holds no policy file
- **THEN** the channels answer `beta` auto and `stable` manual and bound to `beta`

#### Scenario: A checkout's channel is not read

- **WHEN** the working tree's policy file declares a channel the file at the revision does not
- **THEN** the channels at that revision do not list it (65, core.22)
