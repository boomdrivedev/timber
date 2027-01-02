# conformance-suite Specification

## Purpose
The one conformance suite that holds every profile, the fakes among
them, to Parts A and B of the statement: scenarios that each cite the
clauses they exercise, grouped per seam and per part of the core, run
over whatever a caller binds, and reported alike for every profile (93,
core.33).

## Requirements

### Requirement: Every scenario cites the clauses it exercises

Every scenario of the suite SHALL carry the numbers of the clauses of
Parts A and B it exercises, as data the coverage check reads, and the
statement scenario it plays where it plays one. A scenario SHALL assert
what each clause it cites requires of the case it sets up; a clause it
does not assert is not cited (core.33).

#### Scenario: A scenario's citations are read

- **WHEN** the suite's scenarios are listed
- **THEN** each one names its group, its own name, the statement scenario it plays or none, and at least one clause number

#### Scenario: S1 names what it plays

- **WHEN** the publish group is listed
- **THEN** the scenario playing S1 says it plays S1 and cites, among others, 17, 19 and 20

### Requirement: A seam's group runs over any profile of that seam

A seam's group SHALL run over a rig that the caller supplies, made new
for each scenario, so that the fakes run it in the conformance crate
and a real profile runs it unchanged in its own tests. A scenario SHALL
reach the profile only through its seam's interface and the rig's setup
and observation.

#### Scenario: The store's group over the fake store

- **WHEN** the store's group runs over a rig binding the fake store
- **THEN** every scenario runs on a store of its own, and each passes

#### Scenario: One scenario's state is not another's

- **WHEN** one store scenario puts bytes and the next asks for the same digest
- **THEN** the next answers the digest not held

### Requirement: A failing profile is reported the same way, a fake included

The suite SHALL run every scenario of a group even after one fails and
SHALL report each failure naming the profile, the seam or part, the
scenario, the clauses it cites and why it failed. The report SHALL be
the same for a fake as for any profile, and a profile with any failure
fails the run (93).

#### Scenario: A store that holds bytes twice

- **WHEN** the store's group runs over a store profile, named for the test, that answers "not held already" for the same bytes put twice
- **THEN** the run fails with a report naming that profile, the store, the scenario for the same bytes put twice, clauses 1, 5 and 66, and what the store answered

#### Scenario: Every scenario is run

- **WHEN** two scenarios of a group fail
- **THEN** the report names both, and every other scenario of the group was run

### Requirement: A scenario that does not apply is named as not applicable

A scenario SHALL be not applicable to a profile only where its rig says
the profile does not do what the scenario stages, as a landing that
records no verdicts says so (C.6). The report SHALL name each such
scenario as not applicable, with the clauses it cites and the rig's
reason, and SHALL count it neither as passed nor as failed; a scenario
not applicable fails no run. A profile that cannot stage what it does
SHALL fail the scenario, never be reported not applicable.

#### Scenario: Not applicable in the report

- **WHEN** one scenario of a group of three says it does not apply to the rig and the other two pass
- **THEN** the run passes, and the report says two passed and one is not applicable, naming that scenario, its clauses and the reason

### Requirement: A source that cannot be reached is unreadable on every seam

Each seam's group SHALL hold its profile to answer unreadable, carrying
the source's own words unchanged, when the rig makes the source
unreachable, and never an empty answer, an absence or a refusal (58,
59).

#### Scenario: A landing that cannot be reached

- **WHEN** a revision is landed with no verdict staged, the rig makes the landing unreachable, and the revision's verdicts are read
- **THEN** the answer is unreadable naming the landing, with its words unchanged, and not an empty list, over every landing, one that records verdicts or not

### Requirement: The store's contract

The store's group SHALL hold a store to 66 to 73 and to the Part A
clauses its operations keep: the same bytes put twice are held once
under their own digest (1, 5); an artifact keeps the metadata that says
what it is (4); attestations are held beside their digest, all of them,
none altered (8, 10); a name moves only from where it is expected to be
(70, 71); bytes read back are the bytes put (73); and a name's versions
are listed (138).

#### Scenario: The same bytes put twice

- **WHEN** the same bytes are put twice
- **THEN** both answers name the digest of those bytes, the second says they were held already, and neither is an error

#### Scenario: An artifact read back

- **WHEN** an artifact's metadata and the digest of its bytes are put, and the artifact's digest is read
- **THEN** the store answers the same ecosystem, name, version and bytes' digest

#### Scenario: Two attestations on one digest

- **WHEN** two attestations are attached to one digest
- **THEN** claims-of answers both, each byte for byte as attached, and a digest the store does not hold is answered not held

#### Scenario: A name moved from where it is not

- **WHEN** a name is made from nothing at one digest, then moved with an expected digest it is not at
- **THEN** the move is refused naming the digest the name is at, and resolve still answers that digest

#### Scenario: A name that names nothing

- **WHEN** a name never made is resolved
- **THEN** the store answers that it names nothing, not refused and not unreadable

#### Scenario: Bytes read back

- **WHEN** bytes are put and read back by their digest
- **THEN** the bytes read have that digest, and a digest never put is answered not held

#### Scenario: A store that cannot be reached

- **WHEN** the rig makes the store unreachable and bytes are read
- **THEN** the answer is unreadable, carrying the store's own words unchanged, and never empty or not held

#### Scenario: A name's versions listed

- **WHEN** an index is put and named `artifact/eco/@acme/site@1.0.0` and `artifact/eco/@acme/site@1.1.0+b.1`, another `artifact/eco/@acme/site-cli@1.0.0`, and the versions of `eco` `@acme/site` and of a name never named are asked
- **THEN** the first answer is 1.0.0 and 1.1.0+b.1 and no other, each resolving to the index, and the second is the empty list, neither absent nor refused

### Requirement: A store's rig declares whether its names take a condition

Each rig of the store's group SHALL declare two things of its profile: whether
the store itself refuses a name's move from anywhere but the expected digest,
and how long after a move a read may still answer the former place. The group
SHALL run the refusal of a stale move where names take that condition, and in
its place the repair from the promotion chain where they take none, and SHALL
report the other as not applicable
(`a-store-profile-declares-whether-its-names-take-a-condition`).

#### Scenario: A registry

- **WHEN** the store's group runs over the registry store, whose tags take no condition
- **THEN** the refusal of a stale move is reported not applicable, and a name that a stale move took is repaired to the index at its chain's head

#### Scenario: A layout

- **WHEN** the store's group runs over the layout, which refuses a stale move inside its index's change
- **THEN** the stale move is refused naming where the name is, and the repair is reported not applicable

### Requirement: The build's contract

The build's group SHALL hold a build to 74 to 76: every output ensured
in one asking or the unmade ones named, the same revision giving the
same build identity on every host, what a checkout's run left answered
with each build identity, its tasks, its outcome and its files, or an
empty list for a checkout that ran nothing, and an output restored from
an entry another host made while the build's tool is out of reach.

#### Scenario: Outputs ensured and reported

- **WHEN** every declared output of a revision is ensured in one asking, one of them by a build that fails, and each is reported
- **THEN** each report names a build identity and the build's outcome, and each that passed names where the output's files are

#### Scenario: Outputs the build could not make

- **WHEN** two of three outputs cannot be made
- **THEN** ensure is refused naming exactly those two

#### Scenario: The same revision on a second host

- **WHEN** one revision's output is reported on the rig's host and on a second host the rig gives
- **THEN** both name the same build identity

#### Scenario: What an ensure left

- **WHEN** a revision's outputs are ensured in a checkout the rig gives and left is asked of that checkout
- **THEN** left names the build identity each report answered, with a pass

#### Scenario: A checkout that ran nothing

- **WHEN** left is asked of a checkout the rig gives in which nothing has run
- **THEN** it answers an empty list

#### Scenario: An output restored with no tool

- **WHEN** a revision's output is made on the second host the rig gives, its entry is rendered on the rig's host, the build's tool is put out of reach, and restore is asked of the output with that entry
- **THEN** the answer names that build identity, a pass and where the output's files are

#### Scenario: A tool that cannot be reached

- **WHEN** the build's tool is put out of reach and ensure is asked
- **THEN** ensure answers unreadable carrying the words the rig gives

### Requirement: The landing's contract

The landing's group SHALL hold a landing to 77 and 78, and to newest.
The rig SHALL stage a landed revision from each verdict's check, build
identity, outcome and signer, and the landing SHALL make the envelope,
never the suite (12, core.8). The rig SHALL say whether its landing
records verdicts; for one that records none (C.6), verdicts as the
landing recorded them SHALL be not applicable. The rig SHALL delete a
branch it landed on.

#### Scenario: Landed and not landed

- **WHEN** the landing is asked of a revision its branch holds and of one it does not
- **THEN** it answers yes for the first and no for the second, both as answers, neither refused

#### Scenario: Verdicts as the landing recorded them

- **WHEN** a revision is landed with a passing and a failing verdict recorded, each naming its check, build identity, outcome and signer, and its verdicts are read
- **THEN** the answer holds each recorded verdict once, carrying the four as recorded, and each verdict carries an envelope of the in-toto payload type, with a payload, whose signature names the verdict's signer

#### Scenario: A revision with no verdict

- **WHEN** a revision is landed with no verdict recorded, and its verdicts are read
- **THEN** the answer is an empty set, neither absent nor unreadable, over every landing, one that records verdicts or not

#### Scenario: A landing that records no verdicts

- **WHEN** the landing's group runs over a rig that says its landing records no verdicts
- **THEN** the report names verdicts as the landing recorded them as not applicable, with the rig's reason, every other scenario of the group runs, and the run passes when they do

#### Scenario: Each branch's newest landing

- **WHEN** the rig lands two revisions on its branch and one on a second branch, deletes the second branch, and newest is asked
- **THEN** the landing answers its branch at the second revision, and not the branch deleted, over every landing

### Requirement: The signer's contract

The signer's group SHALL hold a signer to 79 to 81: a claim signed in
the identity at hand and about one digest (7), verify naming which
named signer made an attestation, and the run it was made in where it
was made in one, or that none did, an expired identity told as
expired, and an attestation verified with no service reached where its
profile verifies under a root it is given (142).

#### Scenario: Signed and verified

- **WHEN** a claim about one digest is signed and the envelope verified against signers naming the signing identity
- **THEN** verify names that signer and the run the rig says its identity signs in, or none, and the envelope holds one signature about that one digest

#### Scenario: No identity at hand

- **WHEN** a claim is signed with no identity at hand
- **THEN** the answer is absent naming the identity, and nothing is signed

#### Scenario: An envelope changed after signing

- **WHEN** an envelope's payload is changed and the envelope verified
- **THEN** verify is refused, saying none of the named signers made it

#### Scenario: A signer the policy does not name

- **WHEN** an envelope is verified against signers that do not include the one that signed it
- **THEN** verify is refused naming the signers it checked

#### Scenario: An expired identity

- **WHEN** an envelope signed by an identity the rig then expires is verified
- **THEN** verify names that signer and says it has expired, never valid and never absent

#### Scenario: Verified with no service reached

- **WHEN** an envelope is signed, every service the rig's signer reaches is then taken away, and the envelope verified against signers naming the signing identity
- **THEN** verify names that signer, or the rig names the scenario not applicable where its profile reaches a service to verify, saying which

### Requirement: The policy's contract

The policy's group SHALL hold a policy to 82, 83 and 131: for each
audience, the claims required with the signers that may make each and
the kinds and checks each may claim, binding no signer by output or
ecosystem (116), acceptance answering the claims each version requires;
an audience no policy declares, as "The policy's group asks an absence
of a channel" says; and the channels, as "The policy's group holds the
channels a policy declares" says.

#### Scenario: The claims an audience requires

- **WHEN** the policy for acceptance, the claims each version requires, is asked at a revision whose policy requires a provenance from one signer and a verdict for one check from another
- **THEN** it answers both requirements, each with its signers and what each may claim

#### Scenario: Acceptance names no channel

- **WHEN** the policy for acceptance and for a channel bound to another are asked
- **THEN** acceptance answers no channel, and the bound channel's answer names the channel it is bound to

#### Scenario: No policy for an audience

- **WHEN** the policy for the channel `nightly` is asked where no policy declares it
- **THEN** the answer is absent naming the audience, never refused

#### Scenario: The channels a policy declares

- **WHEN** the channels are asked at a revision declaring the components `lib` and `web`, `edge` of `lib` manual, `nightly` of `web` auto and `next` of `lib` manual and bound to `edge`
- **THEN** the answer is those three channels and the ones the profile gives `lib` and `web`, once each by name and then component, each with its component and how it moves, and the policy for `next` names `edge` as the channel it is bound to

#### Scenario: One component has every channel

- **WHEN** the channels `edge` and `next` are declared, at one revision declaring no component and at another declaring the one component `lib`
- **THEN** both are of no declared component, spelled by name alone, at the first, and of `lib` at the second, and so is every channel the profile gives

#### Scenario: A policy declaring no channel

- **WHEN** the channels are asked at a revision whose policy declares acceptance and no channel
- **THEN** the answer is the channels the profile gives the one component, an empty list where it gives none, and not an absence

#### Scenario: Each way a channel moves

- **WHEN** the channels are asked at a revision declaring an auto channel bound to no other, a manual one bound to no other, a manual one bound to another, an auto one bound to another, and a second auto channel bound to no other with prereleases
- **THEN** the answer says each as declared, its policy and its binding, prereleases of the second auto channel alone, and policy-for of each agrees on the channel it is bound to

#### Scenario: The givens held off

- **WHEN** the channels are asked at a revision declaring the components `lib` and `web` and the channel `edge` of `lib`
- **THEN** the answer's held givens are what the rig says its profile holds off for `lib` and `web`, an empty list where it holds none, each with how it would move and a line, and none of them is among the answer's channels in force

#### Scenario: The channels of a policy that cannot be reached

- **WHEN** the rig makes the policy unreachable and the channels are asked
- **THEN** the answer is unreadable naming the policy, with its words unchanged, and not an empty list

### Requirement: A projection's contract

The projection's group SHALL hold a projection to 84 to 87, and to the
parts of 48 and 50 a projection keeps: a layout rendered again from the
same artifacts is the same layout, and holds the versions it was given
and no other. The rig SHALL name its ecosystem's request for a version's
bytes, since a request's form is the ecosystem's.

#### Scenario: Packed the same again

- **WHEN** one output is packed twice with one version
- **THEN** both answers carry the same bytes and metadata naming the ecosystem, name and version, or the projection says it cannot promise the same bytes

