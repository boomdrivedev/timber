## RENAMED Requirements

- FROM: `### Requirement: The keeper records a publish, a report and a refusal`
- TO: `### Requirement: The drive store records a publish, a report and a refusal`

- FROM: `### Requirement: The keeper answers the publishes it holds`
- TO: `### Requirement: The drive store answers the publishes it holds`

- FROM: `### Requirement: The keeper answers the refusals it holds`
- TO: `### Requirement: The drive store answers the refusals it holds`

- FROM: `### Requirement: The keeper answers its sync`
- TO: `### Requirement: The drive store answers its sync`

- FROM: `### Requirement: The keeper records the policy a landing declares`
- TO: `### Requirement: The drive store records the policy a landing declares`

- FROM: `### Requirement: The keeper records a publish with its link whole`
- TO: `### Requirement: The drive store records a publish with its link whole`

- FROM: `### Requirement: The keeper answers an installation's reports`
- TO: `### Requirement: The drive store answers an installation's reports`

- FROM: `### Requirement: The keeper records each installation's address with its policy`
- TO: `### Requirement: The drive store records each installation's address with its policy`

- FROM: `### Requirement: The keeper records each channel's gate with its policy`
- TO: `### Requirement: The drive store records each channel's gate with its policy`

- FROM: `### Requirement: The keeper records and answers signed policies`
- TO: `### Requirement: The drive store records and answers signed policies`

## REMOVED Requirements

### Requirement: The keeper's contract

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

### Requirement: The keeper says how it reads its store

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

### Requirement: The keeper answers the policies it holds

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

## MODIFIED Requirements

### Requirement: One interface per seam
Each seam of Part B SHALL be exactly one interface holding that seam's
operations and no other: the store (66 to 72, 138, 145), the build (74,
75, 139), the landing (77, 78), the signer (79, 80,
`a-listed-signer-that-cannot-be-read-is-unreadable`), the policy (82,
131, 136, 145, `the-policy-seam-answers-the-repositorys-declarations`),
a projection (84 to 86, 137, 140), a target (88 to 91) and the drive store
(120, 121). A profile implements one interface and nothing of the core
(core.2).

#### Scenario: Each seam's operations
- **WHEN** a reader lists the operations of each seam's interface
- **THEN** the store has put-bytes, put-artifact, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report and left; the landing has landed and verdicts-of; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept and declarations; a projection has pack, render, serve, pinned, requires and satisfying; a target has desired, current, apply and report; the drive store has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile

### Requirement: The promotion claim's body

A promotion claim's body SHALL be one type defined with the drive store,
readable by a program and read back the same (57): the channel, the
component, the version and index it moves to and from or none, the
predecessor's digest or none, who asked but for a person's move, whose
member its signature names, the asker's kind, the policy's revision and
the claims that satisfied it, and when, in seconds since the Unix epoch
(33, 39, 105).

#### Scenario: A promotion's body read back

- **WHEN** a promotion claim is made with a body and its envelope is read back
- **THEN** the body read is the body made, value for value, and an acceptance claim's envelope reads as no promotion

#### Scenario: A person's move names no asker

- **WHEN** a promotion's body names the asker's kind `person` and no one who asked, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming no one who asked

#### Scenario: A body that names who asked, written before

- **WHEN** a promotion's body made before this change names `desk` as who asked and the asker's kind `person`
- **THEN** it reads naming `desk`, and written again it gives the same form

### Requirement: A channel's name in the store

A channel's name in the store SHALL be `channel/` and the channel as it
is spelled: `channel/<channel>` where the repository declares no
component, and `channel/<component>/<channel>` where it declares
components; the same for the core and every profile of the drive store that walks
from it, and never the name of a version or a cache entry (3, 125,
C.14).

#### Scenario: Stable's name

- **WHEN** the store name of the channel `stable` of a repository that declares no component is asked
- **THEN** it is `channel/stable`

#### Scenario: A component's stable

- **WHEN** the store name of the channel `stable` of the component `lib` is asked
- **THEN** it is `channel/lib/stable`

### Requirement: The binding answers the roots

The binding the core is handed SHALL carry the roots: the repository its
store is bound for, or none where the store places no name by
repository, and, asked for a root the repository left, the store and
the drive store bound for it (92, C.1). A binding that moves no repository
SHALL answer no root and bind no root left.

#### Scenario: No roots

- **WHEN** a binding with no roots is asked its root and a root left
- **THEN** it answers no root, and the root left absent

### Requirement: The drive store records a publish, a report and a refusal

The drive store SHALL record a publish, a report or a refusal it is given,
answering it held. A record whose like the drive store holds already SHALL be
answered held and written once: a publish by its component and version,
a report by its envelope's digest. Where the store cannot take it, the
record SHALL be unreadable with the store's words.

