## RENAMED Requirements

- FROM: `### Requirement: A bound channel names the environments it comes after`
- TO: `### Requirement: A bound channel names the installations it comes after`

- FROM: `### Requirement: What runs an environment's apply, written and read back`
- TO: `### Requirement: What runs an installation's apply, written and read back`

## MODIFIED Requirements

### Requirement: One interface per seam
Each seam of Part B SHALL be exactly one interface holding that seam's
operations and no other: the store (66 to 72, 138, 145), the build (74,
75, 139), the landing (77, 78), the signer (79, 80,
`a-listed-signer-that-cannot-be-read-is-unreadable`), the policy (82,
131, 136, 145, `the-policy-seam-answers-the-repositorys-declarations`),
a projection (84 to 86, 137, 140), a target (88 to 91) and the keeper
(120, 121). A profile implements one interface and nothing of the core
(core.2).

#### Scenario: Each seam's operations
- **WHEN** a reader lists the operations of each seam's interface
- **THEN** the store has put-bytes, put-artifact, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report and left; the landing has landed and verdicts-of; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept and declarations; a projection has pack, render, serve, pinned, requires and satisfying; a target has desired, current, apply and report; the keeper has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile

### Requirement: A bound channel names the installations it comes after

The channels answer SHALL carry, for a bound channel an installation's
`after` makes, the installations it comes after, each by its name within
the channel's component (125, 131, C.10). A bound channel that no
`after` makes SHALL carry none. Its machine-readable form SHALL read a
bound channel written with no installations as coming after none, and
SHALL write such a channel as it wrote it before (57).

#### Scenario: second after first

- **WHEN** the channels answer lists `second`, bound to `first`, made by `second`'s `after = ["first"]`
- **THEN** `second` names `first` as the one installation it comes after

#### Scenario: A bound channel written before

- **WHEN** a channels answer whose bound channel names no installations is read
- **THEN** the channel reads as bound and coming after none, and writes back the same

### Requirement: A report is a kind of claim

A report SHALL be a claim kind a signer may be listed for, beside
provenance, verdict, test, review, rebuild and promotion (116, C.12). A
claim the policy requires of kind report SHALL name the installation it
is a report of, as a verdict names its check. It SHALL be asked of
every artifact, and a report on the version's index SHALL satisfy it
(7, 134).

#### Scenario: A report requirement written and read back

- **WHEN** a requirement of a report of `first` by the signers `deployer` is written in its machine-readable form and read back
- **THEN** it is the same value, of kind report, naming `first`, asked of every artifact

#### Scenario: A report on the index

- **WHEN** a version's index carries a report of `first` by `deployer`, and a channel's policy requires one
- **THEN** the requirement is satisfied for every artifact the index names

### Requirement: The seams define the types of policies, channels and ranges

The seams SHALL define signer, audience and the policy's requirements
(82), the channel a policy declares with how it moves (131), a given
channel held off with the line that would switch it on (C.10),
installation and channel, and a manifest's range and the requirement
that pairs an ecosystem name with one (140). A range and a requirement
SHALL carry the text as the manifest spells it, unchanged.

#### Scenario: A held given read back

- **WHEN** a given channel held off, with how it would move and the line that would switch it on, is written in its machine-readable form and read back
- **THEN** it is the same value

### Requirement: A target reports, and one that holds no marker reports nothing it applied

A target SHALL answer report with what it runs and when it last
converged (91). A target that can hold no marker of the digest it
applied SHALL answer current and report unreadable with the reason,
never a digest and never converged (119).

#### Scenario: A report after a converged apply

- **WHEN** a version is applied to an installation whose target holds a marker, and report is asked
- **THEN** it answers the digest applied and when it converged

### Requirement: A target reads its own settings alone

The installation a target is handed SHALL carry the target's own settings
as the policy answered them, and a target SHALL read no setting but its
own, answering unreadable naming a key it does not read (45, C.10).

#### Scenario: A key the target does not read