#### Scenario: A layout of the versions given

- **WHEN** a layout is rendered from two artifacts and rendered again from the same two
- **THEN** both renders hold those two versions and no other, and are the same layout

#### Scenario: Served where the clients read no files

- **WHEN** a projection whose clients read no files renders a layout and is asked to serve the rig's request for a version it holds
- **THEN** it answers a response that answers that request, and asks the core nothing

#### Scenario: A cache entry packed with no version

- **WHEN** a projection that packs cache entries packs one output twice at one build identity with no version
- **THEN** neither answer carries artifact metadata, and both carry the same bytes, or the projection says it cannot promise the same bytes

#### Scenario: A layout of the build identities given

- **WHEN** a projection that packs cache entries renders a layout from two cache entries, each named by a build identity and the digest of the bytes packed at it, and renders it again from the same two
- **THEN** both renders hold those two build identities and no other, and are the same layout

#### Scenario: A projection that packs no cache entries

- **WHEN** a projection that packs no cache entries is asked to pack an output with no version and to render a cache entry
- **THEN** both answers are absent, never refused and never unreadable

#### Scenario: The fakes in both cases

- **WHEN** the projection group runs over the fake projection and over the fake projection scripted to pack no cache entries
- **THEN** every scenario passes or is not applicable to that case, and each cache-entry scenario passes in one of the two runs

### Requirement: The drive store's contract

The drive store's group SHALL hold a drive store to 120 to 122, and to
34, 35 and 105 as it keeps them: promotions only appended, each after
the claim it names as predecessor, a stale predecessor refused naming
the head and the promotion, a fork reported and never chosen; to 125:
two components' channels of one name kept as two chains; and to 60 and
61 as C.13 and C.14 keep them: a chain it cannot reach answered as last
read, saying when, an empty chain as any other, and never appended to.

#### Scenario: A chain appended in order

- **WHEN** a first promotion is appended with no predecessor and a second naming the first
- **THEN** the chain answers both, in that order, to two readers alike

#### Scenario: A stale predecessor

- **WHEN** a promotion names as its predecessor a claim that is no longer the head
- **THEN** the append is refused naming the claim at the head and the promotion's digest, and the chain is unchanged

#### Scenario: A fork

- **WHEN** the rig holds two promotions naming one predecessor and the chain is read
- **THEN** the chain is refused naming both claims, and neither is chosen

#### Scenario: A channel with no promotion

- **WHEN** the chain of a channel never appended to is read
- **THEN** the drive store answers that none is held, not an error

#### Scenario: Two components' channels of one name

- **WHEN** a promotion of `beta` of `lib` is appended with no predecessor, then one of `beta` of `web` with no predecessor
- **THEN** both appends are held, and each chain answers its own claim alone

#### Scenario: A chain read as last read

- **WHEN** a chain is appended and read, the drive store is made unreachable, and the chain is read again
- **THEN** it answers the claims as read, a time no earlier than the first read, and the rig's words, and an append is unreadable with them

#### Scenario: An empty chain read as last read

- **WHEN** the chain of a channel never appended to is read, the drive store is made unreachable, and the chain is read again
- **THEN** it answers no claims, a time no earlier than the first read, and the rig's words, and not that none is held

### Requirement: The binding

The binding's group SHALL hold the binding to 92, and SHALL hold the
suite itself to 93 by running a seam's group over a profile that breaks
its contract and finding it reported as failed.

#### Scenario: One of each, and any number of projections and targets

- **WHEN** one store, build, landing, policy and drive store, two signers, two projections and two targets are bound
- **THEN** each projection is found by its ecosystem and each target by its profile

#### Scenario: A broken profile fails the suite

- **WHEN** the store's group runs over a store that holds other bytes under a digest
- **THEN** the run fails, reported as that profile's failure

### Requirement: S1 over the fakes

The publish group SHALL play S1 over the fakes, an in-memory store and
a git history: a landed revision with two outputs and a landing
verdict naming their build is published.

#### Scenario: S1, a landed revision published

- **WHEN** a revision landed with a verdict naming its build is published, its two outputs read from the build and packed
- **THEN** both artifacts carry the version history derives, the index is put after both artifacts and their claims and names the revision, each artifact has one provenance in the host's identity naming the revision and build identity with the landing's verdict carried unchanged, each artifact's name by its ecosystem, name and version is made at the index before the version's name is, the answer names every digest and where each claim is attached, and nothing else moved: no other name, no drive store append and no target call

### Requirement: S2 over the fakes

The publish group SHALL play S2: the same publisher publishes the same
revision again.

#### Scenario: S2, the same revision again

- **WHEN** the revision published in S1 is published again
- **THEN** the store records no put, attach or name move, the history and the host's record are unchanged, and the answer equals the first, its notes among it

### Requirement: Publish's refusals over the fakes

The publish group SHALL hold publish to 14 to 18, 102 and 111 over the
fakes: what has not landed, what did not pass, an output whose task no
verdict is of, a publish that stops before its index, a store that names
bytes wrongly, and a repeat that packs differently.

#### Scenario: A revision not landed

- **WHEN** a revision the branch has not landed is published
- **THEN** the publish is refused naming the branch, and no seam but the landing is asked

#### Scenario: An output that did not pass

- **WHEN** on a landing with no verdicts one of two outputs is unmade or its build reports a failure, or on a landing with verdicts only a failing verdict is of an output's task
- **THEN** the version is refused whole naming that output, no name is claimed, and nothing is offered

#### Scenario: A build no verdict names

- **WHEN** the landing carries verdicts and none is of an output's task
- **THEN** the publish is refused naming the output, its task and the checks the verdicts are of

#### Scenario: A publish that stops before its index

- **WHEN** the store refuses the index after the artifacts were put
- **THEN** the version's name names nothing, and no version exists

#### Scenario: A store that names bytes wrongly

- **WHEN** the store answers a digest other than the bytes' own
- **THEN** the publish is refused naming both digests

#### Scenario: A repeat that packs differently

- **WHEN** a revision is published again with a projection that now packs other bytes
- **THEN** the publish is refused naming the artifact and both digests, and the version's name stays with the first index

#### Scenario: Channels declared or not

- **WHEN** one revision is published in two worlds alike but that one's policy declares a channel
- **THEN** the two answers' components are equal, each answer's policy names its world's channels, no chain is asked or appended to in either world, and neither world's target is asked

### Requirement: S5 over the fakes, as far as verify

The verify group SHALL play S5 to verify's answer: a version offered
with a verdict signed by a signer the policy does not name (record
0012).

#### Scenario: S5, a verdict from a signer the policy does not name

- **WHEN** a version whose carried verdict was signed by a signer the policy for acceptance does not name is verified
- **THEN** verify names the index by digest, lists that verdict with the signers it checked and as not counted, keeps it attached, moves no name and appends nothing, and the version reads back by digest as it was offered

### Requirement: S13 over the fakes, as far as verify

The verify group SHALL play S13 to verify's answer: a repository that
runs no landing gate publishes with no verdicts.

#### Scenario: S13, no landing gate

- **WHEN** a revision whose landing carries no verdicts is published, then verified under a policy that requires a verdict and under one that requires provenance alone
- **THEN** the publish offers on the build's pass alone, the first verify finds no verdict to count, and the second counts the provenance

### Requirement: Verify's answers over the fakes

The verify group SHALL hold verify to 9, 10, 58, 59, 65, 81, 116 and
117: the policy read at the revision whose gate judged the version's
landing, an expired signer told and still counting, a signer beyond its
reach not counting, a changed attestation from no named signer, and a
store that cannot be read answered as unreadable.

#### Scenario: The policy read at the landed revision

- **WHEN** a version whose landing names no judging revision is verified after the policy file was edited in the checkout and in a later commit
- **THEN** the policy for acceptance is asked once, at the version's revision, which judged its own landing, after the landing said it is landed, and each asking for the keys that the policy was read without is at that revision

#### Scenario: An expired signer

- **WHEN** a version's provenance signer has expired since it signed
- **THEN** verify says the claim was made by that signer and that it has expired, and the claim counts

#### Scenario: A signer beyond its reach

- **WHEN** a signer the policy names for provenance alone signed a verdict
- **THEN** the verdict is listed, made by that signer, and not counted

#### Scenario: A changed attestation

- **WHEN** an attestation attached to an artifact was changed after signing
- **THEN** verify lists it as made by no named signer, not counted, and it stays attached

#### Scenario: Claims that cannot be read

- **WHEN** the store cannot be read for an artifact's claims
- **THEN** verify answers unreadable with the store's words unchanged, never an empty list

### Requirement: S15 over a two-component fixture

The version group SHALL play S15 over a repository declaring two
components, each with its own paths and tag prefix, and SHALL hold the
version to 21 to 24, 65, 123 and 124.

#### Scenario: S15, a landing that touches one component

- **WHEN** a landing touches only the first component's paths and is published
- **THEN** the first component's next version is derived from its own tags, claimed under its prefix, and its index offered and named, while the second gets no version, no tag, no index and no name

#### Scenario: A path both components name

- **WHEN** a landing touches a path both components name
- **THEN** both components take a version

#### Scenario: No component declared

- **WHEN** a repository declares no component
- **THEN** it publishes as one component over the whole repository with the rule's prefix

#### Scenario: The same revision, two publishers

- **WHEN** two clones of the shared history derive the version of one landed revision
- **THEN** both derive the same version, and the build was never told it

#### Scenario: A name another revision holds

- **WHEN** a version's name is already claimed in the shared history against another revision
- **THEN** the publish is refused naming both revisions, before anything is packed

#### Scenario: Versions ordered by their rules

- **WHEN** a component holds the tag 1.10.0 and a tag 1.9.0 made after it, and a feature lands
- **THEN** the next version is 1.11.0

#### Scenario: A checkout's edit is not read

- **WHEN** the policy file is edited in the checkout and not landed
- **THEN** the components read are the landed revision's

### Requirement: Status over the fakes

The status group SHALL hold status to 58, 60, 61 and 62: answered from
what the host keeps and what the drive store and the store answer, with no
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

### Requirement: The surfaces answer from the one core

The surfaces group SHALL hold a surface to 56 and 57: publish, verify
and status asked through the surface answer, as a program reads them,
exactly what the core answers. It SHALL run over the command line.

#### Scenario: The command line answers what the core answers

- **WHEN** publish, verify and status are asked through the command line with JSON output over the fakes
- **THEN** each printed answer equals the core's answer to the same question, value for value, naming digests, versions and verdicts as the statement names them

### Requirement: A verdict's signer by the landing's own name

The landing's group SHALL hold a landing that records verdicts to
answer each verdict's signer by the name the landing gives that signer,
the one name timber's policy names it by, and never by a second name
(104). For a landing that records no verdicts, the scenario SHALL be
not applicable. With this scenario, 104 SHALL leave the register
(core.33).

#### Scenario: Two signers, each by its own name

- **WHEN** a revision is landed with one verdict recorded by the signer `box` and another by the signer `forge`, and its verdicts are read
- **THEN** the verdict recorded by `box` names `box` and every signature its envelope holds is by `box`, the one recorded by `forge` names `forge` likewise, and no verdict names a signer that recorded none

#### Scenario: 104 no longer waits

- **WHEN** the coverage check runs
- **THEN** 104 is cited by the landing's group and is not in the register

### Requirement: The signer keeps no credential

The signer's group SHALL hold a signer to 64: a credential is reached at
the moment of use and kept nowhere, so once the identity's credential is
taken away after a signature, the next sign answers no identity at hand.
The scenario SHALL sit below the group's marker and cite 64, and 64
SHALL leave the register in the same commit (core.33).

#### Scenario: The credential taken away after a signature

- **WHEN** a claim is signed in the identity at hand, the rig then takes that identity away, and a claim is signed again
- **THEN** the first sign answers an envelope and the second answers absent naming the identity

#### Scenario: 64 leaves the register

- **WHEN** the coverage check runs over the tree with the scenario added
- **THEN** 64 is cited by the signer group, is not in the register, and the check passes

### Requirement: The cache over the fakes

The cache's group SHALL hold the core to 52, 53, 54 and 100 over the
fakes, below its marker: an entry written on one host and rendered on
another, an entry held already, bytes an artifact and an entry share, an
entry removed, and S14. Each clause SHALL leave the conformance register
in the commit whose scenario first cites it.

#### Scenario: Written on one host, read on another

- **WHEN** one world writes the cache entries of a landed revision's passing builds and a second world, sharing only its store, syncs that revision
- **THEN** the second world's projection is asked to render exactly those build identities with their digests

#### Scenario: An entry is never an artifact

- **WHEN** an entry is written and synced
- **THEN** the store was asked to put no manifest, attach nothing and move no name but the entry's own, and no policy was asked

#### Scenario: One store object for an artifact and an entry

- **WHEN** a version is published and then an entry is written whose bytes are one of its artifacts' bytes
- **THEN** the entry's put answers held already, and the version verifies as before

#### Scenario: S14 over the fakes

- **WHEN** a revision's entry is removed from the fake store, the next landing's verdicts name a new build identity for that output, the old revision is synced and the new landing is published
- **THEN** the sync names the removed build identity as absent and refuses nothing, the publish offers the new outputs, and every name the store held before names the digest it named

#### Scenario: The register after the cache

- **WHEN** the coverage check runs after this group's scenarios are added
- **THEN** 52, 53, 54 and 100 are cited and none of them is in the register, and 55 is still pending for the verifier's rebuild

### Requirement: The push over the fakes

The cache's group SHALL hold the push to 52, 53, 54 and 77 over the
fakes, below the scenarios the cache already holds: a landing's passing
builds pushed, a revision not landed, a push repeated, an archive not on
the host, and a push that offers and keeps nothing.

#### Scenario: Pushed on one host, synced on another

- **WHEN** one world pushes a landed revision and a second world, sharing only its store, syncs that revision
- **THEN** the second world's projection is asked to render exactly the build identities the landing's passing verdicts name, with the digests the first world wrote

#### Scenario: A push offers and keeps nothing

- **WHEN** a landed revision is pushed
- **THEN** the world's writes hold one put of bytes and one name per build identity and no manifest or attachment, no signer or policy was asked, and the host's record is as it was

### Requirement: S12 over the fakes

The record's group SHALL hold the core to 63 over the fakes, below its
marker: everything kept deleted and rebuilt to the same state, playing
S12; a claimed version with no index; a rebuild that writes only the
record; and a rebuild that cannot read the store. Clause 63 SHALL leave
the conformance register in the commit whose scenario first cites it.

