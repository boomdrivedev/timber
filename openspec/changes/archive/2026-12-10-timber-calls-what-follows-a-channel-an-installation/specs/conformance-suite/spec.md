## RENAMED Requirements

- FROM: `### Requirement: The register after environments in status`
- TO: `### Requirement: The register after installations in status`

- FROM: `### Requirement: Status's channels over the fakes, beside the environments`
- TO: `### Requirement: Status's channels over the fakes, beside the installations`

## MODIFIED Requirements

### Requirement: Status over the fakes

The status group SHALL hold status to 58, 60, 61 and 62: answered from
what the host keeps and what the ledger and the store answer, with no
signer or target asked, and nothing written but the host's copy.

#### Scenario: Status after a publish

- **WHEN** status is asked after a publish, in a world whose policy declares no installation
- **THEN** it answers the component, version, revision and index published with the notes the index names, byte for byte, no fake records a call after the publish's last, and no file of the record changes

#### Scenario: The record read with a file reader

- **WHEN** an entry of the host's record is read as plain JSON from its file
- **THEN** it names the component, version, revision, branch, index, store and the revisions the notes were rendered from, and nothing the store or git holds besides

#### Scenario: Nothing kept, and an entry that cannot be read

- **WHEN** status is asked with no record, and then with an entry that does not parse
- **THEN** the first is absent naming the directory, and the second unreadable naming the file

### Requirement: Apply over the fakes

A core group, apply, SHALL run the core's apply over the fakes, one
scenario per requirement of `installation-apply`: the head's move
checked, its signer, where it moves from, a bound channel's history
and its claims, before the target is asked anything; each check that
fails; an empty channel; an unbound profile; an installation already at
the head. They SHALL cite 9, 31, 35, 37, 40, 42, 88, 90 and 136 as each
exercises them (`a-reconciler-verifies-before-every-apply`; rules
core.29, core.33).

#### Scenario: The head applied after its claims are judged

- **WHEN** an installation follows `beta`, whose head was signed by one of `beta`'s promoters asking `ci` for a publish, moves from where its predecessor moved to, and names an index carrying every claim each version requires and every claim the policy for `beta` requires, and the fake target runs another digest
- **THEN** the fake target records one apply of that index and version, after the claims were read, the answer names them, and no chain is appended to

#### Scenario: A wanting claim stops the apply

- **WHEN** the policy for the channel requires a claim the head's index lacks, and in another world the head's index lacks a claim each version requires
- **THEN** each apply is refused naming that claim, and the fake target records no apply

#### Scenario: S9, a stolen build key's move stops the apply

- **WHEN** the head of `beta`'s chain is a promotion asking `ci` signed by `box`, a build host's key the policy lets claim provenance alone
- **THEN** the apply is refused naming `box` and `beta`'s promoters, the fake target is asked nothing, and the fake keeper records a refusal of the act `apply`

#### Scenario: A head that moves from elsewhere stops the apply

- **WHEN** the head of `beta`'s chain names an index it moves from other than the one its predecessor moved to
- **THEN** the apply is refused naming the index the head should move from and the one it names, the fake target is asked nothing, and the fake keeper records a refusal of the act `apply`

#### Scenario: A head its bound channel never held stops the apply

- **WHEN** an installation follows `stable`, bound to `beta`, and the head of `stable`'s chain, signed by a signer its kind names and moving from where its predecessor moved to, moves it to an index no promotion in `beta`'s chain moved to
- **THEN** the apply is refused naming `stable` and `beta`, the fake target is asked nothing, and the fake keeper records a refusal of the act `apply`

### Requirement: The register after the Nix cache target

When this unit's scenarios are in, 42, 45, 119 and 136 SHALL be cited and
in no register entry. The entries that named the first target SHALL name
the unit or phase that will cite them: 41 and 97 the clan push profile of
bolt 6; 44 and 126 phase 2; 98, and the parts of 132 and 134 that show
installations, phase 2's installations in status; each with its reason
(rule core.33, section 12).

#### Scenario: The register after this unit

- **WHEN** the coverage check runs after this unit's last commit
- **THEN** 42, 45, 119 and 136 are cited and not registered, 41 and 97 are pending with the clan push profile, and 44, 98, 126 and the parts of 132 and 134 are pending with phase 2, and the check passes

### Requirement: Reports over the fakes

A core group, `after`, SHALL hold the report scenarios over the fakes.
In the first, an apply converges and the fake target reports the index
applied, and one report claim about it, signed by the host's signer,
is attached beside it. In the second, the report is unread and no
claim is signed. In the third, an installation's newest report is read
across two versions of its channel. Each scenario SHALL cite 43 and 91,
and the first SHALL also cite 11 (rule core.33).

