## MODIFIED Requirements

### Requirement: A move's signer is one the channel's policy names for its kind

Each check SHALL count a move only where its signer is on the list the
channel's policy names for its kind, else refuse it naming both (9,
`a-channel-move-is-signed-by-whoever-makes-it`): for `ci`, an auto
channel's promoters, its cause a publish, reports where an `after`
makes it, or requirements where it moves on them; for `person`, the
members that may claim a promotion, none where it names teams, never of
a channel an `after` makes. A move naming no asker's kind counts
through none.

#### Scenario: The policy's move by a signer that is no promoter

- **WHEN** the policy lets only `main` claim a promotion, and the head of `beta`'s chain is a move naming `ci` as its asker's kind and signed by `desk`
- **THEN** an apply of an installation on `beta` is refused naming `desk` and `main` as who may sign, and the target is asked to apply nothing

#### Scenario: A cause that does not fit how the channel moves

- **WHEN** `stable` is manual, and the head of its chain is a move naming `ci` with a publish as its cause, signed by one of `stable`'s promoters
- **THEN** an apply of an installation on `stable` is refused naming the cause and that `stable` is manual, and the target is asked to apply nothing

#### Scenario: The policy's move of an auto channel bound to another

- **WHEN** `stable` is auto and bound to `beta`, and the head of its chain is a move naming `ci` with a publish as its cause, signed by one of `stable`'s promoters
- **THEN** the check of the move's signer counts it, and the check goes on to where it moves from

#### Scenario: A person's move by an approver

- **WHEN** `[channels.stable]` names `approvers = ["@release"]`, `chuck`, a member under `acme` that may claim a promotion, is a member of `@release` in the account, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `chuck` signed
- **THEN** the promotion is refused naming `stable` and the team `@release`, and nothing is appended

#### Scenario: A person's move by a promoter who is no approver

- **WHEN** `stable` names no approvers, `chuck` is the one member that may claim a promotion, and `timber promote --signed` is given a move of `stable` that `main`, one of `stable`'s promoters, signed
- **THEN** the promotion is refused naming `main` and `chuck`, and nothing is appended

#### Scenario: A person's move by a member who is no approver

- **WHEN** `stable` names no approvers, `chuck` is the one member that may claim a promotion, and `timber promote --signed` is given a move of `stable` that `dana`, another member under `acme` that may claim none, signed
- **THEN** the promotion is refused naming `dana` and `chuck`, and nothing is appended

#### Scenario: A person's move where the channel names no approvers

- **WHEN** `stable` names no approvers, `[signers.chuck]` is a member that may claim a promotion, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `chuck` signed
- **THEN** `stable` moves, its claim the one `chuck` signed, naming `person` as its asker's kind

#### Scenario: A person's move at the head of a channel an after makes

- **WHEN** `second` is made by an installation's `after`, and the head of its chain is a move naming `person`
- **THEN** an apply of an installation on `second` is refused naming the move's signer and `second`, and the target is asked to apply nothing

#### Scenario: A host's move from before

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy still lets `gate` claim a promotion
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A host's move whose signer the policy no longer names

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy no longer lets `gate` claim a promotion
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A promoter's move that names no kind, of a channel that waits on a person

- **WHEN** `stable` is manual, names no approvers, lets `desk` alone among members sign a person's move of it and `main` as its promoter, and the head of its chain names no asker's kind and is signed by `main` in a run on the governed branch
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `main` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: The policy's move on requirements of an auto channel bound to another

- **WHEN** `stable` is auto and bound to `beta`, and the head of its chain is a move naming `ci` with requirements as its cause, signed by one of `stable`'s promoters
- **THEN** the check of the move's signer counts it, and the check goes on to where it moves from

#### Scenario: A move on requirements of a channel bound to none

- **WHEN** `beta` is auto and bound to no channel, and the head of its chain is a move naming `ci` with requirements as its cause
- **THEN** an apply of an installation on `beta` is refused naming the cause and that `beta` moves on a publish, and the target is asked to apply nothing

## ADDED Requirements

### Requirement: A required test counts only a passed test of its suite and installation

A test claim SHALL count toward a required test only where its body
says the test passed, and, where the requirement names a suite, names
that suite, and, where it names an installation, names that
installation; a test that failed, of another suite or on another
installation, or whose body is not a test's, SHALL count for none
(`stable-moves-once-every-requirement-of-its-policy-holds`).

#### Scenario: e2e passed on staging

- **WHEN** `stable` requires a test of `e2e` on `staging` by `qa`, and the version's index carries a test `qa` signed of `e2e` on `staging` that passed
- **THEN** the check counts the requirement, naming that test among the claims that satisfied the policy

#### Scenario: e2e failed on staging

- **WHEN** the index carries only a test `qa` signed of `e2e` on `staging` that failed
- **THEN** the move is refused naming the required test of `e2e` on `staging`

#### Scenario: A suite passed on another installation

- **WHEN** the index carries only a test `qa` signed of `e2e` on `qa-eu` that passed
- **THEN** the move is refused naming the required test of `e2e` on `staging`

#### Scenario: A test with no body of a test

- **WHEN** `[acceptance]` requires a test by `qa`, and the index carries a test `qa` signed whose body says nothing of a result
- **THEN** the move is refused naming the required test

### Requirement: A soak holds once its installation ran the version, or a later one, for its soak time