#### Scenario: S12, the record deleted and rebuilt

- **WHEN** a world publishes two components' versions, its host's record is deleted, and the record is rebuilt
- **THEN** the record's files hold the bytes they held before, and status answers what it answered before

#### Scenario: The register after this unit

- **WHEN** the coverage check runs
- **THEN** 63 is cited by the record's group and is not in the register

### Requirement: The projection's group holds pinned
The projection's group SHALL hold a projection to pinned, below its
marker: a checkout holding the ecosystem's lockfile answers what the rig
says it pins, as the lockfile spells it, and a checkout holding none
answers absent. The rig SHALL say whether its ecosystem has a lockfile,
and the lockfile scenario SHALL be not applicable to one that has none.
The scenarios cite 50 and 58 until the suite's statement list holds 137.

#### Scenario: Pinned as the lockfile spells it
- **WHEN** a projection whose ecosystem has a lockfile is asked for the pins of the rig's checkout holding one
- **THEN** it answers the names and versions the rig says that lockfile pins, and no other

#### Scenario: No lockfile, absent
- **WHEN** a projection is asked for the pins of a checkout holding no lockfile of its ecosystem
- **THEN** the answer is absent, never refused, unreadable or an empty list

#### Scenario: Every projection runs it
- **WHEN** the projection group runs over the fake projection, the file, image and moon cache profiles
- **THEN** the no-lockfile scenario passes for each, and the lockfile scenario passes over the fake set with pins and is not applicable to the three profiles

### Requirement: The layouts over the fakes
The layouts' group SHALL hold the core to 47, 50, 51, 61, 62, 63, 99,
113 and 118 over the fakes, below its marker, playing S4, with a scenario for
each requirement of consumer layouts. 47, 51, 99 and 113 SHALL leave the
register in the commit whose scenario first cites them.

#### Scenario: S4 over the fakes
- **WHEN** a checkout whose fake projection pins two versions the store names under the consumer's policy is synced, and the store holds a third version of the name
- **THEN** the projection is asked to render exactly the two versions' artifacts at the checkout's layout place, and the store was asked nothing about the third

#### Scenario: The publisher's policy through the host's trust over the fakes
- **WHEN** the fake policy answers no policy for layouts and a pinned version's index carries layout-policy claims by a trusted and an untrusted signer of different content
- **THEN** the version is judged under the trusted signer's claim alone, and the answer names its revision

#### Scenario: The publisher's above the consumer's given over the fakes
- **WHEN** the fake policy answers a given policy for layouts and a pinned version's index carries a trusted signer's layout-policy claim
- **THEN** the version is judged under the publisher's policy, and where the index carries none, under the consumer's given

#### Scenario: A consumer's file reads under its own signers alone over the fakes
- **WHEN** the fake policy answers a given policy for layouts whose file lets `ci` claim a promotion and `curator` a layout policy, the host trusts `box`, and three pinned versions carry a promotion by `box`, a promotion by `ci` with a layout-policy claim by `box`, and a layout-policy claim by `curator` requiring provenance by the host or `box` with a provenance by the host
- **THEN** the first is refused naming the promotion checked against `ci` alone, the second is held under the consumer's given, and the third is judged under the publisher's policy and refused naming provenance checked against `box` alone

#### Scenario: A claim the file names no signer for read through the host's trust over the fakes
- **WHEN** the fake policy answers a given policy requiring a promotion naming no signer, whose file lets no signer claim a promotion and names `laptop` for provenance alone, the host trusts its own signer and `ci`, and one pinned version carries a promotion by `laptop` and another a promotion by the host's own signer
- **THEN** the first is refused naming the promotion checked against the host's own signer and `ci`, never `laptop`, and the second is held under the consumer's given

#### Scenario: The given admits what a counted move reached over the fakes
- **WHEN** the fake policy answers a given policy for layouts requiring a promotion by `ci`, and one pinned version's index carries a promotion by `ci` and another only a test by `ci`
- **THEN** the first is held under the consumer's given, and the second is refused naming the promotion

#### Scenario: A version refused over the fakes
- **WHEN** a pinned version's index lacks the promotion claim the consumer's given policy requires
- **THEN** the answer names the version and the promotion as the claim found wanting, and the render was not given it

#### Scenario: The store unreachable over the fakes
- **WHEN** a layout was rendered and the fake store's resolve is then unreadable for a second sync
- **THEN** the second answer names what the layout holds, when it was rendered and the store's own words, the projection was not asked to render, and nothing is named refused

#### Scenario: The register after the layouts
- **WHEN** the coverage check runs after this group's scenarios are added
- **THEN** 47, 51, 99 and 113 are cited and none of them is in the register

### Requirement: The projection's group holds requires and satisfying
The projection's group SHALL hold a projection whose ecosystem has a
manifest, below its marker, to answering requires of the rig's held
artifact with what the rig says its manifest requires, as spelled, and
satisfying of the rig's range with the versions the rig says satisfy
it, newest first. The scenarios cite 23, 50 and 58 until the suite's
statement list holds 140.

#### Scenario: Required as the manifest spells it
- **WHEN** a projection whose ecosystem has a manifest is asked what the rig's held artifact requires
- **THEN** it answers the names and ranges the rig says that artifact's manifest requires, spelled as the manifest spells them, and no other

#### Scenario: Satisfied by the ecosystem's own ordering
- **WHEN** a projection whose ecosystem has a manifest is asked which of the rig's versions satisfy the rig's range, the versions listed in neither the ecosystem's order nor spelling order
- **THEN** it answers the versions the rig says satisfy the range, newest first, and no other

### Requirement: The projection's group holds an ecosystem with no manifest to none
The projection's group SHALL hold a projection whose ecosystem has no
manifest to answering none to requires and to satisfying. The rig SHALL
say whether its ecosystem has a manifest; the manifest scenarios SHALL
be not applicable to a projection whose ecosystem has none, and the
none scenario to one that has one.

#### Scenario: No manifest, none
- **WHEN** a projection whose ecosystem has no manifest is asked what the rig's held artifact requires and which versions satisfy a range
- **THEN** both answers are none, an empty list, never absent, refused or unreadable

#### Scenario: Every projection runs them
- **WHEN** the projection group runs over the fake projection, the file, image and moon cache profiles
- **THEN** the two manifest scenarios pass over the fake and are not applicable to the three profiles, and the none scenario passes over the three profiles and is not applicable to the fake

### Requirement: Promotion over the fakes

The promotion group SHALL hold the core's promotion over the fakes: S6 as
far as the drive store goes, a person's move of `stable` signed by the
one member that may sign it, to a version carrying the claims each
version requires and a rebuild by a second signer the policy for
`stable` requires, the move in the chain before the store, the claim
attached to the index and `stable`'s name at it (33, 39, 101); S7 (35,
105); and S8 (34, 38). Each scenario SHALL cite the clauses it exercises.

#### Scenario: S6 over the fakes

- **WHEN** `chuck`, the one member the policy for `stable`, which names no approvers, lets sign a person's move of it, signs a move of `stable` to a version whose index carries every claim each version requires and a second signer's rebuild claim the policy for `stable` requires, and the move is recorded
- **THEN** the drive store's append comes before every store write, the promotion claim is the one `chuck` signed, names its asker's kind `person` and no cause, and is attached to the index, and `stable`'s name resolves to it

#### Scenario: S7 over the fakes

- **WHEN** a promotion names `stable` at a version it has left
- **THEN** it is refused naming the version `stable` is at, and the drive store and the store are asked to write nothing

#### Scenario: S8 over the fakes

- **WHEN** `stable` is moved back to the version before
- **THEN** the chain holds both moves, and the newer version's index and claims are still read by digest

#### Scenario: The register after this unit

- **WHEN** the coverage check runs
- **THEN** 32, 33, 37, 38, 39, 41, 97, 101, 106 and 125 are cited and in no register entry

### Requirement: The page answers from the one core beside the command line

The surfaces group SHALL hold every surface to answer status's channels
as the core does, below its marker, for 36, 56, 57 and 132, and SHALL
run over the command line and over the served page, the page asked
for its repository's JSON, `/<owner>/<name>/status.json`, through the
process's own handling of a request. A
surface's answer and the core's SHALL be equal value for value but for
the moment each asked.

#### Scenario: The command line and the page answer the channels

- **WHEN** status is asked through each surface with JSON output over the fakes, with a channel promoted
- **THEN** each answer equals the core's status answer over the same binding, value for value but for the moment asked, which lies between the moments before and after the asking

### Requirement: A landing read as last fetched

The landing's group SHALL hold every landing that reads a remote to 77
read from a copy: read once, made unreachable and asked again, it
answers as before from the copy, saying when and with the remote's
words, and a revision landed after the copy was fetched is not landed
from the copy (58, 59, 61, 77, 78). For a rig whose landing reads no
remote, the scenario SHALL be not applicable.

#### Scenario: Read again from the copy

- **WHEN** a landed revision's landed and verdicts-of are read, the landing is made unreachable, and both are read again
- **THEN** both answer as first read, each saying it was read from the copy at a time no earlier than the first read, with the words the rig made it unreachable with

#### Scenario: A revision landed after the copy

- **WHEN** a revision is landed after the landing was last read, the landing is then made unreachable, and landed is asked of it
- **THEN** it answers not landed from the copy, never landed and never refused

#### Scenario: A landing that reads no remote

- **WHEN** the group runs over a rig that says its landing reads no remote
- **THEN** the report names a landing read as last fetched not applicable, with the rig's reason

### Requirement: Not landed as last fetched over the fakes

The publish group SHALL hold publish to 77's refusal over the fakes: a
revision the landing answers not landed from its copy is refused naming
the copy's time and the remote's words before any seam but the landing
is asked, and one it answers landed from its copy is published as one
landed on its remote (14, 59, 77, core.11).

#### Scenario: Refused from the copy

- **WHEN** the fake landing answers not landed from its copy, and the revision is published
- **THEN** the publish is refused naming the branch, the revision, the copy's time and the remote's words, saying to ask again, and no seam but the landing is asked

#### Scenario: Published from the copy

- **WHEN** the fake landing answers landed from its copy, and the revision is published in two worlds alike but that one answers from its remote
- **THEN** the two publishes answer the same

### Requirement: Status's landing as last fetched over the fakes

The status group SHALL hold status to a landing read from its copy over
the fakes: every channel shown as for a landing read from its remote,
the channels' part saying the landing was read as last fetched, when,
and with the remote's words (36, 60, 77).

#### Scenario: Channels from a landing's copy

- **WHEN** the fake landing answers the branch's head landed from its copy, and status is asked
- **THEN** every channel the policy declares is shown as in a world alike whose landing answers from itself, and the channels' part names the copy's time and the remote's words verbatim

### Requirement: Store naming over the fakes
A store-naming group SHALL hold the core to 138 over the fakes, below
its marker: what a publish names is found by a consumer by ecosystem,
name and version alone, on the index the publish answered, with the
claims a layout reads beside it. 138 SHALL leave the register in the
commit whose scenario first cites it, and the parts of 137 about a
range and the closure SHALL be named in the register as
cargos-registry's.

#### Scenario: A pin found through what a publish wrote
- **WHEN** a component whose two outputs pack as `eco` `site` and `cli` is published at 1.0.0 under a policy for layouts, and a checkout pinning `site` 1.0.0 is synced
- **THEN** the layout holds `site` 1.0.0 from the index the publish answered, rendered under the layout-policy claim read from that index, and nothing in the checkout's ask or the answer names a component, a tag prefix or a repository

#### Scenario: The register after store naming
- **WHEN** the coverage check runs after this group's scenarios are added
- **THEN** 138 is cited and not in the register, and the parts of 137 about a range and the closure are pending naming cargos-registry

### Requirement: The Cargo projection runs the projection group
The Cargo projection SHALL run the projection group whole: its render,
serve, requires, satisfying, fetch and unreachable scenarios over crates
a test makes, its fetch scenarios over a sparse upstream the rig serves
on the loopback address, and its pack and pinned scenarios with the
cargo the tree pins, in `check-contract` (93, core.33).

#### Scenario: The group over Cargo
- **WHEN** the conformance tests of the Cargo projection run
- **THEN** every scenario of the projection group passes or is not applicable with its reason, and none is left out

### Requirement: The layouts' group holds a range and the closure
The layouts' group SHALL hold the core, below its marker, over the
fakes, to holding the newest admitted version within a range by the
store's listing, and to holding what each held version requires through
every level (137, 138, 140). 137's range and closure part SHALL leave
the register in the commit whose scenarios first cite it.

#### Scenario: The newest admitted within a range over the fakes
- **WHEN** the fake projection answers a range of `site` within which the store lists 1.0.0 and 1.1.0, admitted, and 1.2.0, refused, and lists 2.0.0 outside it
- **THEN** the projection is asked to render `site` 1.1.0 alone, the answer names 1.2.0 refused with its claim, and 2.0.0 was never judged

#### Scenario: A pinned version's dependencies, two levels down, over the fakes
- **WHEN** the fake projection pins `app` 1.0.0, which requires `lib`, whose newest admitted version within the range requires `base`
- **THEN** the projection is asked to render all three, and the answer names each range with the version that required it

### Requirement: The projection's group holds serve

The projection's group SHALL hold a projection to serve, below its
marker, over the rig's own request for a version, which the rig names
since a request's form is the ecosystem's: a version the layout holds is
answered and asks the core nothing (86, 46); a version it lacks is asked
of the core once, and answered once the core renders it (115, 50); a
refusal the core answers is carried in the response in its own words
(99, 59).

#### Scenario: A version held, served
- **WHEN** a projection that serves renders two of the rig's artifacts and is asked to serve the rig's request for one
- **THEN** the response answers it, and the core was asked nothing

#### Scenario: A version lacked, asked of the core
- **WHEN** a projection that serves renders one of two artifacts and is asked for the other, the core rendering it on the ask
- **THEN** the core was asked once for that version's ecosystem name and version, and the response answers it

#### Scenario: A refusal in the response
- **WHEN** a projection that serves is asked for a version it lacks and the core answers it refused with the words `promotion wanting`
- **THEN** the response is no answer of the version and carries `promotion wanting` verbatim

#### Scenario: One base, two places
- **WHEN** one set of artifacts is rendered at two places and the same request is served from each under one base
- **THEN** the two responses are the same, and neither names either place

#### Scenario: Every projection runs it
- **WHEN** the projection group runs over the fake projection, the npm projection, and the file, image and moon cache profiles
- **THEN** the serve scenarios pass over the fake and npm, and are not applicable to the three profiles, each of which answers absent naming serving