#### Scenario: The report group passes over the fakes

- **WHEN** `moon run conformance:test` runs the `after` group over the fakes
- **THEN** the three report scenarios pass, each citing its clauses

### Requirement: S16 over the fakes

The `after` group SHALL play S16 over the fakes, with `first` a manual
installation on `stable` whose `approvers` name `desk`, and `second`
after `first`. An asking by `desk` moves `first`'s channel and not
`second`'s; `first` is applied and reports, moving no channel, and
`timber follow` with no version moves `second`'s channel; `first` is
moved back, applied and reports, and `timber follow` moves `second`'s
channel back. It SHALL cite 37, 41, 43, 83, 91 and 97.

#### Scenario: S16 passes over the fakes

- **WHEN** the `after` group runs over the fakes
- **THEN** S16 passes, `second`'s chain holding two moves, each after a report of `first`, each signed by one of `second`'s promoters, naming its asker `ci` and its cause the reports by their digests

#### Scenario: An apply moves no channel

- **WHEN** `first` is applied and reports, and no `timber follow` is run
- **THEN** `second`'s chain and every other chain are as they were

#### Scenario: The policy's move on reports run again

- **WHEN** `timber follow` with no version runs again after it moved `second`, with no new report of `first`
- **THEN** it appends nothing, and `second`'s chain is as it was

### Requirement: S11 over the fakes

The status group SHALL play S11 over the fakes, citing 56, 57, 98 and
132: the overview names each installation with what it should run, what
it runs and whether they differ, and the row made from it carries the
part's four counts. The surfaces group SHALL hold the command line and
the served page to the core's answer with installations in it, value for
value but for the moment asked (56, 57, rule core.31).

#### Scenario: S11

- **WHEN** a world declares two installations, one running what it should and one behind, and status is asked of the core, through the command line with `--json`, and through the page's JSON
- **THEN** the three answers are equal but for the moment asked, each naming both installations with what each should run and runs and whether they differ, and the row's counts are one running what it should and one behind

### Requirement: The register after installations in status

98 SHALL leave the register, and the parts of 132 and 134 that show
installations SHALL leave its parts, in the commit whose scenarios first
cite them, and no entry SHALL name `phase 2 · installations in status`
after this change (rule core.33, ADR 0012).

#### Scenario: The coverage check after this change

- **WHEN** `moon run conformance:coverage` runs
- **THEN** 98 is cited and appears in no register entry, the register names no part of 132 or 134, and no entry names installations in status

### Requirement: Status's channels over the fakes, beside the installations

The status group SHALL hold status's channels to 31, 36, 58 to 61, 63,
101 and 131 over the fakes, below its marker, each scenario asking the
landing, the policy and the keeper, the store only for an installation's
reports, and writing nothing but the host's copy: every channel at its
version or empty; S10 for the channels; one chain unreadable and one
forked beside a channel shown; and S12 for the channels.

#### Scenario: Every channel at its version or empty

- **WHEN** the fake policy declares `beta` and `stable` of the world's component and no installation, and the fake keeper holds two promotions of `stable`
- **THEN** status names `beta` empty and `stable` at its head's version with both promotions newest first, and the store, signer and targets record no call

#### Scenario: S10 for status

- **WHEN** the fake store faults every operation, the fake keeper is made unreachable after one answer, and status is asked
- **THEN** each channel is shown as last read with its time and the keeper's words, no part is refused, and the store records no write

#### Scenario: One channel's answer beside another's

- **WHEN** the fake keeper's chain is faulted unreadable once with the words `connection reset` and another channel is forked
- **THEN** the first channel asked is unreadable carrying `connection reset`, the forked one refused naming both claims, and every other channel shown

#### Scenario: S12 for the channels

- **WHEN** status is asked, the host's record is deleted, and status is asked again
- **THEN** the channels' part of both answers is equal, and after a rebuild so is the record's

### Requirement: The keeper's group holds the records

The keeper's group SHALL hold a keeper to its records: a publish, a
report, a refusal and a policy each answered held and read back as
given, a record given twice held once, a policy held once only where
the newest declares the same, the publishes of one component answered
apart from another's, and an installation's reports answered with their
indexes and envelopes as signed.

#### Scenario: A report recorded and read back

- **WHEN** a report of `srv` is recorded, then recorded again, and the reports of `srv` are asked
- **THEN** one report is answered, with its index and its envelope byte for byte

#### Scenario: Publishes of two components

- **WHEN** a publish of `lib` and one of `web` are recorded, and the publishes of `web` are asked
- **THEN** the publish of `web` is answered alone