#### Scenario: A publish recorded twice

- **WHEN** the same publish of `0.2.0` of `lib` is recorded twice
- **THEN** both answer held, and the drive store answers one publish of `0.2.0`

### Requirement: The drive store answers the publishes it holds

The drive store SHALL answer the publishes of the repository it holds, of
one component or of every one, in the order they were recorded, each as
it was recorded, absent where it holds none, and unreadable naming a
record that cannot be read, never as absent.

#### Scenario: Two components' publishes

- **WHEN** `0.1.0` of `lib` and `1.0.0` of `web` are recorded, and the publishes of `lib` are asked
- **THEN** the drive store answers `0.1.0` of `lib` alone

### Requirement: The drive store answers the refusals it holds

The drive store SHALL answer every refusal it holds of the repository, in the
order they were recorded, each as it was recorded, absent where it holds
none, and unreadable naming a record that cannot be read, never as
absent.

#### Scenario: A refusal read back

- **WHEN** a refusal of the act `promote` naming `stable`, the branch `main` and an index is recorded, and the refusals are asked
- **THEN** the drive store answers that refusal as it was recorded

### Requirement: The drive store answers its sync

The drive store SHALL answer the sync of the store it keeps: none where the
store has no backend, else whether it is connected, how many events
wait to go, its last error with its time, and the cloud's refusal of a
push naming the event and the reason. Answering it SHALL reach no
remote.

#### Scenario: A store with no backend

- **WHEN** the sync of the store of `local` is asked
- **THEN** the drive store answers that it has no backend

### Requirement: The drive store records the policy a landing declares

The drive store SHALL record a policy it is given, answering it held: the
branch and the landed revision that declare it, each installation with
its component, the channel it follows and what runs its apply or none,
and each channel in force with its component, the channel it is bound
to or none and the installations it comes after, in the order the policy
answers them (65, 131, 136). Where the store cannot take it, the record
SHALL be unreadable with the store's words.

#### Scenario: A policy recorded and read back

- **WHEN** a policy of revision `4f2a9c1` on `main` declaring `srv` of `lib`, following `beta` and applied by `{ kind = "timber/apply" }`, and the channel `beta` of `lib` bound to none, is recorded, and the policies are asked
- **THEN** the record answers held, and the drive store answers that policy as it was given

#### Scenario: A record the store cannot take

- **WHEN** the store answers a policy's record unreadable with the words `disk full`
- **THEN** the record is unreadable with `disk full`, and the drive store holds no policy

### Requirement: A policy is held once where the newest declares the same

The drive store SHALL write a policy only where the repository's newest
policy it holds declares other installations or channels, holding none
counting as a policy that declares neither; otherwise it SHALL answer it
held and write nothing. It SHALL compare only while it reads its store
from the source, and write the policy whatever it holds otherwise
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: One policy declared by two landings

- **WHEN** one policy is recorded for revision `4f2a9c1` and then for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers one policy, naming `4f2a9c1`

#### Scenario: A policy back as it was

- **WHEN** a policy A is recorded, then a policy B that declares another installation, then A again
- **THEN** the drive store answers three policies, A, B and A, in that order

#### Scenario: A first policy that declares nothing

- **WHEN** the drive store holds no policy and a policy declaring no installation and no channel is recorded
- **THEN** it answers held, and the policies are absent

#### Scenario: A policy recorded as last read

- **WHEN** a policy is recorded and read back, the drive store's source then cannot be reached, and the same policy is recorded again
- **THEN** the record answers held, and the drive store holds the policy twice

### Requirement: The drive store records a publish with its link whole