- **WHEN** a target is handed an installation whose settings hold a key it does not read, and desired is asked
- **THEN** it answers unreadable naming that key

### Requirement: What runs an installation's apply, written and read back

The installations answer's machine-readable form SHALL write what runs
an installation's apply under `applied_by`, as one key, `ci`, `kind` or
`schedule`, whose value is the name, as the policy file writes `runs`,
and SHALL write no `applied_by` for an installation that names none. It
SHALL read an installation written with no `applied_by` as naming none
(57).

#### Scenario: Written and read back

- **WHEN** an installations answer holding `production`, applied by the CI service `github-actions`, is written in its machine-readable form and read back
- **THEN** `production` is written with `applied_by` `{ "ci": "github-actions" }`, and reads back the same

#### Scenario: An answer written before

- **WHEN** an installations answer whose installations carry no `applied_by` is read
- **THEN** each installation reads as naming nothing that runs its apply, and writes back with no `applied_by`

### Requirement: The keeper records the policy a landing declares

The keeper SHALL record a policy it is given, answering it held: the
branch and the landed revision that declare it, each installation with
its component, the channel it follows and what runs its apply or none,
and each channel in force with its component, the channel it is bound
to or none and the installations it comes after, in the order the policy
answers them (65, 131, 136). Where the store cannot take it, the record
SHALL be unreadable with the store's words.

#### Scenario: A policy recorded and read back

- **WHEN** a policy of revision `4f2a9c1` on `main` declaring `srv` of `lib`, following `beta` and applied by `{ kind = "timber/apply" }`, and the channel `beta` of `lib` bound to none, is recorded, and the policies are asked
- **THEN** the record answers held, and the keeper answers that policy as it was given

#### Scenario: A record the store cannot take

- **WHEN** the store answers a policy's record unreadable with the words `disk full`
- **THEN** the record is unreadable with `disk full`, and the keeper holds no policy

### Requirement: A policy is held once where the newest declares the same

The keeper SHALL write a policy only where the repository's newest
policy it holds declares other installations or channels, holding none
counting as a policy that declares neither; otherwise it SHALL answer it
held and write nothing. It SHALL compare only while it reads its store
from the source, and write the policy whatever it holds otherwise
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: One policy declared by two landings

- **WHEN** one policy is recorded for revision `4f2a9c1` and then for revision `7b0e3d9`
- **THEN** both answer held, and the keeper answers one policy, naming `4f2a9c1`

#### Scenario: A policy back as it was

- **WHEN** a policy A is recorded, then a policy B that declares another installation, then A again
- **THEN** the keeper answers three policies, A, B and A, in that order

#### Scenario: A first policy that declares nothing

- **WHEN** the keeper holds no policy and a policy declaring no installation and no channel is recorded
- **THEN** it answers held, and the policies are absent

#### Scenario: A policy recorded as last read

- **WHEN** a policy is recorded and read back, the keeper's source then cannot be reached, and the same policy is recorded again
- **THEN** the record answers held, and the keeper holds the policy twice

## REMOVED Requirements

### Requirement: A target's contract

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "A target's contract for an installation".

### Requirement: The core is handed one binding

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The core is handed one binding, and finds each installation's target in it".

### Requirement: The policy's environments

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The policy's installations".

### Requirement: The keeper answers an environment's reports

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The keeper answers an installation's reports".

### Requirement: The policy's environments carry what runs each apply

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The policy's installations carry what runs each apply".

## ADDED Requirements

### Requirement: A target's contract for an installation

A target SHALL answer desired with the digest an installation's channel
names, or absent when the channel is empty (88), given the head the core
read from the channel's chain, which a target that is pushed to answers
and a target that pulls answers by its own reading (44, rule core.50);
current with the digest the installation runs, or unreadable with the
reason (89); and apply, given a verified version, its index, version and
tag, with the installation converged or what stopped it (22, 90).

#### Scenario: An installation that cannot be read

- **WHEN** current is asked of an installation whose state cannot be read
- **THEN** the answer is unreadable with the reason, never a digest

