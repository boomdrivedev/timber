# Spec Delta

## ADDED Requirements

### Requirement: A channel names the times that its checks are asked for

A channel's table in force MAY name `check_schedule`, the times that the
checks it requires are asked for, in five-field cron, and `timezone`, the
IANA name of the time zone that the times are in, which SHALL be UTC where
it names none. A line under a channel that an installation makes MAY name
both
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version`).

#### Scenario: Each night in New York

- **WHEN** `[channels.live]` names `bound_to = "beta"`, `check_schedule = "0 2 * * *"` and `timezone = "America/New_York"`, and requires `shop:load-test`
- **THEN** the file is read, and `live` is listed bound to `beta`

#### Scenario: A given channel

- **WHEN** `[channels.stable]` names `check_schedule = "0 2 * * *"` alone
- **THEN** the file is read, since the given `stable` is bound to `beta`

#### Scenario: A line under a made channel

- **WHEN** the installation `eu` names `after = ["us"]`, and `[channels.eu]` names `check_schedule = "0 2 * * *"`
- **THEN** the file is read, and `eu` moves as its installation's words say

### Requirement: Times or a zone outside their form are unreadable

A `check_schedule` that is no five-field cron and a `timezone` that names
no time zone SHALL each make the channels unreadable, naming the table,
the key, what was written and why. A zone SHALL be judged by the time zone
names that timber itself holds, so each host, CI job and page answers one
file alike.

#### Scenario: Words in place of times

- **WHEN** `[channels.live]` names `check_schedule = "every night"`
- **THEN** the channels are unreadable naming `[channels.live]`, `check_schedule` and `every night`, and saying that a schedule is five fields

#### Scenario: An hour that no day has

- **WHEN** `[channels.live]` names `check_schedule = "0 25 * * *"`
- **THEN** the channels are unreadable naming `check_schedule`, the hour and `25`

#### Scenario: A nickname

- **WHEN** `[channels.live]` names `check_schedule = "@daily"`
- **THEN** the channels are unreadable naming `check_schedule` and `@daily`

#### Scenario: No such zone

- **WHEN** `[channels.live]` names `timezone = "New York"`
- **THEN** the channels are unreadable naming `[channels.live]`, `timezone` and `New York`

### Requirement: A schedule is refused on a channel that promotes from no other

A `check_schedule` in the table in force of a channel bound to no other
SHALL make the channels unreadable, naming the table and the key and
saying that the channel promotes from no other, whether the channel is
auto or manual.

#### Scenario: An auto channel bound to none

- **WHEN** `[channels.edge]` names `policy = "auto"` and `check_schedule = "0 2 * * *"`, and no `bound_to`
- **THEN** the channels are unreadable naming `[channels.edge]` and `check_schedule`, and saying that `edge` promotes from no other channel

#### Scenario: A manual channel bound to none

- **WHEN** `[channels.edge]` names `policy = "manual"` and `check_schedule = "0 2 * * *"`, and no `bound_to`
- **THEN** the channels are unreadable naming `[channels.edge]` and `check_schedule`

### Requirement: A schedule changes nothing of how a channel moves

`check_schedule` and `timezone` SHALL change no answer of how a channel
moves or of what it requires, and timber SHALL start nothing by them.

#### Scenario: With the keys and without

- **WHEN** one file names both keys on `live` and another is the same without them
- **THEN** the channels and the policy for `live` are answered the same for both

## MODIFIED Requirements

### Requirement: Each audience lists the claims it requires, in order

`[acceptance]` and `[layout]` SHALL each hold `require`, a list of
claims in the order the verdict reads them, each with its `kind`, its
`check` where it is a verdict, and the `signers` by their names in
`[signers]` (82). A channel's table SHALL hold such a list in
`require` or leave it out, and MAY name `policy`, `approvers`,
`bound_to`, `prereleases`, `followers_see`, `check_schedule` or
`timezone` (83, 37, C.10). The acceptance and layout tables SHALL name no
channel.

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