### Requirement: The npm projection runs the projection group
The npm projection SHALL run the projection group whole: its render,
serve, pinned, fetch and unreachable scenarios over tarballs a test
makes, its fetch scenarios over an npm upstream the rig serves on the
loopback address, in `check-subcutaneous`, with no npm on the host, and its pack
scenarios with the npm the tree pins, in `check-contract` (93, core.33).

#### Scenario: The group over npm
- **WHEN** the conformance tests of the npm projection run in both layers
- **THEN** every scenario of the projection group passes or is not applicable with its reason, and none is left out

### Requirement: The layouts' group holds a render on a miss
The layouts' group SHALL hold the core to a render on a miss, below its
marker, over the fakes: a version the policy admits is added to the
layout and the record and only it is read; a refused one is answered
naming the claim and changes nothing; and the served layout's address is
the core's name and port with the repository in the path (115, 50, 47,
99, 114, 49). 46, 49, 114 and 115 SHALL leave the register in the commit
whose scenario first cites them.

#### Scenario: A miss over the fakes
- **WHEN** a layout rendered holding one version is asked for a second the policy admits
- **THEN** the projection is asked to render both versions' artifacts, the record names both, and the fake store was asked about the second alone

#### Scenario: A refused miss over the fakes
- **WHEN** a layout is asked for a version whose index lacks the claim the policy requires
- **THEN** the answer names that claim as wanting, and the projection was asked to render nothing

#### Scenario: The served address over the fakes
- **WHEN** the served address is asked for two remotes of one repository
- **THEN** both answer one address at port 7420 with the owner and name in the path

#### Scenario: The register after serving
- **WHEN** the coverage check runs after these scenarios are added
- **THEN** 46, 49, 114 and 115 are cited and none of them is in the register

### Requirement: Publish from the store over the fakes

The publish group SHALL hold the core, over the fakes, to taking a
landing's outputs from the store, below its marker, citing 15, 16, 52
and 58: the passing verdicts' entries rendered before the build is
asked, an output whose entry the store lacks refusing the version
naming the output and its build identity with nothing claimed or put,
and a landing with no verdicts filling nothing.

#### Scenario: S1 with the outputs read from the cache

- **WHEN** a world's store holds the entries of every build identity its landing's passing verdicts name, and the landed revision is published
- **THEN** each entry was rendered before the one ensure, the version is offered, and the answer names every digest (S1)

#### Scenario: An entry missing from the store

- **WHEN** a world's store lacks the entry of one output's build identity and the landed revision is published
- **THEN** the publish is refused naming that output and build identity, no tag is claimed, and the store records no put

### Requirement: The push before a landing over the fakes

The cache's group SHALL hold the push of what a checkout left, over the
fakes, below the push's scenarios, citing 52, 53 and 54: a checkout's
passing builds written with the landing asked nothing, a failed one not
written, a push repeated writing nothing, and a world that holds none of
the outputs publishing what another world pushed before its landing.

#### Scenario: Pushed before the landing, published elsewhere

- **WHEN** one world's build scripts a checkout as having left the passing build identities a later landing's verdicts name, that world pushes what the checkout left, and a second world sharing only its store, whose build holds nothing, publishes the landed revision
- **THEN** the second world's projection renders exactly those build identities, the version is offered, and the first world's landing fake was asked nothing

#### Scenario: A failed build identity left

- **WHEN** a checkout is scripted as having left a failed build identity beside a passing one, and what it left is pushed
- **THEN** only the passing one's entry is written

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
- **THEN** the apply is refused naming `box` and `beta`'s promoters, the fake target is asked nothing, and the fake drive store records a refusal of the act `apply`

#### Scenario: A head that moves from elsewhere stops the apply

- **WHEN** the head of `beta`'s chain names an index it moves from other than the one its predecessor moved to
- **THEN** the apply is refused naming the index the head should move from and the one it names, the fake target is asked nothing, and the fake drive store records a refusal of the act `apply`

#### Scenario: A head its bound channel never held stops the apply

- **WHEN** an installation follows `stable`, bound to `beta`, and the head of `stable`'s chain, signed by a signer its kind names and moving from where its predecessor moved to, moves it to an index no promotion in `beta`'s chain moved to
- **THEN** the apply is refused naming `stable` and `beta`, the fake target is asked nothing, and the fake drive store records a refusal of the act `apply`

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
installation on `stable` whose channel `chuck`, a member, alone may
move, and `second` after `first`. An asking by `chuck` moves `first`'s
channel and not `second`'s; `first` is applied and reports, moving no
channel, and `timber follow` with no version moves `second`'s channel;
`first` is moved back, applied and reports, and `timber follow` moves
`second`'s channel back. It SHALL cite 37, 41, 43, 83, 91 and 97.

#### Scenario: S16 passes over the fakes

- **WHEN** the `after` group runs over the fakes
- **THEN** S16 passes, `second`'s chain holding two moves, each after a report of `first`, each signed by one of `second`'s promoters, naming its asker `ci` and its cause the reports by their digests

#### Scenario: An apply moves no channel

- **WHEN** `first` is applied and reports, and no `timber follow` is run
- **THEN** `second`'s chain and every other chain are as they were

#### Scenario: The policy's move on reports run again

- **WHEN** `timber follow` with no version runs again after it moved `second`, with no new report of `first`
- **THEN** it appends nothing, and `second`'s chain is as it was

### Requirement: S16 checks that second is never ahead

After each step of S16, the scenario SHALL assert that `second`'s
channel is empty or names the index of `first`'s newest report (37,
C.10).

#### Scenario: A move ahead fails the scenario

- **WHEN** the fakes are scripted so `timber follow` would move `second` to a version `first` has not reported
- **THEN** S16 fails naming the step and the two indexes

### Requirement: The clan push profile runs the target group

The target group SHALL run over the clan push profile, in its own tests
against a scripted fleet, declaring that its target holds a marker. It
SHALL also run by hand against one machine, under `check-fleet` (93,
rule core.38).

#### Scenario: The scripted fleet

- **WHEN** `moon run command:test` runs
- **THEN** the target group passes over the clan push profile with the scripted fleet

### Requirement: The register after the clan push profile

41 and 97 SHALL leave the register in the commit whose S16 scenario
first cites them, and no entry SHALL name `bolt 6 · the clan push
profile` after this change (rule core.33, ADR 0012). 44 and 126 SHALL
stay named by the phase the Nix cache target's change names them by.

#### Scenario: The coverage check after this change

- **WHEN** the coverage check runs
- **THEN** 41 and 97 are cited by S16, appear in no register entry, and no entry names the clan push profile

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

- **WHEN** the coverage check runs
- **THEN** 98 is cited and appears in no register entry, the register names no part of 132 or 134, and no entry names installations in status

### Requirement: Status's channels over the fakes, beside the installations

The status group SHALL hold status's channels to 31, 36, 58 to 61, 63,
101 and 131 over the fakes, below its marker, each scenario asking the
landing, the policy and the drive store, the store only for an installation's
reports, and writing nothing but the host's copy: every channel at its
version or empty; S10 for the channels; one chain unreadable and one
forked beside a channel shown; and S12 for the channels.

#### Scenario: Every channel at its version or empty

- **WHEN** the fake policy declares `beta` and `stable` of the world's component and no installation, and the fake drive store holds two promotions of `stable`
- **THEN** status names `beta` empty and `stable` at its head's version with both promotions newest first, and the store, signer and targets record no call

#### Scenario: S10 for status

- **WHEN** the fake store faults every operation, the fake drive store is made unreachable after one answer, and status is asked
- **THEN** each channel is shown as last read with its time and the drive store's words, no part is refused, and the store records no write

#### Scenario: One channel's answer beside another's

- **WHEN** the fake drive store's chain is faulted unreadable once with the words `connection reset` and another channel is forked
- **THEN** the first channel asked is unreadable carrying `connection reset`, the forked one refused naming both claims, and every other channel shown

#### Scenario: S12 for the channels

- **WHEN** status is asked, the host's record is deleted, and status is asked again
- **THEN** the channels' part of both answers is equal, and after a rebuild so is the record's

### Requirement: The Dash0 target runs the target group

The target group SHALL run over the Dash0 target, in its own tests
against a scripted Dash0, declaring that its target holds a marker. It
SHALL also run by hand against one dataset, under `check-dash0` (93,
rule core.38).

#### Scenario: The scripted Dash0

- **WHEN** the Dash0 target's tests run
- **THEN** the target group passes over the Dash0 target with the scripted Dash0

### Requirement: The policy's group asks an absence of a channel

Where the repository declares no policy for an audience, the policy's
group SHALL hold an absence naming the audience, asked of a channel no
policy declares, since the policy file answers a layout with no table by
the given (C.10), the revision beside it being verify's to name, not the
policy's (82).

#### Scenario: An absence that names no revision

- **WHEN** the policy for the channel `nightly` is asked at a revision where no policy declares it
- **THEN** the absence names the audience, and not the revision

### Requirement: The policy's group holds the channels a policy declares

The policy's group SHALL hold the channels the policy declares, each
with the one component it belongs to and how it moves: its promotion
policy, `auto` or `manual`; its binding within its component; and, for
an auto channel bound to no other, releases alone or prereleases too.
One component SHALL hold every channel where the repository declares one
or none (125, 37), listed beside the channels the profile gives with
nothing declared and like them (131).

#### Scenario: A declared channel beside the given ones

- **WHEN** the channels are asked at a revision declaring no component and the channel `edge`, manual
- **THEN** the answer lists `edge`, manual, beside the channels the profile gives, each of the one component

### Requirement: The policy's rig declares what its profile gives and holds off

The group's rig SHALL declare components and channels, each with how it
moves, at a landed revision as well as policies for audiences, and
SHALL answer the channels its profile gives a set of components with
nothing declared, and the channels it holds off. The group SHALL hold
the givens a profile holds off to the channels answer, carried apart
from the channels in force, each naming how it would move and the line
that would switch it on (131, C.10).

#### Scenario: A profile that holds nothing off

- **WHEN** the channels are asked of a profile whose rig says it holds no given off
- **THEN** the answer's held givens are an empty list

### Requirement: The policy's group names no given channel

The policy's group SHALL hold a profile to a channel's promotion policy
and its binding, and SHALL name no channel a profile gives, its declared
channels bearing names no profile gives, so a profile whose givens bear
other names passes alike (C.10).

#### Scenario: A profile whose givens bear other names

- **WHEN** the policy group runs over a profile whose only given channel is `canary`, a name none of the group's declared channels bears
- **THEN** each scenario passes or is not applicable as over a profile giving `beta` and `stable`, and none names `canary`

### Requirement: The projection's group holds each case of cache entries

The projection's group SHALL hold a projection whose rig says it packs
cache entries to their case of 84, 85 and 87, and one whose rig says it
packs none to answering absent for one; each case's scenarios SHALL be
not applicable to a projection of the other.

#### Scenario: A projection that packs none, run alone

- **WHEN** the projection group runs over a projection whose rig says it packs no cache entries
- **THEN** "a cache entry packed with no version" and "a layout of the build identities given" are not applicable, and "a projection that packs no cache entries" passes

### Requirement: A target's rig declares whether it holds a marker

The target group's rig SHALL declare whether its target holds a marker
of what it applied, as a store's rig declares whether its names take a
condition (rule core.49); "converged and reported" SHALL run where it
does, and "applied where no marker is held" where it does not, each not
applicable to the other.

#### Scenario: A rig declaring no marker

- **WHEN** the target group runs over a rig declaring that its target holds no marker
- **THEN** "converged and reported" is not applicable, and "applied where no marker is held" runs

### Requirement: Promotion's refusals, its store and its reading over the fakes

The promotion group SHALL also hold over the fakes a bound channel taking
a version its bound channel held and since left, and refusing one it
never held (37, 83); a version wanting a claim each version or the
channel requires, and a signer the policy does not let move it, each
refused naming it and writing nothing (9, 31, 32, 58); a forked chain
refusing the promotion (105); the store rewritten from the chain (106);
and a channel read from its chain alone, the store asked
nothing (101, 60).

#### Scenario: A bound channel over the fakes

- **WHEN** `stable`, bound to `beta`, is promoted over the fakes to a version `beta` held and has since left, and then to one `beta` never held
- **THEN** the first moves `stable`, and the second is refused naming `beta`, with nothing written

#### Scenario: A claim each version requires wanting over the fakes

- **WHEN** `stable` is promoted over the fakes to a version that carries every claim the policy for `stable` requires and lacks one claim each version requires
- **THEN** the promotion is refused naming that claim, nothing is signed, appended or written, and the fake drive store records a refusal of the act `promote` naming `stable`

#### Scenario: A forked chain over the fakes

- **WHEN** the fake drive store answers `stable`'s chain with two claims naming one predecessor, and `stable` is promoted
- **THEN** the promotion is refused naming both claims, with nothing appended

### Requirement: Who may promote a given channel, over the fakes

The promotion group SHALL hold a person's move of a given channel that
names no approvers counted only where its signer is a member the policy
lets claim a promotion, refusing any other signer (32, 9), a person's
move signed by a member the policy does not let sign refused, and a
person's move of a channel that names a team refused naming the team,
with nothing written (32, 33,
`a-gate-counts-an-approval-only-from-its-teams`). Each scenario SHALL
cite the clauses it exercises.

#### Scenario: A host that is not the promoter

- **WHEN** the policy for `stable` names no approvers and lets `chuck`, a member, and `ci` claim its promotion, and a move of `stable` the host's key signed as `desk`, which the fake signer tells as no member, is recorded
- **THEN** the record is refused naming `desk`, with nothing appended

#### Scenario: A member that may not claim a promotion

- **WHEN** the policy for `stable` names no approvers and lets `chuck`, a member, alone claim its promotion, and `dana`, a member the fake signer tells, signs a move of `stable` to a version `beta` held, which is recorded
- **THEN** the record is refused naming `dana` and `chuck`, with nothing appended

#### Scenario: An asker the policy does not let sign

- **WHEN** the policy for `stable` names no approvers and lets `dana`, a member, alone sign a person's move of it, and `chuck` signs a move of `stable` to a version `beta` held
- **THEN** the move is refused naming `chuck` and `dana`, with nothing written or signed and `stable`'s chain unwritten

#### Scenario: A person's move of a channel that names a team