#### Scenario: A policy recorded and read back

- **WHEN** a policy declaring `srv` of `lib`, following `beta` and applied by `{ kind = "timber/apply" }`, is recorded, then recorded again for a later revision, and the policies are asked
- **THEN** one policy is answered, naming the first revision, `srv`, `beta` and `{ "kind": "timber/apply" }` as given

#### Scenario: A policy back as it was

- **WHEN** a policy A is recorded, then a policy B whose channel `eu` comes after `us`, then A again
- **THEN** the policies answer A, B and A, in that order

#### Scenario: A first policy that declares nothing

- **WHEN** a keeper holding no policy records one declaring no installation and no channel
- **THEN** the record answers held, and the policies are absent

#### Scenario: A policy recorded as last read

- **WHEN** a policy is recorded and read back, the keeper is made unreachable, and the same policy is recorded again
- **THEN** the record answers held, and the keeper holds the policy twice once it is read again

### Requirement: The one judgment over the fakes

The checks' group, `check`, SHALL hold over the fakes, below its marker,
the one judgment that `timber follow`, `timber promote` and apply each
call: the policy read at the landed head (107); the claims, the landing
and the policy alone (29); a version counted or refused whole (28);
each artifact judged by its making against the claims each version
requires, then the channel's (28, 134); and a rebuild counted, never
made (30).

#### Scenario: The policy at the landed head

- **WHEN** a version is published, the branch then lands a policy whose claims each version requires add a review the version lacks, and a move of `beta` to the version is checked
- **THEN** it is refused naming the review and the later revision as the one it read, and every ask of the fake policy after the publish is at that revision

#### Scenario: Judged by the claims, the landing and the policy alone

- **WHEN** a move of `beta` to a version is checked
- **THEN** the fake store is asked for the index and the claims on each digest and never for an artifact's bytes, and no seam but the landing, the policy, the store and the signer is asked

#### Scenario: One artifact wanting refuses the version

- **WHEN** a version names two artifacts, the second lacking a claim each version requires, and a move to it is checked
- **THEN** it is refused naming the second artifact and that claim, and nothing is signed, appended or attached

#### Scenario: The claims each version requires come before the channel's

- **WHEN** a version lacks one claim each version requires and one the policy for `beta` requires, and a move of `beta` to it is checked, then checked again once the first claim is attached
- **THEN** the first check is refused naming the claim each version requires, and the second naming the claim `beta` requires

#### Scenario: Each artifact by its making

- **WHEN** the claims each version requires ask the landing's verdict of built artifacts alone and the publisher's provenance of every artifact, a version's notes carry that provenance and no verdict, and a move to the version is checked, then checked again over a store that answers no claim of the notes' provenance
- **THEN** the first check counts the version, and the second is refused naming the notes and the publisher's provenance

#### Scenario: An independent rebuild

- **WHEN** the policy for `beta` requires a rebuild by a signer other than the offering one, and a move of `beta` is checked with the offering host's rebuild attached, then again once a second signer's matching rebuild is attached
- **THEN** the first check is refused naming the rebuild, the second counts the version, and no check made a rebuild

#### Scenario: One judgment for three callers

- **WHEN** a version lacks one claim the policy for `beta` requires, `beta` is moved to it by `timber follow` and by `timber promote`, and an installation on `beta` is applied with its chain's head naming the version
- **THEN** each is refused naming the same artifact and the same claim, and nothing is signed, appended or applied

### Requirement: The publish group holds the policy a landing declares

The publish group SHALL hold publish, over the fakes and below its
marker, citing 57, 58, 61, 65, 131 and 136, to recording the policy the
landed revision declares before any component is published, held once
where the newest declares the same, and to answering it apart: a
policy that cannot be read or recorded stops no component, and a
revision not landed records none.

#### Scenario: A landing's policy recorded

- **WHEN** a world's policy declares `srv` following `beta` and applied by `{ ci = "github-actions" }`, and the landed revision is published
- **THEN** the fake keeper records the policy before the version's publish, naming the revision, `srv`, `beta` and what runs its apply, and the publish's answer names that policy

#### Scenario: A landing that touched no component

- **WHEN** a revision that touched no component since its last release is published, and its policy declares an installation
- **THEN** the answer names every component unchanged and the policy, and the fake keeper holds the policy

#### Scenario: A policy that cannot be read

- **WHEN** the fake policy answers the installations unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake keeper holds no policy

#### Scenario: A policy the keeper cannot hold

