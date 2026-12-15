## ADDED Requirements

### Requirement: The policy's group holds a suite and a soak

The policy's group SHALL hold a policy to a channel's requirements of an
installation: a channel requiring a test of a suite on an installation
and a soak of an installation for a soak time, each answered with its
suite, installation, soak time and signers as written, and a channel an
`after` makes whose installation names a soak time requiring a soak of
each installation it comes after (9, 83, 131).

#### Scenario: stable's suite and soak

- **WHEN** the policy for `stable`, bound to `beta`, is asked at a revision whose policy requires a test of `e2e` on `staging` by `qa` and a soak of `staging` for `48h` by `deployer`
- **THEN** it answers both requirements in order, each with its suite or soak time, its installation and its signers

#### Scenario: A canary's soak

- **WHEN** the policy for `eu`, made by an `after` of `us` that names `soak_time = "1h"`, is asked
- **THEN** it requires a soak of `us` for `1h` by the signers that may claim a report

### Requirement: The checks over the fakes judge a test and a soak

The check group, over the fakes, SHALL hold each check to a required
test counted only passed, of its suite and on its installation, and to
a soak that counts the versions after it, ended by a failed apply and by
a move back, each judged as of the move's moment (9, 43, 91,
`a-soak-counts-the-versions-after-it`).

#### Scenario: A failed test

- **WHEN** a version's index carries a test of `e2e` on `staging` that failed, and `stable` requires a test of `e2e` on `staging`
- **THEN** the check refuses the move naming the required test

#### Scenario: A test of another suite or on another installation

- **WHEN** a version's index carries a passed test of `smoke` on `staging` and a passed test of `e2e` on `qa-eu`, and `stable` requires a test of `e2e` on `staging`
- **THEN** the check refuses the move naming the required test

#### Scenario: A soak across three versions

- **WHEN** `staging` reported `1.4.1`, `1.4.2` and `1.4.3` a day apart, and the check judges a soak of `staging` for `48h` as of the third report
- **THEN** the soak of `1.4.1` counts, met by the report of `1.4.1`, and the soak of `1.4.2` is wanting, naming `24h` run

#### Scenario: A failed apply ends a soak

- **WHEN** `staging`'s target refused an apply after it reported `1.4.1`, and it reported `1.4.2` after that
- **THEN** the soak of `1.4.1` runs from the report of `1.4.2`

#### Scenario: A move back ends a soak

- **WHEN** `staging` follows `beta` and reported `1.4.2`, `beta` was then moved back to `1.4.1`, and `staging` reported `1.4.1` after that
- **THEN** the soak of `1.4.1` runs from the report of `1.4.1` after the move back

#### Scenario: An apply's check as of the move's moment

- **WHEN** `stable` moved on a soak of `staging` that held, `staging`'s target then refused an apply, and an installation on `stable` is applied
- **THEN** the apply's check counts the move, and the target is asked to apply its version

### Requirement: The policy's move on requirements over the fakes

The policy's move's group SHALL hold the core's `timber follow` with no
version over the fakes: an auto channel bound to another moved to the
newest version its bound channel held whose requirements hold, naming
each claim as its cause, never to a version older than its head; a
channel whose requirement is wanting answered waiting, with nothing
signed, appended or recorded; and a channel an `after` makes that soaks,
moved on its installations' soaks (32, 33, 37, 39).

#### Scenario: stable one soak behind beta

- **WHEN** the fake policy lists `beta` auto and `stable` auto, bound to `beta` and requiring a soak of `staging` for `48h`, `beta` held three versions a day apart, each reported by `staging`, and `timber follow` is run with no version
- **THEN** `stable` moves to the oldest of the three, its promotion naming `ci` and as its cause `beta`'s promotion and the report that started the soak

#### Scenario: stable waits

- **WHEN** the same `stable` is asked again before any soak of a newer version holds
- **THEN** `stable`'s answer waits naming the newest version and the soak, nothing is signed, and the fake drive store records no refusal and no append

#### Scenario: A version older than stable's head

- **WHEN** `stable` is at a version, `beta` was moved back to an older version whose soak holds, and `beta`'s chain holds no version newer than `stable`'s head
- **THEN** `stable` is not moved, and its answer is that it is there already

#### Scenario: eu after us's soak

- **WHEN** the fake policy lists `eu` made by an `after` of `us` that names a soak time of `1h`, `us` has run a version for two hours, and `timber follow` is run with no version
- **THEN** `eu` moves to that version, its cause naming `us`'s report that started the soak