- **WHEN** the policy for `stable` names the team `@release` as its approvers, and `chuck`, a member, signs a move of `stable` to a version `beta` held
- **THEN** the move is refused naming `stable` and `@release`, with nothing written or signed and `stable`'s chain unwritten

### Requirement: Serve is not applicable where the clients read files

Each serve scenario SHALL be not applicable to a projection whose
clients read files, which SHALL answer absent naming serving. The
group's scenario "served where the clients read no files" SHALL ask
serve for the rig's request of a version the layout holds, in place of
an address, citing 86 as before.

#### Scenario: The file profile and serve

- **WHEN** the projection group runs over the file profile
- **THEN** each serve scenario is not applicable, and serve answers absent naming serving

### Requirement: The promotion's clauses leave the register

32, 33, 37, 38, 39, 101 and 106 SHALL leave the register in the commit
that cites them (core.33).

#### Scenario: None of the promotion's clauses registered

- **WHEN** the coverage check runs
- **THEN** no register entry names 32, 33, 37, 38, 39, 101 or 106

### Requirement: One layout served from two places answers the same

The projection's group SHALL hold a projection to serve, over the rig's
own request for a version, so that one layout served under one base from
two places answers the same and names neither place (49).

#### Scenario: The rig's request from two places

- **WHEN** a projection that serves renders one set of the rig's artifacts at two places, and serves the rig's request for one version from each under one base
- **THEN** the two responses are the same, and neither names either place

### Requirement: The GitHub release target runs the target group

The target group SHALL run over the GitHub release target, in its own
tests against a scripted GitHub, declaring that its target holds a
marker, the release GitHub marks latest. It SHALL also run by hand
against one repository, under `check-github-release` (93, 119, rule
core.38).

#### Scenario: The scripted GitHub

- **WHEN** the GitHub release target's tests run
- **THEN** the target group passes over the GitHub release target with the scripted GitHub

### Requirement: The store's group lists and removes cache entries

The store group SHALL hold, below its line, scenarios citing 145, 54 and
100: an entry listed with its push moment between the moments before and
after it was made; an entry removed, another entry and an artifact of the
same bytes left; a removal from where the name is not refused; one of an
entry pushed again refused; and a removal of no entry absent. Every store
rig SHALL bind its store for a build profile, the registry's for `moon`
(rule core.33).

#### Scenario: The group over the fake store

- **WHEN** the store group runs over the fake store
- **THEN** every cache scenario passes and names 145 among its clauses

### Requirement: Prune over the fakes

The core's cache group SHALL hold, below its line, scenarios citing 145, 22,
34 and 54: an entry past its time removed and one within kept; one with no
moment removed; the keeping time read at the landed revision; what a newest
landing names kept however old, and what a recent one names; nothing removed
where the newest landings, or one's verdicts, were read as last fetched; and
a version published and promoted read back whole after its entries are
removed.

#### Scenario: The cache group over the fakes

- **WHEN** the core's cache group runs over the fakes
- **THEN** every prune scenario passes, and none cites a clause outside Parts A and B

### Requirement: The drive store's group holds the records

The drive store's group SHALL hold a drive store to its records: a publish, a
report, a refusal and a policy each answered held and read back as
given, a record given twice held once, a policy held once only where
its branch's newest declares the same, the publishes of one component answered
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

- **WHEN** a drive store holding no policy records one declaring no installation and no channel
- **THEN** the record answers held, and the policies are absent

#### Scenario: A bolt's policy landed on main

- **WHEN** a policy A is recorded on `main`, a policy B on `bolt/next`, then B on `main` for two revisions
- **THEN** the policies answer A, the bolt's B and `main`'s B once, in that order

#### Scenario: A branch's first policy that declares nothing

- **WHEN** a policy is recorded on `main`, then on `bolt/next` one that declares nothing and one that declares what `main`'s does
- **THEN** the policies answer `main`'s and the bolt's second, in that order

#### Scenario: What starts a publish recorded and read back

- **WHEN** one policy is recorded for five revisions, whose `[publish]` is none, then `ci`, `kind` and `schedule` in turn, then none again
- **THEN** the policies answer all five in that order, each with its binding as given or none

#### Scenario: A policy recorded as last read

- **WHEN** a policy is recorded and read back, the drive store is made unreachable, and the same policy is recorded again
- **THEN** the record answers held, and the drive store holds the policy twice once it is read again

### Requirement: The policy's move on a publish over the fakes

The policy's move's group, `follow`, SHALL hold the core's `timber
follow` of a version over the fakes, below its marker: a publish that
moves nothing, then the move of `beta` by one of its promoters, playing
S3 (32, 33, 39, 125, 131); and a version wanting a claim each version
requires, which moves nothing and is recorded, playing S5 (9, 28)
(`publish-offers-only-what-the-verdicts-name-and-moves-nothing`).

#### Scenario: Nothing moves before the policy's move

- **WHEN** the suite publishes a version over the fakes and runs no `timber follow`
- **THEN** the fake drive store and the fake store record no promotion and no append, and `beta` is empty (`the-core-starts-nothing-after-an-offer-or-a-landing`)

#### Scenario: S3, a version a publish offered moves beta

- **WHEN** the suite publishes a version whose index carries every claim each version requires and every claim the policy for `beta` requires, each artifact's provenance made by `ci` in a run on the governed branch at the version's revision, then runs `timber follow` of it on a host signing as `ci`, one of `beta`'s promoters, in a run on that branch
- **THEN** the drive store's append comes before every store write, `beta`'s chain holds one promotion signed by `ci`, naming its asker `ci` and its cause the publish, the version's revision and the index its name resolved to, the claim is attached to that index and `beta`'s name resolves to it, every digest is as the publish answered, and no acceptance is attached anywhere

#### Scenario: S5, a version wanting a claim each version requires

- **WHEN** a version whose carried verdict was signed by a signer the policy does not name is published, and `timber follow` of it is run by one of `beta`'s promoters
- **THEN** `beta` does not move, the answer refuses `beta` naming the required verdict and the first artifact, the fake drive store records a refusal of the act `promote` naming `beta`, nothing is signed, appended or attached, and the version reads back by digest as it was offered

### Requirement: S9 over the fakes

The policy's move's group SHALL play S9 over the fakes: a build host's
key that offers a version moves no channel, by its publish, by `timber
follow` or by `timber promote`, each move refused naming who may sign
before anything is signed, and what it offered stays readable by digest
(9, 20, 32, `offering-is-never-trusting`). The apply group SHALL play
its part at an apply.

#### Scenario: A publish alone

- **WHEN** a build host publishes a version over the fakes
- **THEN** the answer offers the version, names no gate and moves no channel, and the fake drive store records no append

#### Scenario: A build host's key runs the policy's move

- **WHEN** a host signing as `box`, the build host's key and none of `beta`'s promoters, runs `timber follow` of a version it offered
- **THEN** `beta` is refused naming `box` and `beta`'s promoters, nothing is signed, appended or attached, and the fake drive store records a refusal of the act `promote` naming `beta`

#### Scenario: A build host's key asks a person's move

- **WHEN** a host signing as `box` promotes `stable`, whose policy names no approvers and lets `desk` alone sign a person's move of it, to the version `box` offered
- **THEN** the promotion is refused naming `box` and `desk`, nothing is signed or appended, and the version reads back by digest as `box` offered it

### Requirement: The one judgment over the fakes

The checks' group, `check`, SHALL hold over the fakes, below its marker,
the one judgment that `timber follow`, `timber promote` and apply each
call: the channel's policy read at the landed head (107); the claims,
the landing and the policy alone (29); a version counted or refused
whole (28); each artifact judged by its making against the claims each
version requires, then the channel's (28, 134); and a rebuild counted,
never made (30).

#### Scenario: The policy at the landed head

- **WHEN** a version is published, the branch then lands a policy whose claims for `beta` add a review the version lacks, and a move of `beta` to the version is checked
- **THEN** it is refused naming the review and the later revision as the one it read, and every ask of the fake policy after the publish is at that revision, but the ask for acceptance and the ask for the declarations beside it, which are at the version's own

#### Scenario: Judged by the claims, the landing and the policy alone

- **WHEN** a move of `beta` to a version is checked
- **THEN** the fake store is asked for the index and the claims on each digest and never for an artifact's bytes, the fake drive store is asked for the version's record alone, and no other seam but the landing, the policy and the signer is asked

#### Scenario: One artifact wanting refuses the version

- **WHEN** a version names two artifacts, the second lacking a claim each version requires, and a move to it is checked
- **THEN** it is refused naming the second artifact and that claim, and nothing is signed, appended or attached

#### Scenario: The claims each version requires come before the channel's

- **WHEN** a version lacks one claim each version requires and one the policy for `beta` requires, and a move of `beta` to it is checked, then checked again once the first claim is attached
- **THEN** the first check is refused naming the claim each version requires, and the second naming the claim `beta` requires

#### Scenario: Each artifact by its making

- **WHEN** the claims each version requires ask the landing's verdict of built artifacts alone and the publisher's provenance of every artifact, a version's notes carry that provenance and no verdict, and a move to the version is checked, then checked again where the store that the version's record names answers no claim of the notes' provenance
- **THEN** the first check counts the version, and the second is refused naming the notes and the publisher's provenance

#### Scenario: An independent rebuild

- **WHEN** the policy for `beta` requires a rebuild by a signer other than the offering one, and a move of `beta` is checked with the offering host's rebuild attached, then again once a second signer's matching rebuild is attached
- **THEN** the first check is refused naming the rebuild, the second counts the version, and no check made a rebuild

#### Scenario: One judgment for three callers

- **WHEN** a version lacks one claim the policy for `beta` requires, `beta` is moved to it by `timber follow` and by `timber promote`, and an installation on `beta` is applied with its chain's head naming the version
- **THEN** each is refused naming the same artifact and the same claim, and nothing is signed, appended or applied

### Requirement: A move's signer and where it moves from over the fakes

The checks' group SHALL hold over the fakes each move's signer to the
list its kind names: a `ci` move to the channel's promoters with a cause
that fits how the channel moves; a `person` move to its approvers, or
where it names none to the signers the policy lets claim a promotion;
and each move to start where its
predecessor moved to (9, 32, 35, 105,
`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`).

#### Scenario: Each kind counted through its own list

- **WHEN** the policy for `beta`, which follows each publish, names `ci` as its promoter and `desk` as the one member that may sign a person's move of it, and four heads of `beta` are each checked: signed by `ci` asking `ci` for a publish, by `desk` asking `person`, by `ci` asking `person`, and by `desk` asking `ci` for a publish
- **THEN** the first two count, and the last two are each refused naming the signer and the list its kind names

#### Scenario: A move that does not fit how the channel moves

- **WHEN** a head of `beta`, which follows each publish, is signed by `ci` asking `ci` for the reports, and a head of `second`, which an `after` makes, is signed by one of its promoters asking `person`
- **THEN** the first is refused naming its cause and how `beta` moves, and the second naming its signer and `second`

#### Scenario: The policy's move of a manual channel

- **WHEN** a head of `stable`, manual, is signed by one of its promoters asking `ci` for a publish
- **THEN** it is refused naming its cause and that `stable` is manual

#### Scenario: Where a move moves from

- **WHEN** a head of `stable` names an index it moves from other than the one its predecessor moved to, and the first move of another chain names an index it moves from
- **THEN** each is refused naming the index it should move from, or none, and the one it names

### Requirement: The register after the policy's move

No scenario SHALL cite 25, 26, 27, 94, 95, 96, 108 or 130, which the
gate's scenarios cited and no move exercises
(`a-channel-move-is-signed-by-whoever-makes-it`). Each SHALL be in the
register, pending, naming that claim and why no scenario exercises it,
in the commit that takes the gate's group away, and 28, 29, 30, 107 and
134 SHALL be cited by the checks' group (rule core.33).

#### Scenario: The coverage check after this change

- **WHEN** the coverage check runs
- **THEN** 25, 26, 27, 94, 95, 96, 108 and 130 are cited by no scenario, the policy's group included, and are pending, each naming `a-channel-move-is-signed-by-whoever-makes-it` with its reason; 28, 29, 30, 107 and 134 are cited by the checks' group; no group is named `gate`; and the check passes

### Requirement: The suite's groups each end at a marker

The suite SHALL hold its scenarios in groups: one per seam of Part B,
one for the binding, and one per part of the core (version, publish,
verify, status, surfaces, follow, check, promotion, cache, record,
layouts). Each group SHALL end at a marker, and a later unit SHALL add
its scenarios below its group's marker and change no scenario above it.
A group with nothing yet SHALL exist with its marker.

#### Scenario: The policy's move's group and the checks' group

- **WHEN** the groups `follow` and `check` are listed
- **THEN** each has its marker in place, below `follow`'s are the scenarios playing S3, S5 and S9, below `check`'s are the one judgment's, between them they cite 28, 29, 30, 107 and 134, and none cites 25, 26, 27, 94, 95, 96, 108 or 130

#### Scenario: Every seam has a group

- **WHEN** the suite's groups are listed
- **THEN** there is one for each of the store, the build, the landing, the signer, the policy, a projection, a target and the drive store

### Requirement: The channels the policy gives and makes, over the fakes

The policy's move's and the promotion groups SHALL hold the core to the
channels the policy gives and makes: `timber follow` moving each auto
channel of the published component alone, one bound to another only to
what its bound channel held and after it, reading no channel from the
policy file, a prerelease moving only those that take prereleases (125,
131); and a person's move counted through the members that may claim a
promotion, none where the channel names teams (32, 33).

#### Scenario: beta of one component

- **WHEN** the fake policy lists `beta` of `lib` and of `web`, both auto, and `timber follow` is run for a version of `lib` a publish offered
- **THEN** `beta` of `lib` moves and `beta` of `web` does not, and the drive store holds one chain

#### Scenario: An auto channel bound to another

- **WHEN** the fake policy lists `beta` auto, `next` auto and bound to `beta`, and `stable` manual and bound to `beta`, and `timber follow` is run for a version a publish offered
- **THEN** `beta` moves, then `next` moves to the same index, and `stable` does not move and is not answered

#### Scenario: stable promoted by a signer the policy lets claim a promotion

- **WHEN** the policy for `stable` names no approvers and lets `desk` alone claim its promotion, and in one world a host signing as `desk` and in another one signing as `laptop` promotes a version `beta` has held
- **THEN** the first moves `stable` with a claim naming its asker `person`, and the second is refused naming `laptop` and `desk` with nothing appended

#### Scenario: A prerelease and the channels that follow

- **WHEN** the fake policy lists `edge` auto with prereleases and `nightly` auto with releases alone, and `timber follow` is run for a prerelease a publish offered
- **THEN** `edge` moves and `nightly` does not, and no acceptance is attached to the version

#### Scenario: An asker the approvers do not name

- **WHEN** the policy for `next` names `ci` as its promoter and no approvers, letting `desk` alone sign a person's move of it, and a host signing as `ci` promotes a version
- **THEN** the promotion is refused naming `ci` as the signer and `desk`, with nothing signed or appended

### Requirement: A move's run and the version's build record over the fakes

The checks' group SHALL hold over the fakes, below its marker, a `ci`
move counted only where it was made in a run on the governed branch and
each artifact carries a promoter's provenance made in such a run at the
version's revision, a `person` move made in a run refused, and a move
told before it is appended, nothing appended for one refused (9, 13,
32, `a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: A policy's move by a key, or on another branch