- **WHEN** the fake keeper's record of a policy is scripted unreadable with the words `disk full`, and the landed revision is published
- **THEN** the version is published and its publish recorded, and the publish's policy answers unreadable with `disk full`

#### Scenario: A revision not landed records no policy

- **WHEN** a revision the branch has not landed is published
- **THEN** the fake policy is asked nothing, and the fake keeper records the publish's refusal and no policy

## REMOVED Requirements

### Requirement: A target's contract

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The target's group holds a target to its contract for an installation".

### Requirement: The policy's environments

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The policy's installations".

### Requirement: Environments in status over the fakes

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "Installations in status over the fakes".

### Requirement: Apply over the fakes whatever runs it

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "Apply over the fakes whatever runs an installation's apply".

## ADDED Requirements

### Requirement: The target's group holds a target to its contract for an installation

The target's group SHALL hold a target to 88 to 91, to 45 and 119, and
to the parts of 31, 40 and 43 a target keeps: what an installation should
run is its channel's head as the core hands it, an empty channel is an
answer, what it runs is reported by digest with when it last converged
where the target holds a marker and is unread with the reason where it
holds none, and a target reads no setting but its own.

#### Scenario: What an installation should run

- **WHEN** desired is asked of one installation with a head that names a digest, and of another with a head that answers the channel empty
- **THEN** the first answers that digest and the second answers empty, not an error

#### Scenario: An installation that cannot be read

- **WHEN** what an installation runs cannot be read
- **THEN** the answer is unreadable with the reason, never a digest

#### Scenario: Converged and reported

- **WHEN** a verified version is applied to an installation whose target holds a marker
- **THEN** the installation's current digest and its report name that version's digest and when it converged

#### Scenario: Applied where no marker is held

- **WHEN** a verified version is applied to an installation whose target holds no marker
- **THEN** current and report each answer unreadable with the reason, and neither names the digest applied

#### Scenario: A table with a key the target does not read

- **WHEN** desired, current and apply are asked of an installation whose settings hold a key the target does not read
- **THEN** each answers unreadable naming that key, and nothing is applied

### Requirement: The policy's installations

The policy's group SHALL hold a policy to 136, its rig declaring at a
landed revision a waiting installation and one that moves on its own,
each with a target's profile and settings, the one that moves on its own
applied by a kind and the waiting one naming nothing that runs its
apply; its scenarios SHALL cite 136, and 136 SHALL leave the register in
the commit whose scenario first cites it (rule core.33).

#### Scenario: Installations declared

- **WHEN** the rig declares `cache`, following `beta` with a target and applied by the kind `timber/apply`, and `prod`, manual and following `stable` and approved by one signer, naming nothing that runs its apply, at a landed revision
- **THEN** installations answers both, `prod` following the channel made for it and waiting on that signer, each with its target and what runs its apply as declared

#### Scenario: None declared

- **WHEN** installations is asked at a revision that declares none
- **THEN** it answers an empty list, not absent

### Requirement: Installations in status over the fakes

The status group SHALL hold status's installations to 43, 58 to 61, 63,
91, 98, 132 and 134 over the fakes, with reports made by the fakes'
apply and no target asked: running what it should, behind with the
notes between, moved back, waiting, after another, no counted report,
an uncounted signer, S10 and S12 for the installations, a chain as last
read, and the four counts of the part and the row.

#### Scenario: Behind, with the notes between

- **WHEN** a world publishes three versions, `stable` is promoted to the third, and the fake apply reported `srv` running the first
- **THEN** status names `srv` behind, running the first, should run the third, with the second's and the third's notes, and the fake target records no call

#### Scenario: S10 for the installations

- **WHEN** status is asked, the fake store is then faulted unreadable on every operation, and status is asked again
- **THEN** each installation is shown as the first answer showed it, its reports read as last fetched at the first's moment with the store's words, and no part is refused

#### Scenario: S12 for the installations

- **WHEN** status is asked, the reports' copy is deleted, and status is asked again
- **THEN** the installations' part of both answers is equal

#### Scenario: No counted report

- **WHEN** a world declares `srv` and no apply has reported it
- **THEN** `srv` is unread saying no counted report names it, and is counted among those that cannot be read

### Requirement: Apply over the fakes whatever runs an installation's apply

The apply group SHALL hold a scenario that applies an installation
applied by the CI service `github-actions` as the group applies one
naming nothing that runs its apply, citing 88 and 136
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: An installation applied by CI, applied over the fakes

- **WHEN** the group's `cache` is applied by the CI service `github-actions`, its channel's head carries every claim its policy requires, and the fake target runs another digest
- **THEN** the fake target records the same calls and one apply of the head's index, as for `cache` naming nothing, and the answer names them