#### Scenario: A push target answers the head it is handed

- **WHEN** desired is asked of a target that is pushed to, with a head that answers a digest
- **THEN** it answers that digest, and with a head that answers the channel empty it answers absent

#### Scenario: A target that holds no marker

- **WHEN** a version is applied to an installation whose target can hold no marker, and current and report are asked
- **THEN** each answers unreadable with the reason, and neither names the digest applied

#### Scenario: The verified version names its tag

- **WHEN** the fake target is asked to apply a verified version made with the index `A`, the version `1.2.0` and the tag `v1.2.0`
- **THEN** it records `A`, `1.2.0` and `v1.2.0`, and the verified version round-trips through JSON with all three

### Requirement: The core is handed one binding, and finds each installation's target in it

The core SHALL be handed the seams as one binding holding exactly one
store, one build, one landing, one policy, one keeper and one maker of
targets from definitions, the signers bound for the host, and any
number of projections by ecosystem and targets by the adapter each is
bound as (92), and SHALL reach no seam except through it (core.2). An
installation SHALL name its target's adapter, and the core SHALL find
that target by it.

#### Scenario: A binding with two projections

- **WHEN** a binding is made with two projections and one target
- **THEN** each projection is found by its ecosystem and the target by its profile, and the binding holds one store, one landing and one keeper

#### Scenario: Two installations of one profile

- **WHEN** two installations of two components both name the profile `nix_cache`, each with settings of its own
- **THEN** both reach the one target bound for `nix_cache`, each handed its own settings

### Requirement: The policy's installations

The policy SHALL answer installations, given a landed revision, with
every installation declared there, ordered by component and then name,
each with the channel it follows, the one made for it where it waits or
comes after another (41, C.10), whether it waits, whom it waits on, and
its target where it names one: its adapter, its settings and the
repository's definition of it, as written (136, C.10). Where none is
declared, the answer SHALL be an empty list, never absent.

#### Scenario: A manual installation and its target

- **WHEN** the policy at a revision declares `prod` of `web`, manual, following `stable`, approved by `box`, its target naming the profile `nix_cache` with settings
- **THEN** installations answers `prod` of `web` following the channel `prod` made for it, waiting on `box`, with its target's profile `nix_cache` and those settings

#### Scenario: No installation declared

- **WHEN** the policy at a revision declares no installation
- **THEN** installations answers an empty list

#### Scenario: Written and read back

- **WHEN** an installations answer with a target's settings is written in its machine-readable form and read back
- **THEN** it is the same, the settings included

#### Scenario: A target with the repository's definition, written and read back

- **WHEN** an installations answer whose target carries the repository's definition of its adapter is written in its machine-readable form and read back
- **THEN** it is the same, the definition included, and an answer whose target carries none reads back with none

### Requirement: The keeper answers an installation's reports

The keeper SHALL answer every report it holds of one installation and
its component, each with the index it is about and its envelope as
signed, uncounted, in the order they were recorded, and say how they
were read as a chain does.

#### Scenario: Two reports of one installation

- **WHEN** reports of `srv` on `0.3.0` and on `0.4.0` are recorded
- **THEN** the reports of `srv` answer both, each with its index and envelope

### Requirement: The policy's installations carry what runs each apply

The policy's installations answer SHALL carry, for each installation, what
runs its apply as the policy writes it: a CI service, a kind or a
scheduler, each with its one name as written, or nothing where the
installation names none (`an-apply-runs-wherever-the-operator-binds-it`).
The policy SHALL carry it and act on none of it.

#### Scenario: An installation applied by a kind

- **WHEN** the policy at a revision declares `cache` of `web`, following `beta`, applied by the kind `timber/apply`
- **THEN** installations answers `cache` of `web` following `beta`, applied by the kind `timber/apply`

#### Scenario: An installation that names nothing

- **WHEN** the policy at a revision declares `prod`, which names nothing that runs its apply
- **THEN** installations answers `prod` with nothing that runs its apply