- **WHEN** the fake signer scripts `ci` as signing in no run, and a `ci` head of `beta` it signed is checked, then scripts it as signing in a run on `dev` and a second head is checked
- **THEN** each is refused naming `ci`, the governed branch and where the move was made, and nothing is applied

#### Scenario: A version built elsewhere

- **WHEN** `ci` signs in a run on the governed branch, and a version whose notes carry provenance from `box`, a key, is moved by `timber follow`, then a version whose provenance `ci` made at another revision
- **THEN** each move is refused naming the first artifact wanting and why, and nothing is signed or appended

#### Scenario: A person's move by main's CI job

- **WHEN** `stable` names no approvers, `ci` and `chuck`, a member, may claim a promotion, `ci` signs in a run on the governed branch, and a `person` head of `stable` signed by `ci` is checked
- **THEN** it is refused naming `ci` and `chuck` as who may sign a person's move of `stable`

#### Scenario: A member's person's move made in a run

- **WHEN** the fake signer scripts `chuck`, who may sign a person's move of `stable`, as a member signing in a run on the governed branch, and a `person` head of `stable` signed by `chuck` is checked
- **THEN** it is refused naming `chuck` and the run

#### Scenario: Told before it is appended

- **WHEN** a host signing as `ci` runs `timber follow`, and the fake signer tells the move's own signature as made in a run on `dev`
- **THEN** `beta` is refused once the move is signed, the fake drive store records no append and a refusal of the act `promote`, and the store's name `beta` is not moved

### Requirement: The register after the workflow identity

142 SHALL be cited by the signer's group and SHALL leave the register in
the commit that adds its scenario. 143 SHALL be cited by the signer
group's scenario of a domain that the policy does not pin, which the rig
of a person's key plays, and SHALL be in no register (rule core.33).

#### Scenario: The coverage check after this change

- **WHEN** the coverage check runs
- **THEN** 142 and 143 are cited by the signer's group and neither is in the register, and the check passes

### Requirement: The layouts' group holds a claim that is no promotion's to admit nothing

The layouts' group SHALL hold over the fakes, below its marker, that a
claim of the promotion's kind whose body is not a promotion's satisfies no
promotion a layout's policy requires, and that a promotion by the same
signer does (47, 9).

#### Scenario: A claim that is no promotion's over the fakes

- **WHEN** the fake policy answers a given policy for layouts requiring a promotion by `ci`, and two pinned versions' indexes carry a promotion by `ci` naming `ci` as its asker's kind, and a claim of the promotion's kind by `ci` whose body is not a promotion's
- **THEN** the first is held under the consumer's given, and the other is refused naming the promotion as the claim found wanting

### Requirement: The publish group holds the publish's link

The publish group SHALL hold publish, over the fakes and below its
marker, citing 7, 11, 78 and 144, to signing one link about each
version's index in the publishing host's identity, naming the landed
revision and each verdict's digest, attached before any name is made,
recorded whole with the version's publish, and signed once for one
signer's repeat.

#### Scenario: A version's link

- **WHEN** a world's landing records two verdicts for the landed revision, and it is published as `0.2.0`
- **THEN** `0.2.0`'s index carries one link by the publishing host, naming the revision and both verdicts' digests, attached before the first artifact's name; the fake drive store's publish of `0.2.0` holds that link byte for byte; and the answer names it

#### Scenario: A landing with no verdict

- **WHEN** a world whose landing records no verdict is published
- **THEN** the index carries one link naming the revision and no verdict

#### Scenario: The same revision again

- **WHEN** a revision is published twice by one host
- **THEN** the fake signer signs no link for the second, the index carries one link, and both answers name it

### Requirement: The drive store's group holds each publish's link

The drive store's group SHALL hold a drive store, citing 60, 61 and 63, to
answering a publish recorded with its link with that link byte for byte,
and one recorded with none with none, and to holding a publish once by
its component and version whatever link a later record of it carries.

#### Scenario: A publish's link read back

- **WHEN** a publish of `0.2.0` of `lib` with its link and a publish of `0.1.0` of `lib` with none are recorded, and the publishes are asked
- **THEN** `0.2.0` is answered with its link byte for byte, and `0.1.0` with none

#### Scenario: A publish recorded again with another link

- **WHEN** a publish of `0.2.0` of `lib` is recorded with one link and then with another
- **THEN** both answer held, and one publish of `0.2.0` is answered, with the first link

### Requirement: The record's group rebuilds each link

The record's group SHALL hold a rebuild, citing 63 and 144, to recording
each publish with the first link the store holds beside its index made
for the tag's revision, none where it holds none, and to answering held
a publish the drive store holds with no link.

#### Scenario: A link rebuilt

- **WHEN** a version is published, the drive store's record is deleted, and the record is rebuilt
- **THEN** the drive store holds the version's publish with its link byte for byte as before the deletion

#### Scenario: A publish held with no link

- **WHEN** the drive store holds a version's publish with no link, its index carries one, and the record is rebuilt
- **THEN** the publish is answered held, and the drive store's publish still holds no link

### Requirement: 144 leaves the register

144 SHALL be cited by the publish group's link scenarios and SHALL NOT
be in the register. 141 SHALL stay in the register, pending on
`every-claim-takes-the-catalogued-kind-that-carries-it`, its reason
naming the publish's link, in-toto's Link, among the kinds that move to
their catalogued types.

#### Scenario: The coverage check after this change

- **WHEN** the coverage check runs
- **THEN** 144 is cited by the publish group and pending in no entry, 141 is cited by no scenario and pending naming the link among its kinds, and the check passes

### Requirement: A person's move asked and recorded over the fakes

The promotion group SHALL hold over the fakes a person's move asked,
which signs, appends and attaches nothing, then signed by a member the
fake signer scripts and recorded, the envelope appended as made before
the store is written (33, 39, 101); and a signed move whose predecessor
is no longer the head, refused naming the head with nothing appended
(35, 105). Each scenario SHALL cite the clauses it exercises.

#### Scenario: Asked, signed and recorded

- **WHEN** a move of `stable` is asked over the fakes, the fake signer signs the answered move as `chuck`, scripted as a member, and the signed move is recorded
- **THEN** the ask asked the drive store and the store to write nothing; the record's append comes before every store write, and the chain's head is the envelope `chuck` signed, unchanged

#### Scenario: Recorded after another move

- **WHEN** two moves of `stable` are asked from one head, each signed by a member, and both are recorded in turn
- **THEN** the first moves `stable`, and the second is refused naming the first as the head, with nothing appended

### Requirement: A person's move signed by no member over the fakes

The promotion and apply groups SHALL hold over the fakes a person's
move signed by an identity the fake signer tells as no member, refused
at its record and at an apply of an installation on its channel, naming
the signer, with nothing appended and the target asked nothing (9, 32,
`only-the-gate-accepts-or-promotes`).

#### Scenario: A key's person's move recorded

- **WHEN** a move of `stable` is asked over the fakes, signed by `desk`, whom the policy lets sign a person's move of `stable` and the fake signer tells as no member, and recorded
- **THEN** the record is refused naming `desk`, saying a person's move is signed by a member, and the drive store is asked to append nothing

#### Scenario: A key's person's move at an apply

- **WHEN** the fake drive store answers `stable`'s chain with a person's move `desk` signed at its head, and an installation on `stable` is applied
- **THEN** the apply is refused naming `desk`, and the fake target is asked nothing

### Requirement: The layouts' group holds a promotion counted as its move

The layouts' group SHALL hold over the fakes, below its marker, citing
47 and 9, that a promotion satisfies a promotion a layout's policy
requires only as each apply counts its move: a `ci` move made in a run
on the branch the sync runs for, with the version's build record, and a
`person` move signed by a member. Each promotion the group attaches to
admit a version SHALL so count
(`a-given-layout-admits-what-a-counted-move-reached`).

#### Scenario: A ci promotion counted as its move over the fakes

- **WHEN** the fake policy answers a given policy for layouts requiring a promotion by `main`, the clone is synced for `main`, and four pinned versions' indexes each carry a promotion by `main` naming `ci`: the first made in a run on `main` with `main`'s provenance made in that run on each artifact, the second the same with its artifact carrying no such provenance, the third made in no run, and the fourth made in a run on `dev`
- **THEN** the first is held under the consumer's given, and the other three are each refused naming the promotion as the claim found wanting, the words naming the artifact with no build record, the move made in no run, and the run on `dev`

#### Scenario: A person promotion counted as its move over the fakes

- **WHEN** the fake policy answers a given policy for layouts whose file names `chuck`, a member under `acme`, and `desk`, listed by a host key, for promotion, the fake signer tells `chuck`'s signatures as a member's, and two pinned versions' indexes carry a promotion naming `person`, one by `chuck` and one by `desk`, neither version's artifact carrying a provenance made in a run
- **THEN** the first is held under the consumer's given, and the second is refused naming the promotion as the claim found wanting, the words naming `desk` and that a person's move is signed by a member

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

### Requirement: The policy's group holds each installation's address

The policy's group SHALL hold a policy to carrying each installation's
address as declared, its rig declaring at a landed revision one
installation at an address and one with none, over the fake policy and
over the policy file; its scenario SHALL cite 136.

#### Scenario: Installations at their addresses

- **WHEN** the rig declares `cache`, following `beta` at `https://cache.acme.example`, and `prod`, manual and following `stable`, with no address, at a landed revision
- **THEN** installations answers `cache` at `https://cache.acme.example` and `prod` with no address

### Requirement: The drive store's group holds each installation's address

The drive store's group SHALL hold a drive store to recording each installation's
address with its policy and answering it as recorded, and to writing a
policy again where only an installation's address moved, over the fake
drive store and over timber's store for a drive. Its scenarios SHALL cite 61
and 63, and the one that reads a policy back 60 too.

#### Scenario: A policy's addresses recorded and read back

- **WHEN** a policy declaring `srv` at `https://srv.acme.example` and `desk` with no address is recorded, and the policies are asked
- **THEN** one policy is answered, `srv` at `https://srv.acme.example` and `desk` with no address, as given

#### Scenario: An address moved by a later landing

- **WHEN** a policy declaring `srv` at `https://srv.acme.example` is recorded, and then the same policy for a later revision with `srv` at `https://srv2.acme.example`
- **THEN** the policies answer both, in that order, each with its own address

### Requirement: The drive store's group holds each channel's gate

The drive store's group SHALL hold a drive store to recording each channel's
promotion policy, claims and approvers with its policy and answering
them as recorded, and to writing a policy again where only a channel's
gate changed, over the fake drive store and over timber's store for a drive.
Its scenarios SHALL cite 61 and 63, and the one that reads a policy back
60 too.

#### Scenario: A policy's gates recorded and read back

- **WHEN** a policy declaring `beta`, auto and requiring a verdict of `test` from `landing`, and `stable`, manual, bound to `beta`, requiring that verdict and naming the team `@release` as its approvers, is recorded, and the policies are asked
- **THEN** one policy is answered, each channel with its promotion policy, its claims in order and its approvers, as given

#### Scenario: A gate changed by a later landing

- **WHEN** a policy whose `stable` is manual with the team `@release` as its approvers is recorded, and then the same policy for a later revision with `stable` auto and no approver
- **THEN** the policies answer both, in that order, each with its own gate for `stable`

### Requirement: The publish group holds each channel's gate

The publish group SHALL hold publish, over the fakes and below its
marker, citing 61, 65 and 136, to handing the drive store each channel in
force with its promotion policy, the claims each version requires
followed by its own, and the teams it names as its approvers, and to answering a
channel's policy that cannot be read as the publish's policy while every
component is published.

#### Scenario: A landing's gates recorded

- **WHEN** a world's acceptance requires a verdict of `test` from `landing`, its `stable` is manual, requires a review from `qa` and names the team `@release` as its approvers, and the landed revision is published
- **THEN** the fake drive store records the policy before the version's publish, `beta` auto requiring the verdict, and `stable` manual requiring the verdict and then the review, naming `@release`

#### Scenario: A gate's policy that cannot be read

- **WHEN** the fake policy answers the policy for `stable` unreadable with the words `bad table` each time it is asked, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake drive store holds no policy

### Requirement: The drive store's group holds signed policies

The drive store's group SHALL hold a drive store to its signed policies. A signed
policy recorded SHALL be answered held and read back with its envelope
byte for byte. One given twice SHALL be held once. Two SHALL be answered
in the order recorded. Once the drive store cannot reach its source, they SHALL
be answered as last read. Each scenario SHALL cite the clauses it
exercises (60, 61, 63).

#### Scenario: A signed policy recorded twice

- **WHEN** a signed policy is recorded, then recorded again, and the signed policies are asked
- **THEN** one signed policy is answered, with its revision, its policy digest and its envelope byte for byte

#### Scenario: Two signed policies in order

- **WHEN** signed policies over revisions A and B are recorded in that order
- **THEN** the signed policies answer A, then B

#### Scenario: Signed policies as last read

- **WHEN** a signed policy is recorded and read back, and the drive store is made unreachable
- **THEN** the signed policies answer it as last read, saying when

### Requirement: The counted policy over the fakes