The drive store SHALL record a publish with its link, the link's envelope as
signed, and SHALL answer it back byte for byte, its digest the digest of
the envelope as recorded; a publish recorded with no link SHALL be
answered with none. A record of a publish whose link reads under
another digest than the one held SHALL be unreadable naming both, never
answered (`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: A publish recorded with its link

- **WHEN** a publish of `0.2.0` of `lib` is recorded with its link, and the publishes are asked
- **THEN** the drive store answers that publish with its link, byte for byte the envelope recorded

#### Scenario: A publish recorded with no link

- **WHEN** a publish of `0.1.0` of `lib` is recorded with no link, and the publishes are asked
- **THEN** the drive store answers that publish with no link

#### Scenario: A publish recorded twice, the second with another link

- **WHEN** a publish of `0.2.0` of `lib` is recorded with one link, and then with another
- **THEN** both answer held, and the drive store answers one publish of `0.2.0`, with the first link

### Requirement: The core is handed one binding, and finds each installation's target in it

The core SHALL be handed the seams as one binding holding exactly one
store, one build, one landing, one policy, one drive store and one maker of
targets from definitions, the signers bound for the host, and any
number of projections by ecosystem and targets by the adapter each is
bound as (92), and SHALL reach no seam except through it (core.2). An
installation SHALL name its target's adapter, and the core SHALL find
that target by it.

#### Scenario: A binding with two projections

- **WHEN** a binding is made with two projections and one target
- **THEN** each projection is found by its ecosystem and the target by its profile, and the binding holds one store, one landing and one drive store

#### Scenario: Two installations of one profile

- **WHEN** two installations of two components both name the profile `nix_cache`, each with settings of its own
- **THEN** both reach the one target bound for `nix_cache`, each handed its own settings

### Requirement: The drive store answers an installation's reports

The drive store SHALL answer every report it holds of one installation and
its component, each with the index it is about and its envelope as
signed, uncounted, in the order they were recorded, and say how they
were read as a chain does.

#### Scenario: Two reports of one installation

- **WHEN** reports of `srv` on `0.3.0` and on `0.4.0` are recorded
- **THEN** the reports of `srv` answer both, each with its index and envelope

### Requirement: The drive store records each installation's address with its policy

The drive store SHALL record, with each installation of a policy it is given,
the installation's address, or none, and SHALL answer the policies it
holds with each installation's address as recorded
(`an-installations-address-is-declared-in-its-policy`, 65, 136). A
policy recorded with no address, as one recorded before addresses,
SHALL answer each of its installations with none.

#### Scenario: A policy with an address recorded and read back

- **WHEN** a policy of revision `4f2a9c1` on `main` declaring `staging` of `web`, following `beta` at `https://staging.acme.example`, and `prod` of `web` with no address, is recorded, and the policies are asked
- **THEN** the record answers held, and the drive store answers that policy as it was given, `staging` at `https://staging.acme.example` and `prod` with no address

### Requirement: A policy that moves an installation's address is another policy

The drive store SHALL count an installation's address in what a policy
declares, so a policy that differs from the repository's newest only in
an installation's address SHALL be written, and one whose addresses are
all the same as the newest's SHALL be answered held and written once
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: An address moved by a later landing

- **WHEN** a policy declaring `staging` at `https://staging.acme.example` is recorded for revision `4f2a9c1`, and the same policy with `staging` at `https://stage.acme.example` for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers two policies, the first naming `4f2a9c1` and `https://staging.acme.example`, the second `7b0e3d9` and `https://stage.acme.example`

#### Scenario: An address given where there was none

- **WHEN** a policy declaring `prod` with no address is recorded, and then the same policy with `prod` at `https://acme.example`
- **THEN** the drive store answers two policies, `prod` with no address and then `prod` at `https://acme.example`

#### Scenario: The same address declared by two landings

- **WHEN** a policy declaring `staging` at `https://staging.acme.example` is recorded for revision `4f2a9c1` and then for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers one policy, naming `4f2a9c1`

### Requirement: The drive store records each channel's gate with its policy

The drive store SHALL record, with each channel of a policy it is given, the
channel's promotion policy, the claims a move into it requires and the
member ids of the approvers it names, and SHALL answer the policies it
holds with each channel's gate as recorded
(`a-stores-gate-records-use-the-gates-words`, 65, 136). A policy
recorded before the gate's words SHALL answer each of its channels with
no promotion policy, no claim and no approver.

#### Scenario: A policy's gates recorded and read back

- **WHEN** a policy of revision `4f2a9c1` on `main` declaring `beta` of `lib`, auto and requiring a verdict of `test` from `landing`, and `stable` of `lib`, manual, bound to `beta`, requiring that verdict and naming the approver `mbr_7Q2`, is recorded, and the policies are asked
- **THEN** the record answers held, and the drive store answers that policy as it was given, each channel with its promotion policy, its claims in order and its approvers

#### Scenario: A declared policy's JSON

- **WHEN** a declared policy whose `stable` is manual, requires a verdict of `test` from `landing` and names the approver `mbr_7Q2` is written as JSON and read back
- **THEN** `stable` holds `"policy": "manual"`, `"require"` with that verdict's kind, check and signers, and `"approvers": ["mbr_7Q2"]`, and reads back the same

#### Scenario: A channel recorded with no gate

- **WHEN** a declared policy's JSON whose channel holds no `policy`, `require` or `approvers` is read
- **THEN** the channel reads as having no promotion policy, no claim and no approver

### Requirement: A policy that changes a channel's gate is another policy

The drive store SHALL count each channel's gate in what a policy declares, so
a policy that differs from the repository's newest only in a channel's
promotion policy, its claims or its approvers SHALL be written, and one
whose gates are the newest's SHALL be answered held and written once
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: stable made auto by a later landing

- **WHEN** a policy whose `stable` is manual is recorded for revision `4f2a9c1`, and the same policy with `stable` auto for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers two policies, the first naming `4f2a9c1` and `stable` manual, the second `7b0e3d9` and `stable` auto

#### Scenario: An approver added

- **WHEN** a policy whose `stable` names the approver `mbr_7Q2` is recorded, and then the same policy whose `stable` names `mbr_7Q2` and `mbr_9K4`
- **THEN** the drive store answers two policies, the second naming both approvers

#### Scenario: A policy recorded before the gate's words

- **WHEN** the drive store holds a policy recorded before the gate's words, and the same installations and channels are recorded with their gates
- **THEN** the record answers held, and the drive store answers two policies, the second with each channel's gate

#### Scenario: The same gates declared by two landings

- **WHEN** a policy whose `stable` is manual with the approver `mbr_7Q2` is recorded for revision `4f2a9c1` and then for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers one policy, naming `4f2a9c1`

### Requirement: The drive store records and answers signed policies

The drive store SHALL record a signed policy it is given, with its branch, its
revision, the policy digest and its envelope as made, and SHALL answer it
held. It SHALL hold a signed policy once by its envelope's digest. It
SHALL answer the signed policies it holds in the order recorded, and how
they were read, as it answers a chain: absent only where the source holds
none, and as last read where the source does not answer.

#### Scenario: A signed policy recorded twice

- **WHEN** the same signed policy is recorded twice, and the signed policies are asked
- **THEN** both records answer held, and one signed policy is answered, its envelope byte for byte

#### Scenario: Signed policies read as last read

- **WHEN** the drive store's source cannot be reached after the host read two signed policies from it
- **THEN** the answer is the two signed policies, the time of that read and the source's words

## ADDED Requirements

### Requirement: The drive store's contract

The drive store SHALL answer append, given a channel with its component, a
promotion claim and the digest of the promotion it names as its
predecessor, with the claim held at the head of that channel's chain,
or refused naming the claim at the head and the promotion it was given
(120); and chain, given a
channel with its component, with every promotion claim of it in order
from the first, or absent when none is held (121). Two components'
channels of one name SHALL be two chains (125).

#### Scenario: An append whose predecessor is not the head

- **WHEN** append is given a predecessor that is not the head of the channel's chain
- **THEN** it is refused naming the claim at the head and the digest of the promotion it was given, and the chain is unchanged

#### Scenario: A chain read as last read

- **WHEN** the source holding a chain the host has read cannot be reached, and the chain is asked
- **THEN** the answer is the claims as last read, the time of that read and the source's words, and an append is unreadable

#### Scenario: An empty chain read as last read

- **WHEN** the host last read a channel's chain holding no claim, and the source holding it then cannot be reached
- **THEN** the answer is a chain of no claims, the time of that read and the source's words, and not absent

#### Scenario: Two components' chains of one name

- **WHEN** a promotion is appended to `beta` of `lib` and the chain of `beta` of `web` is asked
- **THEN** the chain of `beta` of `web` is absent

#### Scenario: The drive store's one profile

- **WHEN** a host is bound with no bindings file and with one that names every table
- **THEN** the drive store is timber's store for the command's drive in both, and no git ref or store attachment holds a chain

### Requirement: The drive store says how it reads its store

The drive store SHALL answer how it reads its store now, reaching no remote:
from the source; or as last read, with the moment it last read from the
source and the source's words; and unreadable with those words where it
never read from the source.

#### Scenario: A drive store whose source cannot be reached

- **WHEN** the drive store read its store from the source at a moment, and the source then cannot be reached
- **THEN** its read answers as last read at that moment with the source's words

#### Scenario: A drive store never read from its source

- **WHEN** the drive store never read its store from the source, and the source cannot be reached
- **THEN** its read, its publishes and its refusals answer unreadable with the source's words

### Requirement: The drive store answers the policies it holds

The drive store SHALL answer every policy it holds of the repository, under
the root it is bound for, in the order recorded, each as recorded;
absent where it holds none, and unreadable naming a record that cannot
be read, never absent. Where it never read its store from the source and
cannot reach it, the policies SHALL be unreadable with the source's
words.

#### Scenario: Two repositories in one drive store

- **WHEN** `acme/app` and `acme/site` each record a policy in one drive's store, and `acme/app`'s drive store is asked its policies
- **THEN** it answers `acme/app`'s policy alone

#### Scenario: A drive store never read from its source

- **WHEN** the drive store never read its store from the source, and the source cannot be reached
- **THEN** its policies answer unreadable with the source's words