A required soak of an installation SHALL count for a version as of a
moment where the installation's counted reports name the version or a
later one, by its semantic version, and the first such report since the
installation's last failed apply and last move back converged at least
the soak time before that moment, as its target told it
(`a-soak-counts-the-versions-after-it`). That report SHALL be the claim
that met the soak.

#### Scenario: A busy staging

- **WHEN** `stable` requires a soak of `staging` for `48h`, and `staging` reported `1.4.1` converged Monday 09:00, `1.4.2` Tuesday 09:00 and `1.4.3` Wednesday 09:00
- **THEN** as of Wednesday 09:00 the soak of `1.4.1` holds, met by the report of `1.4.1`, and the soak of `1.4.2` does not

#### Scenario: A version staging never ran

- **WHEN** `staging`'s counted reports name `1.4.1` alone, and a check judges `1.4.2` against a soak of `staging`
- **THEN** the soak of `1.4.2` is wanting, naming `staging` and that it reported no `1.4.2` or later

#### Scenario: A report its signer may not make

- **WHEN** `staging`'s only report of `1.4.1` is signed by a signer whose kinds lack `report`
- **THEN** the soak of `1.4.1` is wanting, as no report of `staging` counts

### Requirement: A failed apply or a move back ends each soak on its installation

A refusal of the act `apply` that its target gave, naming the
installation and its component, SHALL be a failed apply, and a
promotion in the chain of the channel the installation follows to a
version older than the one it moves from SHALL be a move back. Each
SHALL end every soak on that installation from its moment, and the
next counted report SHALL start the soak of each version up to the one
it names (`a-soak-counts-the-versions-after-it`).

#### Scenario: A failed apply on staging

- **WHEN** `staging` reported `1.4.1` converged Monday 09:00, its target refused the apply of `1.4.2` Tuesday 08:00, and it reported `1.4.2` converged Tuesday 10:00
- **THEN** as of Wednesday 09:00 the soak of `1.4.1` for `48h` is wanting, having run from Tuesday 10:00

#### Scenario: beta moved back

- **WHEN** `staging` follows `beta`, reported `1.4.2` converged Monday 09:00, and `beta` is moved back from `1.4.2` to `1.4.1` Tuesday 09:00, which `staging` reports converged Tuesday 09:30
- **THEN** as of Wednesday 09:00 the soak of `1.4.1` for `24h` is wanting, having run from Tuesday 09:30

#### Scenario: A refusal the check gave

- **WHEN** an apply of `staging` is refused because the head of `beta`'s chain names no asker's kind, and its target is asked nothing
- **THEN** no soak on `staging` ends

### Requirement: Each check judges a test and a soak as of the move's moment

The check of the policy's move SHALL judge each required test and soak
as of the moment it signs, and the check of a person's move or of an
apply as of the moment the promotion names, reading only reports,
refusals and promotions recorded by then, so a later failed apply never
undoes a move that counted. The policy's move SHALL read them from the
drive store's source; any other check MAY read them as last read.

#### Scenario: An apply after a failed apply

- **WHEN** `stable` moved to `1.4.1` on a soak of `staging` that held, `staging`'s target then refused an apply, and an installation on `stable` is applied
- **THEN** the apply's check counts the soak as of the move's moment, and the target is asked to apply `1.4.1`

#### Scenario: The policy's move on reports as last read

- **WHEN** `timber follow` judges a soak of `staging` while the drive store answers `staging`'s reports as last read
- **THEN** the soak is unreadable naming the drive store, and the channel does not move

### Requirement: A soak found wanting says how long it ran

A soak found wanting SHALL name its installation, its soak time, and
the time the installation has run the version or a later one since its
start, or that it reported none since its last failed apply and last
move back, in its answer's words and its machine-readable form alike
(57, 58).

#### Scenario: Twenty hours of forty-eight

- **WHEN** `staging` has run `1.4.1` or later for `20h`, and a check judges `1.4.1` against a soak of `staging` for `48h`
- **THEN** the soak is wanting, naming `staging`, `48h` and `20h`

#### Scenario: A soak refused at an apply

- **WHEN** the head of `stable`'s chain is a move to `1.4.1`, `stable` requires a soak of `staging` for `48h`, `staging` had run `1.4.1` or later for `20h` at the moment the move names, and an installation on `stable` is applied
- **THEN** the apply is refused, its refusal naming `staging`, `48h` and the 20 hours run in its words and in its machine-readable form, and the target is asked to apply nothing

### Requirement: The policy's move judges a soak on what the drive store's source holds

The policy's move SHALL answer a soak unreadable naming the drive store
where the drive store answers the installation's reports, the chain of
the channel the installation follows, or its own read, under which it
answers the refusals, as last read, since a copy behind may lack a
report, a move back or a failed apply another host recorded
(nothing-acts-on-a-chain-read-as-last-read).

#### Scenario: The policy's move on a chain as last read

- **WHEN** `timber follow` judges a soak of `staging` while the drive store answers `staging`'s reports from its source and the chain of `beta`, which `staging` follows, as last read
- **THEN** the soak is unreadable naming the drive store and the chain of `beta`, and the channel does not move

#### Scenario: The policy's move on refusals as last read

- **WHEN** `timber follow` judges a soak of `staging` while the drive store answers `staging`'s reports and `beta`'s chain from its source, but its own read as last read
- **THEN** the soak is unreadable naming the drive store and the refusals, and the channel does not move