The ledger's and apply's groups SHALL hold over the fakes a change of
`stable`'s approvers that waits. A move that `chuck`, its counted
approver, signs SHALL count, and the answer SHALL name the change. A move
that `alice`, an approver at the head alone, signs SHALL be refused. Once
`chuck`'s signed policy is recorded, `alice`'s move SHALL count. Each
scenario SHALL cite the clauses it exercises (9, 143,
`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

#### Scenario: A change that waits at an apply

- **WHEN** the fake policy sets `chuck` as `stable`'s approver at the first policy and adds `alice` at the head, the fake drive store holds no signed policy, and an installation on `stable` whose head `alice` signed is applied
- **THEN** the apply is refused naming `alice`, `chuck` and the head's revision, and the fake target is asked nothing

#### Scenario: A counted approver's move while a change waits

- **WHEN** the same change waits, and a move of `stable` that `chuck` signed is asked and recorded
- **THEN** `stable` moves, and both the ask's answer and the record's answer name the change that waits

#### Scenario: The change signed, then the move recorded

- **WHEN** `chuck` signs the statement of the change that waits, the signed policy is recorded, and a move of `stable` that `alice` signed is recorded
- **THEN** the drive store holds the signed policy, `stable` moves to the move `alice` signed, and no change waits

#### Scenario: A signed policy by an approver of the head alone

- **WHEN** `alice` signs the statement of the change that waits, and the signed policy is recorded
- **THEN** it is refused naming `alice` and `chuck`, the fake drive store holds no signed policy, and it holds a refusal of the act `policy`

### Requirement: The policy group holds the digests and the first policy

The policy group SHALL hold a policy profile to what a signature of the
policy is over at a revision: the policy's digest, each root with its path
and digest, and the members that may claim a promotion. It SHALL also hold
the profile to the first policy reached from a revision. The group SHALL
run over the fake policy and over the policy file. Each scenario SHALL
cite the clauses it exercises (65, 143).

#### Scenario: What a signature is over

- **WHEN** a rig's policy at a revision names the root `acme` and lists `desk` as a member that may claim a promotion
- **THEN** the profile answers the digest of the policy, `acme` with its path and the digest of its file, and `desk` among the members

#### Scenario: The first policy

- **WHEN** a rig's line holds a first revision that lists no member and a second that lists `desk` as a member that may claim a promotion
- **THEN** the profile answers the second revision as the first policy reached from the head

### Requirement: The policy's group holds the installations each channel's followers see

The policy's group SHALL hold a policy to carrying the installations
each channel's followers see as declared, its rig declaring at a landed
revision two installations of one component and a channel whose
followers see both, over the fake policy and over the policy file; its
scenario SHALL cite 131 and 136.

#### Scenario: Stable's followers see two installations

- **WHEN** the rig declares `production`, following `stable`, and `staging`, following `beta`, with `stable`'s followers seeing `staging` and then `production`, at a landed revision
- **THEN** channels answers `stable` with `staging` and `production`, in that order, as the installations its followers see, and `beta` with none

### Requirement: timber's store for a drive runs the drive store's group

The drive store's group SHALL run over timber's store for a drive, opened
with no backend in a temporary state folder, and every scenario SHALL
pass; its scenarios of a drive store that cannot be reached SHALL run over a
synced drive's store whose sync fails before any connection is made, its
account's key store keeping no key, so the store answers as last read
with the key store's words.

#### Scenario: The drive store's group

- **WHEN** the drive store's group runs over the store `timber_local` in a temporary state folder
- **THEN** every scenario passes, each of a drive store that cannot be reached answered not applicable

#### Scenario: A drive store that cannot be reached

- **WHEN** the drive store's group's scenarios of a drive store that cannot be reached run over the store `timber_d1`, attached through a `host.toml` whose account keeps no key
- **THEN** each passes, a chain read before answered as last read with the words of the store's sync

### Requirement: The publish group holds each policy a landing declares

The publish group SHALL hold publish, over the fakes and below its
marker, citing 57, 58, 61, 65, 131 and 136, to recording the policy the
landed revision declares before any component is published, held once
where the newest declares the same, and to answering it apart: a
policy that cannot be read or recorded stops no component, and a
revision not landed records none.

#### Scenario: A landing's policy recorded

- **WHEN** a world's policy declares `srv` following `beta` and applied by `{ ci = "github-actions" }`, its `[publish]` names `{ kind = "timber/publish" }`, and the landed revision is published
- **THEN** the fake drive store records the policy before the version's publish, naming the revision, `srv`, `beta`, what runs its apply and what starts a publish, and the publish's answer names that policy

#### Scenario: A landing that touched no component

- **WHEN** a revision that touched no component since its last release is published, and its policy declares an installation
- **THEN** the answer names every component unchanged and the policy, and the fake drive store holds the policy

#### Scenario: A policy that cannot be read

- **WHEN** the fake policy answers the installations unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake drive store holds no policy

#### Scenario: A policy the drive store cannot hold

- **WHEN** the fake drive store's record of a policy is scripted unreadable with the words `disk full`, and the landed revision is published
- **THEN** the version is published and its publish recorded, and the publish's policy answers unreadable with `disk full`

#### Scenario: A revision not landed records no policy

- **WHEN** a revision the branch has not landed is published
- **THEN** the fake policy is asked nothing, and the fake drive store records the publish's refusal and no policy

### Requirement: The projection's group holds fetch

The projection's group SHALL hold a projection to fetch, below its
marker, over the rig's own upstream, which the rig serves in its
ecosystem's form: a version the upstream holds is answered with its
bytes, the address read, the upstream's checksum and its metadata; one
it lacks is absent; an upstream that answers an error is unreadable with
its words (84, 58, 59).

#### Scenario: A version the upstream holds

- **WHEN** a projection that fetches is asked to fetch a version the rig's upstream serves
- **THEN** the answer's bytes are the ones served, its checksum the one the upstream gives, and its metadata names the ecosystem, the name and the version

#### Scenario: A version the upstream lacks

- **WHEN** a projection that fetches is asked to fetch a version the rig's upstream does not list
- **THEN** the answer is absent naming the name, the version and the upstream

#### Scenario: An upstream that answers an error

- **WHEN** the rig's upstream answers the listing with a server error carrying the words `upstream down`
- **THEN** the answer is unreadable carrying `upstream down` verbatim

#### Scenario: Every projection runs it

- **WHEN** the projection group runs over the fake projection, the npm and Cargo projections, and the file, image and moon cache profiles
- **THEN** the fetch scenarios pass over the fake, npm and Cargo, and are not applicable to the three profiles, each of which answers absent naming fetching

### Requirement: The store's group holds a name at an artifact

The store's group SHALL hold a store, below its marker, to a name made
from nothing at an artifact's digest, with no index: the name resolves
to the artifact, and a store reading through it answers the artifact,
its bytes and each claim attached to it, byte for byte (3, 8).

#### Scenario: An upstream name at an artifact

- **WHEN** a store puts an artifact's bytes and manifest, attaches a claim to the artifact, and makes `upstream/eco/site@1.0.0` at it from nothing
- **THEN** the name resolves to the artifact, and a read through it answers the artifact, its bytes and the claim as attached

### Requirement: The pull-through cache over the fakes

The layouts' group SHALL hold the core to the pull-through cache over
the fakes, below its marker: the owner's name read first; a pin neither
name holds fetched once from the bound upstream, kept as one artifact,
its fetch claim attached before its upstream name is made, and judged
under the policy for upstream packages; no upstream bound, absent (3,
4, 47, 51).

#### Scenario: A first fetch over the fakes

- **WHEN** a host that binds an upstream for the fake projection's ecosystem syncs a pin the fake store holds under neither name, the fake projection set to serve it there
- **THEN** the projection was asked to fetch it once, the store's record shows the bytes, the artifact and the fetch claim put before the upstream name was made, and the pin is held under the given for upstream packages

#### Scenario: A kept package over the fakes

- **WHEN** the same checkout is synced again
- **THEN** the pin is read through its upstream name, and the projection was asked to fetch nothing

#### Scenario: The owner's name first over the fakes

- **WHEN** the fake store holds the owner's name of a pin and the host binds an upstream
- **THEN** the pin is judged through its index, and neither its upstream name nor the projection's fetch was asked

#### Scenario: No upstream bound over the fakes

- **WHEN** a host that binds no upstream syncs a pin the fake store holds under neither name
- **THEN** the pin is answered absent, the projection was asked to fetch nothing, and the sync answers no refusal

### Requirement: The policy's group holds the policy for upstream packages

The policy's group SHALL hold a policy, below its marker, to the policy
for upstream packages: where the revision's policy writes one, its
claims in order, each asked of the package's artifact, not marked as
given; where it writes none, the given fetch by the signers it lets
claim one, marked as given; each carrying the policy's signers (82,
116, C.10).

#### Scenario: An upstream policy written

- **WHEN** the policy for upstream packages is asked at a revision whose policy requires a fetch by `ci`
- **THEN** it answers that fetch by `ci`, asked of the package's artifact, not marked as given, carrying the policy's signers

#### Scenario: No upstream policy written

- **WHEN** the policy for upstream packages is asked at a revision whose policy lets `box` claim a fetch and writes no policy for upstream packages
- **THEN** it answers a fetch by `box`, marked as given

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

### Requirement: The policy's group holds each installation's rules for agents' acts

The policy's group SHALL hold a policy to carrying each installation's
rules for agents' acts, its rig declaring at a landed revision one
installation whose acts go at once, one whose acts wait on approvers
and an access of their own, and a manual installation that writes no
rules, over the fake policy and over the policy file; its scenario SHALL
cite 136.

#### Scenario: Three installations' rules for agents' acts

- **WHEN** the rig declares `cache`, following `beta`, its agents' acts `auto`; `stage`, following `beta`, its agents' acts `manual`, waiting on `@ops`, with the access `30m`; and `prod`, manual and following `stable`, approved by `@release`, writing no rules for agents' acts, at a landed revision
- **THEN** installations answers `cache` with its agents' acts `auto`, naming no approver and no access; `stage` with its agents' acts `manual`, waiting on `@ops`, with the access `30m`; and `prod` with its agents' acts `manual`, waiting on `@release`, with no access

### Requirement: The policy's group holds each installation's setup

The policy's group SHALL hold a policy to carrying each installation's
setup as declared, its rig declaring at a landed revision one
installation applied in CI with one setup, one with two setups in the
order of their install, and one applied in CI naming none, over the
fake policy and over the policy file; its scenario SHALL cite 136.

#### Scenario: Three installations' setups

- **WHEN** the rig declares `cache`, following `beta`, applied by the CI service `github-actions` with the setup `proto`; `stage`, following `beta`, applied by the CI service `github-actions` with the setup `mise` and then `proto`; and `prod`, manual and following `stable`, applied by the CI service `github-actions` and naming no setup, at a landed revision
- **THEN** installations answers `cache` with the setup `proto`, `stage` with the setup `mise` and then `proto`, and `prod` naming no setup

### Requirement: The cache group holds the carry after a move

The core's cache group SHALL hold, over the fakes, scenarios citing 52,
16 and 58: a publish after a move carrying each entry that a branch's
newest landing names into the bound store, an entry the bound store
holds answered held already with the store left not read, an entry
neither store holds answered not held, and a store left that cannot be
read, or newest landings or verdicts read as last fetched, ending the
publish with that answer, no publish recorded.

#### Scenario: The carry over the fakes

- **WHEN** the core's cache group runs over the fakes
- **THEN** every carry scenario passes, and each names 52 among its clauses

### Requirement: The landing's group holds the results at a revision

The landing's group SHALL hold every landing to answering checks-at with
an empty set at a revision where nothing is recorded, to unreadable where
it was never read and cannot be reached, and to its copy as last fetched
where it reads a remote. It SHALL hold a landing that records verdicts to
answering each result recorded at a revision by its own signer, and none
of the verdicts of the merge that landed it (58, 59, 78, 104).

#### Scenario: A landing that records verdicts

- **WHEN** the group runs over the fake landing and over sluice's landing
- **THEN** each result recorded at a landed revision is answered once, with its check, build identity, outcome and signer, and the merge's verdicts are not among them

#### Scenario: A landing that records none

- **WHEN** the group runs over the plain branch's landing
- **THEN** checks-at answers an empty set, and the recording scenario does not apply

### Requirement: The checks over the fakes judge a required check

The core's check group SHALL hold, over the fakes, that a required check
is met by a pass recorded after the publish, unmet by a pass beside a
failure, and kept by a move that counted it although a failure follows
(9, 43, 91).

#### Scenario: The group over the fakes

- **WHEN** the core's check group runs over the fakes
- **THEN** a channel moves on the later pass, is refused where a failure stands beside it, and an apply after a later failure still counts the version

### Requirement: The policy's moves over the fakes wait on a required check

The core's follow group SHALL hold, over the fakes, that an auto channel
bound to another and requiring a check waits on a publish, naming the
check with no refusal recorded, and moves to the newest version that
meets every check once its result is recorded.

#### Scenario: The group over the fakes

- **WHEN** the core's follow group runs over the fakes
- **THEN** `stable` waits as `beta` moves, then moves with no person's act once the pass is recorded and `timber follow` runs with no version

### Requirement: The landing group holds a landing to its judging revision

The landing's group SHALL hold a landing that names judging revisions to
77 and C.5: a revision the rig lands naming a judging revision answers
landed with that revision, read from the landing and as last fetched,
and a revision not landed names none
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`). For a rig
whose landing names none, such as a plain branch, the scenario SHALL be
not applicable.

#### Scenario: The judging revision as the landing named it

- **WHEN** the rig lands a revision whose landing names the revision before it as its judging revision, and landed is asked of it and of a revision not landed
- **THEN** the first answers landed with the revision the rig named, and the second answers not landed with none

#### Scenario: A landing that names no judging revision

- **WHEN** the group runs over a rig that says its landing names no judging revision
- **THEN** the report names the judging revision as the landing named it not applicable, with the rig's reason

### Requirement: The publish group reads the declarations at the judging revision

The publish group SHALL hold publish, over the fakes and below its
marker, to reading the declarations and the layout policy at the judging
revision that the landing names, and to recording the policy of the
landing's own revision before them
(`a-publish-records-its-landings-policy-after-its-root-and-before-its-components@379bced4f93b`).

#### Scenario: A landing that adds a component

- **WHEN** the landing's revision declares `lib` and `web`, its judging revision declares `lib` alone, and the landed revision is published
- **THEN** the answer holds `lib`'s version alone, its declarations name the judging revision, and the fake drive store records the policy of the landing's own revision before `lib`'s publish

#### Scenario: A judging revision with no policy file

- **WHEN** the judging revision holds no policy file and the landed revision is published
- **THEN** the answer holds no component, its declarations say that the judging revision declares no component, naming the revision and the file it lacks, and the fake drive store records the landing's own policy

#### Scenario: A judging revision whose declarations cannot be read

- **WHEN** the fake policy answers the judging revision's declarations unreadable with the words `bad file`, and the landed revision is published
- **THEN** the answer holds no component, its declarations answer unreadable with `bad file`, and the fake drive store records the landing's own policy

