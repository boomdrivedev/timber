# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A soak time is a whole number of minutes, hours or days`
- TO: `### Requirement: A soak time is a whole number and one unit`

## ADDED Requirements

### Requirement: The policy in force refuses a renamed key and names the new one

Where the file in force names a key by the name it had, `bound_to` of a
channel or `keep_days` of `[cache]`, every answer SHALL be unreadable
naming the file, the table, the key and the new name with the value to
write. One answer SHALL name every such key beside every key that timber
does not know
(`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`,
`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

#### Scenario: A channel that names bound_to

- **WHEN** `[channels.stable]` names `bound_to = "beta"`
- **THEN** the policy is unreadable naming `[channels.stable]` and `bound_to`, with `promotes_from = "beta"` to write

#### Scenario: A cache that names keep_days

- **WHEN** `[cache]` names `keep_days = 14`
- **THEN** the policy is unreadable naming `[cache]` and `keep_days`, with `expire_after = "14d"` to write

#### Scenario: Two channels and an unknown key

- **WHEN** `[channels.next]` and `[channels.stable]` each name `bound_to`, and `[channels.stable]` names `aprovers`
- **THEN** one answer names all three, each with its table

#### Scenario: Both names in one table

- **WHEN** `[channels.stable]` names `bound_to = "beta"` and `promotes_from = "beta"`
- **THEN** the policy is unreadable naming `[channels.stable]` and `bound_to`, saying to remove it since the table names `promotes_from` too

### Requirement: An older revision reads a renamed key as it was written

Asked for the policy of an older revision, the profile SHALL read a key
by the name it had as the new key, with the meaning it had: `bound_to` as
`promotes_from`, and `keep_days` as that many days, and never as a key left
out. Where a table names both, the name it had SHALL count, as it did for
the timber of that revision, and the new name SHALL be answered as left
out. A table that names the new key alone SHALL be read by it.

#### Scenario: A binding at an older revision

- **WHEN** the policy of an older revision is asked, whose `[channels.stable]` names `policy = "manual"` and `bound_to = "edge"`
- **THEN** `stable` is listed manual and bound to `edge`, and no key is answered as left out

#### Scenario: A binding laid over a given at an older revision

- **WHEN** the policy of an older revision is asked, whose `[channels.beta]` names `bound_to = "edge"`, and the fragment's `beta` is auto and bound to no channel
- **THEN** `beta` is listed auto and bound to `edge`

#### Scenario: Both names at an older revision

- **WHEN** the policy of an older revision is asked, whose `[channels.stable]` names `bound_to = "edge"` and `promotes_from = "beta"`
- **THEN** `stable` is bound to `edge`, and `promotes_from` of `[channels.stable]` is answered as left out

#### Scenario: The new name at an older revision

- **WHEN** the policy of an older revision is asked, whose `[channels.stable]` names `promotes_from = "edge"` alone
- **THEN** `stable` is bound to `edge`, and no key is answered as left out

#### Scenario: A keeping time at an older revision

- **WHEN** the keeping time of an older revision is asked, whose `[cache]` names `keep_days = 14`
- **THEN** the profile answers fourteen days, written

#### Scenario: The first policy names bound_to

- **WHEN** the first revision that lists a member names `bound_to`, and the head names `promotes_from`
- **THEN** the repository's first policy is that first revision

### Requirement: A soak time or an access at an older revision reads as it was written

A `soak_time` and an `access` that timber read before SHALL read at an
older revision as the same time, and be answered as written, since each
form that was right is right still.

#### Scenario: Each form of before

- **WHEN** the policy of an older revision is asked, whose soak times are `"30m"`, `"48h"` and `"2d"` and whose access is `"60m"`
- **THEN** they are answered as written, 1800, 172800 and 172800 seconds and sixty minutes

### Requirement: What the refusal of a length of time says to write is taken

Each value that the refusal of a `soak_time` or of an `access` tells a
person to write SHALL be one that the same key takes
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: Each value told

- **WHEN** a `soak_time` or an `access` is refused, and each value that the refusal gives to write is written in its place
- **THEN** each reads

### Requirement: Acceptance and the layout name no channel's binding

`[acceptance]` and `[layout]` in force SHALL be refused for `promotes_from`
and for `bound_to`, each by the key written. At an older revision
`promotes_from` there SHALL be left out and named, as a key that the timber
of that revision did not know.

#### Scenario: Acceptance naming both

- **WHEN** `[acceptance]` in force names `promotes_from` and `bound_to`
- **THEN** one answer names both keys

#### Scenario: Acceptance naming a channel at an older revision

- **WHEN** the policy of an older revision is asked, whose `[acceptance]` or `[layout]` names `promotes_from = "beta"`
- **THEN** its claims are answered as though the key were not written, and the key is answered as left out

## MODIFIED Requirements

### Requirement: Each audience lists the claims it requires, in order

`[acceptance]` and `[layout]` SHALL each hold `require`, a list of
claims in the order the verdict reads them, each with its `kind`, its
`check` where it is a verdict, and the `signers` by their names in
`[signers]` (82). A channel's table SHALL hold such a list in
`require` or leave it out, requiring nothing of its own, and MAY name
`policy`, `approvers`, `promotes_from`, `prereleases` or `followers_see`
(83, 37, C.10). The acceptance and layout tables SHALL name no channel.

#### Scenario: Acceptance requires two claims

- **WHEN** `[acceptance]` requires provenance from `laptop`, then a verdict of the check `cli:test` from `box`
- **THEN** the acceptance policy, the claims each version requires, answers those two claims in that order, each with its signers as `[signers]` names them

#### Scenario: A bound channel

- **WHEN** `[channels.next]` names `promotes_from = "edge"` and `[channels.edge]` is declared
- **THEN** the policy for the channel `next` names `edge` as the channel it is bound to

#### Scenario: Acceptance naming a channel

- **WHEN** `[acceptance]` or `[layout]` in force names `promotes_from`, and again where it names `bound_to`
- **THEN** each answer is unreadable, naming the file, the table and the key, and saying that only a channel promotes from another or is bound to one

#### Scenario: A signer no table names

- **WHEN** a required claim names a signer `[signers]` does not hold
- **THEN** the answer is unreadable, naming the file, the revision and the signer

#### Scenario: A table naming followers_see alone

- **WHEN** the file declares `production`, following `beta`, and `[channels.edge]` names only `followers_see = ["production"]`
- **THEN** `edge` is listed auto and bound to no channel, with `production` as the installation its followers see

### Requirement: A channel is bound within its component

A `promotes_from` SHALL name a channel of the same component that the table
in force lists, given, switched on, declared by hand or made by an
installation; one that names a channel of no
such kind SHALL be unreadable naming the table and the channel it names
(37, 125). A channel's component and how it moves SHALL be read the same way
whether the channels are listed or one channel's policy is asked, so
the two never disagree (83).

#### Scenario: A binding across components

- **WHEN** `[channels.lib.next]` names `promotes_from = "edge"`, and only `[channels.web.edge]` declares an `edge`
- **THEN** the channels are unreadable, naming `[channels.lib.next]` and `edge`, and so is the policy for `next` of `lib`

#### Scenario: A binding to a channel not declared

- **WHEN** `[channels.next]` names `promotes_from = "edge"` and neither the file nor the fragment declares an `edge` and no installation makes one
- **THEN** the channels are unreadable, naming `[channels.next]` and `edge`

#### Scenario: A binding to a given channel

- **WHEN** `[channels.next]` names `promotes_from = "beta"` and the file writes no line under `beta`
- **THEN** `next` is bound to the given `beta`

### Requirement: The profile lists the channels the file declares

The profile SHALL answer channels with every channel the table in force
lists, the givens of every component among them, and each channel an
installation's words make, once each, ordered by name and then
component, each with its component, how it moves and the installations
its followers see (131, C.10). Where the revision holds no policy file
the answer SHALL be the givens the fragment declares, of the one
component.

#### Scenario: Two components' channels

- **WHEN** the file declares `lib` and `web`, `[channels.lib.next]` names `promotes_from = "beta"` and `policy = "manual"`, and `[channels.web.edge]` names `policy = "auto"`
- **THEN** the channels answer `beta` of `lib` and of `web` auto, `edge` of `web` auto, `next` of `lib` manual and bound to `beta`, and `stable` of each manual and bound to its `beta`, in that order

#### Scenario: No channel declared

- **WHEN** the file at the revision holds `[acceptance]` and no `[channels]` or `[installations]`, or the revision holds no policy file
- **THEN** the channels answer `beta` auto and `stable` manual and bound to `beta`

#### Scenario: A checkout's channel is not read

- **WHEN** the working tree's policy file declares a channel the file at the revision does not
- **THEN** the channels at that revision do not list it (65, core.22)

### Requirement: How a declared channel moves is read from its table

A channel's table in force SHALL name its promotion policy in `policy`,
`auto` or `manual`, and be read as `auto` where it writes none, as an
installation's is; and SHALL be bound where it names `promotes_from`
(`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`,
37, 131). Any other `policy` word SHALL be unreadable naming the table
and the word.

#### Scenario: A hand-declared following channel

- **WHEN** `[channels.edge]` names `policy = "auto"`
- **THEN** `edge` is listed auto and bound to no channel

#### Scenario: A channel of neither key

- **WHEN** `[channels.edge]` names only `require`
- **THEN** `edge` is listed auto and bound to no channel

#### Scenario: A manual channel bound to another

- **WHEN** `[channels.next]` names `policy = "manual"` and `promotes_from = "beta"`
- **THEN** `next` is listed manual and bound to `beta`

#### Scenario: An auto channel bound to another

- **WHEN** `[channels.next]` names `promotes_from = "beta"` and no `policy`
- **THEN** `next` is listed auto and bound to `beta`

#### Scenario: A policy word there is not

- **WHEN** `[channels.edge]` names `policy = "sometimes"`
- **THEN** the channels are unreadable naming `[channels.edge]` and `sometimes`

### Requirement: A following channel's prereleases are read from its table

An auto channel bound to no other SHALL take releases alone unless its
table in force names `prereleases = true`, and then prereleases too
(C.10). `prereleases` in the table in force of a manual channel, or of
one bound to another, SHALL be unreadable naming the table and the key,
since such a channel takes no version from a publish of its own choosing
(37).

#### Scenario: A hand-declared channel taking prereleases

- **WHEN** `[channels.edge]` names `policy = "auto"` and `prereleases = true`
- **THEN** `edge` is listed auto with prereleases

#### Scenario: prereleases on a bound channel

- **WHEN** `[channels.stable]` names `prereleases = true`
- **THEN** the channels are unreadable naming `[channels.stable]` and `prereleases`

#### Scenario: prereleases on a manual channel bound to none

- **WHEN** `[channels.edge]` names `policy = "manual"` and `prereleases = true`
- **THEN** the channels are unreadable naming `[channels.edge]` and `prereleases`

#### Scenario: prereleases on a bound auto channel

- **WHEN** `[channels.next]` names `promotes_from = "beta"`, `policy = "auto"` and `prereleases = true`
- **THEN** the channels are unreadable naming `[channels.next]` and `prereleases`

### Requirement: The table in force lays the fragment beneath the file

The profile SHALL read every answer from one table in force: the
repository's file as written, with the fragment's table of each channel
it holds laid beneath the repository's table of that channel in every
component, as `[channels.<name>]` where no component is declared and
`[channels.<component>.<name>]` where components are (C.10, 125).

#### Scenario: A line under one component's given

- **WHEN** the file declares `lib` and `web` and `[channels.lib.stable]` requires a rebuild from `verifier`
- **THEN** the policy for `stable` of `lib` requires the rebuild, and the policy for `stable` of `web` requires no claim, both manual and bound to their component's `beta`

#### Scenario: A line that restates how a given moves

- **WHEN** `[channels.stable]` names `policy = "manual"`, `promotes_from = "beta"` and a `require`
- **THEN** `stable` is listed manual and bound to `beta`, and its policy requires the line's claims

#### Scenario: A fragment that does not parse

- **WHEN** the profile is given a fragment that is not well formed, and the channels or any policy are asked
- **THEN** the answer is unreadable naming the givens, with the parser's words verbatim

#### Scenario: The shipped fragment

- **WHEN** the shipped fragment is read
- **THEN** it parses, declares `beta` auto with releases alone and `stable` manual and bound to `beta`, gives thirty days' keeping, and holds no channel off

### Requirement: A channel an after makes lists its installations

The profile SHALL list a channel an installation's `after` makes as
bound to the channel the installations it names follow, coming after
those installations, in the order `after` names them (131, C.10). A
channel bound by `promotes_from`, or by a manual installation, SHALL come
after none.

#### Scenario: eu after us

- **WHEN** `us` names `stable` with `policy = "manual"`, and `eu` names `stable` with `after = ["us"]`
- **THEN** the channels answer lists `eu` bound to `us` and coming after `us`, and `us` bound to `stable` and coming after none

### Requirement: A key the repository writes replaces the fragment's

A key the repository writes SHALL replace the fragment's key alone. The
fragment's `prereleases` SHALL be left out where the repository's
`policy` makes the channel manual or its `promotes_from` binds it, unless the
repository writes its own `prereleases` (C.10).

#### Scenario: stable made to move on each publish

- **WHEN** `[channels.stable]` names `policy = "auto"`
- **THEN** `stable` is listed auto and still bound to `beta`, so it moves at each `timber follow` that moves `beta`

#### Scenario: beta made manual

- **WHEN** `[channels.beta]` names `policy = "manual"`
- **THEN** `beta` is listed manual and bound to no channel

#### Scenario: A given that takes prereleases, bound by the repository

- **WHEN** the fragment holds `canary`, auto with `prereleases = true`, and `[channels.canary]` names `promotes_from = "beta"`
- **THEN** `canary` is listed auto and bound to `beta`, and the channels are read

### Requirement: An installation's channel is named for it

The channel a manual or after installation is given SHALL take the
installation's name, in its component, and a line under it SHALL add the
claims it names (C.10). A channel so made that shares a name with a
channel the fragment holds, held or not, or with another made channel,
or a line under it naming another binding, a `policy` other than the one
its installation gives it, or `prereleases`, SHALL be unreadable naming
the table (C.10).

#### Scenario: A manual installation named beta

- **WHEN** `[installations.beta]` names `channel = "stable"` and `policy = "manual"`
- **THEN** the channels are unreadable naming `[installations.beta]`

#### Scenario: A line that restates prod's binding

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `promotes_from = "stable"`, `policy = "manual"` and a `require`
- **THEN** `prod` is listed manual and bound to `stable`, and its policy requires the line's claims

#### Scenario: A line that makes prod auto

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `policy = "auto"`
- **THEN** the channels are unreadable naming `[channels.prod]` and `policy`

#### Scenario: Approvers under a made channel

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `approvers = ["@release"]`
- **THEN** the channels are unreadable naming `[channels.prod]` and `approvers`, and saying who may ask for `prod` is written on `[installations.prod]`

#### Scenario: A manual installation named for a held given

- **WHEN** the fragment holds `lts` held, and `[installations.lts]` names `channel = "stable"` and `policy = "manual"`, and the file writes no `[channels.lts]`
- **THEN** the channels are unreadable naming `[installations.lts]`

### Requirement: The keeping time is read from `[cache]`, given thirty days

The profile SHALL answer the keeping time from `expire_after` under the
file's `[cache]` table, a length of time of `"0s"` or more, as written;
and where the file writes none, or the revision holds no file, the
fragment's `[cache] expire_after = "30d"`, as given (145, C.10,
`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: A time written

- **WHEN** the file at the revision holds `[cache]` with `expire_after = "14d"`
- **THEN** the profile answers fourteen days, written

#### Scenario: No time written

- **WHEN** the file at the revision holds no `[cache]` table
- **THEN** the profile answers thirty days, given

#### Scenario: A time of none

- **WHEN** the file writes `expire_after = "0s"`
- **THEN** the profile answers no time at all, written

#### Scenario: A time shorter than a day

- **WHEN** the file writes `expire_after = "36h"`
- **THEN** the profile answers 129600 seconds, written

### Requirement: A `[cache]` table outside its form is unreadable

A key under `[cache]` other than `expire_after`, and an `expire_after`
that is no length of time, SHALL make the keeping time unreadable naming
the key and the file, with what to write in place of the value (58,
C.10).

#### Scenario: Another key

- **WHEN** the file's `[cache]` writes `keep = 14`
- **THEN** the keeping time is unreadable naming `keep`

#### Scenario: A time of another form

- **WHEN** the file writes `expire_after = "1d12h"`, or `expire_after = 30`
- **THEN** the keeping time is unreadable naming `expire_after`, the first with `36h` to write, and the second saying that `30` has no unit

### Requirement: A soak time is a whole number and one unit

A `soak_time` SHALL be a length of time: text of a whole number and one
of `s`, `m`, `h`, `d` and `w`, of `"1s"` or more, with no greatest time
of its own (`a-length-of-time-is-a-whole-number-and-one-unit`). The
profile SHALL answer it as written. Any other value SHALL be unreadable
naming the table, the key and the value, with what to write in its place
(58).

#### Scenario: Two days

- **WHEN** a soak names `soak_time = "2d"`
- **THEN** the policy answers the soak time `2d`, which is 172800 seconds

#### Scenario: A week and ninety seconds

- **WHEN** one soak names `soak_time = "1w"` and another `soak_time = "90s"`
- **THEN** the policy answers `1w`, which is 604800 seconds, and `90s`, which is 90

#### Scenario: A soak time of two parts

- **WHEN** a soak names `soak_time = "1h30m"`
- **THEN** the policy file is unreadable naming the table, `soak_time` and `1h30m`, with `90m` to write

#### Scenario: A soak time of no unit

- **WHEN** a soak names `soak_time = "48"`
- **THEN** the policy file is unreadable naming the table and `48`

#### Scenario: A soak time of zero

- **WHEN** a soak names `soak_time = "0h"`
- **THEN** the policy file is unreadable naming the table and `0h`, and the least time, `1s`

### Requirement: An `access` is one hour or less, carried as written

An `access` SHALL be a length of time in whole minutes, from `"1m"` to
`"1h"` (`a-length-of-time-is-a-whole-number-and-one-unit`), since a yes
grants temporary access for at most one hour
(`a-yes-grants-temporary-access-for-one-task`). The profile SHALL carry
it as written, and answer none where it is unwritten, which reads as one
hour.

#### Scenario: Thirty minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "30m"`
- **THEN** installations answers `prod` with the access `30m`, as written

#### Scenario: Sixty minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "60m"`
- **THEN** installations answers `prod` with the access `60m`, as written, never `1h`

#### Scenario: No access written

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` alone
- **THEN** installations answers `prod` with no access, which reads as one hour

#### Scenario: Two hours

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "2h"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying a yes grants temporary access for at most one hour

#### Scenario: Sixty-one minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "61m"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying a yes grants temporary access for at most one hour

#### Scenario: A day

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "1d"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying a yes grants temporary access for at most one hour

#### Scenario: A number

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = 60`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying that `60` has no unit

#### Scenario: No time

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "0m"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access` and the least time, `1m`

#### Scenario: Seconds that are whole minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "120s"`
- **THEN** installations answers `prod` with the access `120s`, as written, which is two minutes

#### Scenario: Seconds that are not whole minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "90s"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]`, `access` and `90s`, saying that an access is in whole minutes, with `1m` or `2m` to write

#### Scenario: A text that means seconds that are not whole minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "1m30s"`, or `access = 90`
- **THEN** the channels and the installations are unreadable naming `access` and what was written, with `1m` or `2m` to write

### Requirement: A key that timber does not know makes the policy in force unreadable

Where the file holds a key or a table that timber does not know, every
answer of the policy in force, and of the checkout for timber's workflow,
SHALL be unreadable, naming the file, where it was read, the table and the
key. One answer SHALL name every such key, in the file's tables by name
(`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

#### Scenario: A misspelled key in a channel

- **WHEN** `[channels.stable]` names `aprovers = ["@release"]`
- **THEN** the policy for `stable` is unreadable, naming `[channels.stable]`, `aprovers` and `approvers`, and so are acceptance, the installations and the declarations

#### Scenario: Two keys in two tables

- **WHEN** `[version]` names `prefx` and `[cache]` names `expire_aftr`
- **THEN** one answer names both keys, each with its table and its closest key

#### Scenario: A table that is misspelled

- **WHEN** the file holds `[chanels.stable]`
- **THEN** the answer names `[chanels]` and `[channels]` to write in its place

### Requirement: The refusal of an unknown key says what to write

The words SHALL name the closest key of the same table where one is close.
Where none is, they SHALL name every key that the table holds. A key that
timber reads only to refuse SHALL never be named as one to write.

#### Scenario: A close key

- **WHEN** `[channels.stable]` names `aprovers`
- **THEN** the words are `[channels.stable] names aprovers, which timber does not know: write approvers in its place`

#### Scenario: No close key

- **WHEN** `[cache]` names `colour`
- **THEN** the words name `[cache]` and `colour`, and say that the table holds `expire_after`

#### Scenario: A key close to one read only to refuse it

- **WHEN** `[channels.stable]` names `heldd`
- **THEN** the words list the channel's keys, and `held` is not among them