### Requirement: The policy's group holds the workflow's policy

The policy's group SHALL hold a policy to answering what the checkout
declares for timber's workflow, its rig declaring in the checkout, and at
no revision, one binding of a publish, one channel pattern, one installation applied in CI and one
commit of timber's action, over the fake policy and over the policy file;
its scenario SHALL cite 136.

#### Scenario: A checkout's policy at no revision

- **WHEN** the rig's checkout declares a publish started by the scheduler `launchd`, the pattern `alpha/*` moved by `bolt/*`, the installation `cache`, following `beta` and applied by the CI service `github-actions`, and the action's commit `ac1f56638787cfcb935fb41984584ae95ca201f5`, and its landed revision declares none of them
- **THEN** the workflow's policy answers the four, and installations at the landed revision answers none

### Requirement: The policy's group holds a report signer to its installations

The policy's group SHALL hold a policy to the installations its report
signers name: a channel an `after` makes requires each report by the
signers that name its installation and by those that name none, each
answered with its list as written, over the fake and over the policy file
(9, 116).

#### Scenario: A canary's soak by the signers that count

- **WHEN** the policy for `eu`, made by an `after` of `us` that names `soak_time = "1h"`, is asked, where of three report signers `any` names no installations, `job` names `us` and `mac` names `eu`
- **THEN** it requires a soak of `us` for `1h` by `any` and `job`, and not by `mac`

### Requirement: The target's group holds a target to the settings that name outputs

The target's group SHALL ask a target which settings of an installation
name outputs, and SHALL hold its answer to what the target's rig
declares. A rig whose target names no output SHALL declare so, and the
scenario SHALL then hold that the target answers none. A table holding a
key the target does not read SHALL be unreadable naming that key.

#### Scenario: A target whose settings name outputs

- **WHEN** the group runs over a target whose rig declares an installation and its output settings
- **THEN** the target answers those settings, each with whether it is required and the outputs it names, in order by key

#### Scenario: A key the target does not read

- **WHEN** the group asks it of an installation whose table holds a key the target does not read
- **THEN** the target answers unreadable naming that key

### Requirement: Output settings at an apply over the fakes

The apply group SHALL hold the core, over the fakes, to reading each
setting that names an output at the version's judging revision, to
reading it at the landed head where that revision does not declare the
installation with the head's target, and to answering absent where the
version lacks an output so named (`installation-apply`).

#### Scenario: A setting changed after the judging revision

- **WHEN** the group applies a version whose judging revision declares the installation with one output, and the head declares it with two
- **THEN** the fake target is handed the one output, and each other setting as the head gives it

#### Scenario: An installation the judging revision lacks

- **WHEN** the group applies an installation that the judging revision does not declare
- **THEN** the fake target is handed the settings as the head gives them

#### Scenario: An output the version lacks

- **WHEN** the settings handed name an output of which the version's index holds no file
- **THEN** apply answers absent naming the output, the installation and the revision, and the fake target records no apply

### Requirement: The check group holds acceptance to the judging revision

The checks' group SHALL hold each check of a move, over the fakes and
below its marker, to the claims each version requires at the version's
judging revision, with the declarations there, and to each signer's
entry at the landed head for a new move and at the move's revision for
an apply (`each-check-of-a-move-works-out-the-acceptance`).

#### Scenario: An acceptance landed after the version

- **WHEN** a version whose landing names a judging revision is published, the branch then lands an acceptance that adds a review the version lacks, and a move of `beta` to it is checked
- **THEN** the version is counted, and the policy for acceptance and the declarations are asked at the judging revision

#### Scenario: A signer the head drops

- **WHEN** the signer of the version's provenance is dropped at the landed head, after `beta` moved to the version counting it
- **THEN** a new move of `stable` is refused naming the provenance, and an apply of an installation on `beta` hands its target the version

### Requirement: The verify group holds verify to the judging revision and the counting move

The verify group SHALL hold verify, over the fakes and below its marker,
to the policy for acceptance at the version's judging revision, and to
each claim's signer at the revision of the move that counted it.

#### Scenario: A landing that names its judging revision

- **WHEN** a version whose landing names a judging revision is verified
- **THEN** the policy for acceptance is asked once, at the judging revision, and the answer names it

#### Scenario: A dropped signer's claim a move counted

- **WHEN** `beta` moved to a version counting its provenance, and the landed head drops the provenance's signer
- **THEN** verify counts the provenance

#### Scenario: A dropped signer's claim no move counted

- **WHEN** the landed head drops the signer of a version's provenance, and the one promotion of `beta` to it is by no promoter
- **THEN** verify does not count the provenance

### Requirement: The policy's group holds the signers a revision names

The policy's group SHALL hold each policy to the signers its revision
names, each as the claims that name it carry it, over the fake policy
and over the policy file.

#### Scenario: The signers of two revisions

- **WHEN** a rig holds one revision that names two signers and a later one that names the second alone
- **THEN** each revision answers its own signers, and a signer that a claim names is the entry that the claim carries

### Requirement: The landing group holds a landing to the results it names

The landing group SHALL hold a landing that can name signed results to the
results of a new landing, to the landing after it that says nothing, to
its reading of a result's bytes, and to its command, which names the
revision and the check. A rig over a landing that names none SHALL give
its reason, and the group SHALL answer those scenarios not applicable.

#### Scenario: The fake landing

- **WHEN** the landing group runs over the fake landing
- **THEN** each of the four scenarios passes

#### Scenario: A plain branch

- **WHEN** the landing group runs over the branch landing
- **THEN** the four are answered not applicable with the rig's reason

### Requirement: The store group holds a store to its signed results

The store group SHALL hold each store to a signed result that reads back by
its name, that the listing of cache entries answers under its own name, and
that is removed as it was listed, and to a cache entry that takes a later
moment when it is named again where it is.

#### Scenario: The fake store

- **WHEN** the store group runs over the fake store
- **THEN** the four scenarios pass

### Requirement: The landing's group holds an ask for checks

The landing's group SHALL hold every landing to answering an ask for
checks either with each check once, in the order asked, or refused naming
each. It SHALL hold one that runs checks when asked to unreadable where it
cannot be reached, and an ask to change no answer of checks-at (58, 59).

#### Scenario: A landing that runs checks

- **WHEN** the group runs over the fake landing, and over sluice's with a stand-in for its command
- **THEN** two checks asked for are answered in order, checks-at answers as before, and an ask that cannot be made is unreadable

#### Scenario: A landing that runs none

- **WHEN** the group runs over the plain branch's landing
- **THEN** the ask is refused naming each check

### Requirement: The policy's group holds the tools told of each deploy

The policy's group SHALL hold a policy to answering, at a revision and for
the checkout, each tool that is told of deploys with its adapter, its
credential's name and the installations it is told of, and none where the
policy names none, over the fake policy and over the policy file.

#### Scenario: One tool told of one installation

- **WHEN** the rig declares `site/production`, `site/staging` and a tool told of `site/production` alone, with a credential
- **THEN** the policy answers that tool with its credential's name and `site/production` alone, and at a revision that declares no tool it answers none

### Requirement: Telling of a deploy over the fakes

The core's group for apply SHALL hold an apply to telling `started` before
the target is asked and `succeeded` after the report is recorded, to
`failed` where the target fails, and to one answer whether or not a tool
takes anything.

#### Scenario: A deploy told in order

- **WHEN** an apply deploys to an installation that one tool is told of
- **THEN** the fakes record `started`, the target's apply, the report's record and `succeeded`, in that order

#### Scenario: A tool that takes nothing

- **WHEN** the same apply runs with that tool made to fail
- **THEN** the apply's answer and its report are the same, but for the moment of each

### Requirement: An apply hands over the issues, over the fakes

The core's group for apply SHALL hold an apply to handing its target and its
tools the issues that the version's commits name, and to the same answer with
the unread answer in their place.

#### Scenario: One issue

- **WHEN** a commit of the version names `SHOP-142`, and an apply deploys it to an installation that one tool is told of
- **THEN** the fakes record the target's apply and both states with `SHOP-142`

#### Scenario: A commit that the history lacks

- **WHEN** the version's record names a commit that the history lacks
- **THEN** the version is applied, and the fakes record the unread answer in place of the issues

### Requirement: The version before told as inactive, over the fakes

The core's group for apply SHALL hold an apply to telling a tool `inactive` of
the version that the installation ran before, after `succeeded`, and to telling
none at a first deploy.

#### Scenario: A move back

- **WHEN** an apply deploys `0.2.0`, the channel moves to `0.1.0`, and an apply deploys that to an installation that one tool is told of
- **THEN** the fakes record `started` and `succeeded` for the first, and `started`, `succeeded` and `inactive` of `0.2.0` for the second

### Requirement: The trust domain ledger's group

The trust domain ledger's group, `domain`, SHALL hold a ledger to its
contract: entries answered in order from the first, each with its
number and a leaf that two reads give alike; an append after its head
held at the next number; an append after another head refused naming
the head; an empty ledger answering an empty list; and a ledger that
the rig makes unreachable answering unreadable with its words
(`each-principals-key-events-form-their-own-chain`, 58, 59).

#### Scenario: The group over the fake ledger

- **WHEN** the group runs over a rig binding the fake ledger of a trust domain
- **THEN** every scenario runs on a ledger of its own, and each passes

#### Scenario: The group over the store ledger_local

- **WHEN** the group runs over a rig binding the profile of the store `ledger_local` in a folder of the test's own
- **THEN** every scenario passes, the unreachable one by a store that another opening holds past the wait

#### Scenario: A stale head

- **WHEN** two entries are appended each after the same head
- **THEN** the first is held and the second refused naming the first, and entries answers the first alone after the head

### Requirement: The signer group tells a person's signature under a pinned domain

The signer group SHALL hold a scenario of a person's signature told under
the domain that the policy pins and refused under any other, whatever
another system's ledger says of the key, and one of a key revoked after
it signed (143, 9). A rig whose profile verifies under no domain SHALL
report each not applicable, with its reason.

#### Scenario: A domain the policy does not pin

- **WHEN** the rig of a person's key signs a claim with a key that only a domain the listing does not pin holds
- **THEN** verify is refused naming the signers checked

#### Scenario: A key revoked since it signed

- **WHEN** the rig signs a claim as a member, the key is then revoked, and the claim is verified
- **THEN** verify names the member's signer, not expired

#### Scenario: A host key's rig in a domain's scenarios

- **WHEN** the host key's rig runs the signer group
- **THEN** both scenarios are reported not applicable, saying a host key verifies under no domain

### Requirement: The keys' seam has its own group

The suite SHALL hold a group for the keys' seam, run over the fake, the
host's own ledger and the copy of an account's ledger, covering a key
held, revoked and never held; an act for good, waiting, revoked and never
held; an act with no place; and a domain that the host holds no ledger of.

#### Scenario: One group over three rigs

- **WHEN** the group runs over the fake, `ledger_local`'s profile and the account's copy over weir's fake cloud
- **THEN** every scenario passes over each

### Requirement: The core group plays a person's move that waits

The core's group SHALL hold, over the fakes, a person's move recorded that
waits, then counts for good and moves the channel's name; one whose key
was revoked first, signed again by another member; and a signed policy
passed over for its key's revocation.

#### Scenario: A move from waiting to for good

- **WHEN** the fake keys answer a recorded move waiting and then for good, and the move is asked again
- **THEN** the fake store's name moves at the second, and not at the first

### Requirement: The store's group holds the bytes under a digest

The store's group SHALL hold a store to answering, under the digest of an
index, of an artifact and of bytes that it put, bytes that have that digest,
and absent for a digest never put (1, 2, 72).

#### Scenario: The bytes of what was put

- **WHEN** an index, an artifact and bytes are put, and the bytes under each digest are asked
- **THEN** each answer has the digest asked, and a digest never put is answered not held

### Requirement: An apply hands over the proof, over the fakes

The core's group for apply SHALL hold an apply to handing its target and its
tools the version's proof, and to the unread answer in its place where a part
of it cannot be read (`version-proof`).

#### Scenario: A move since the version that runs

- **WHEN** the fake target runs the version before, and an apply deploys the head to an installation that one tool is told of
- **THEN** the fakes record the target's apply and each state with one proof, which holds the head's index, its claims, the move to the version before and the head's own

#### Scenario: Bytes that cannot be read

- **WHEN** the fake store cannot answer the bytes of the head's index
- **THEN** the version is applied, and the fakes record the unread answer in place of the proof

### Requirement: The landing group holds a landing to its recent landings

The landing group SHALL hold a landing that can name signed results to the
recent landings: one after the moment asked is answered with its date and
its results, one before it is not, and one of a deleted branch that another
branch holds is. A rig over a landing that names none SHALL give its reason,
and the group SHALL answer the scenario not applicable.

#### Scenario: The fake landing

- **WHEN** the landing group runs over the fake landing
- **THEN** the scenario passes

#### Scenario: A plain branch

- **WHEN** the landing group runs over the branch landing
- **THEN** the scenario is answered not applicable with the rig's reason

### Requirement: The policy's group holds what starts a publish

The policy's group SHALL hold a policy to answering what starts a publish at the
revision that declares it: each of a CI service, a kind and a scheduler, a build
in AWS with its project and its region, and none at a revision that declares
none. It SHALL run over the fake policy and over the policy file.

#### Scenario: Two revisions

- **WHEN** the rig declares the CI service `codebuild` with a project and a region at one landed revision, and nothing at the one before
- **THEN** the policy answers the three at the first, and none at the other

### Requirement: The drive store's group holds the events of a run

The drive store's group SHALL hold a drive store to recording a start, a begin, an
end, a lapse and an ask and answering them in order for their installation alone,
and to holding a report and its run's end both or neither.

#### Scenario: One run read back

- **WHEN** a start, a begin and a report with its end are recorded for `live`, and a start for `edge`
- **THEN** the events of `live` are the four in that order, and none of `edge`

### Requirement: The apply group holds each run to its start

The apply group SHALL hold an apply, over the fakes, to its begin before each call
of the credentials and the target, to one end on each way out, and to changing
nothing under a start or a begin that does not count
(`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`).

#### Scenario: An apply that can't read its key

- **WHEN** the fake credentials answer unreadable, and the apply runs under a start that counts
- **THEN** the fake drive store holds the start, a begin and an end `unreadable`, and no report

#### Scenario: A start that does not count

- **WHEN** the start named was replaced
- **THEN** no credential is read, the fake target records no call, and no event is written
