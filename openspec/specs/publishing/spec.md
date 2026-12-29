# publishing Specification

## Purpose
How one landed revision becomes a version of each component it
publishes: the landing first, every output ensured and judged, each
artifact packed, put and attested, the index last, and an answer a
program reads.

## Requirements

### Requirement: A publish refuses a revision not landed, before anything else

A publish SHALL ask the landing seam whether the branch has landed the
revision before it reads the policy file, asks the build, packs, puts or
signs anything. A revision the branch has not landed SHALL be refused
naming the branch and the revision, and nothing SHALL be read or offered
(14, core.11).

#### Scenario: A revision the branch has not landed

- **WHEN** a revision the fake landing has not landed on the branch is published
- **THEN** the answer is refused naming the branch and the revision, and the fake build, projections, signer and store record no call

#### Scenario: The landing cannot be read

- **WHEN** the fake landing answers unreadable for the branch and revision
- **THEN** the publish answers that unreadable answer with the landing's words, and nothing is offered

#### Scenario: Not landed as last fetched

- **WHEN** the fake landing answers not landed from its copy as last fetched, with a time and the remote's words
- **THEN** the publish is refused naming the branch, the revision, that time and those words verbatim, saying to ask again, the command line exits as for any refusal, and the fake build, projections, signer and store record no call

#### Scenario: Landed as last fetched

- **WHEN** the fake landing answers landed from its copy as last fetched
- **THEN** the publish goes on as for a revision landed on the remote, and its answer equals that one's

### Requirement: A publish names its components

A publish SHALL publish the one component it is asked for, or, when it
names none, every component a commit since that component's last
release tag touched, and SHALL give no other component a version, an
index or a record (124, core.37). A component it publishes that holds no
version at the revision, and whose paths the landing leaves as a tag's
revision holds them, SHALL be answered unchanged naming that tag, with
nothing claimed or offered.

#### Scenario: Two components, one touched

- **WHEN** a repository declares two components, the commits since their last tags touch only the first, and a publish names no component
- **THEN** the answer holds the first component's version alone, and the store holds no index for the second

#### Scenario: A component nothing touched

- **WHEN** a publish names a component no commit since its last tag touched, and that tag's version is published
- **THEN** the answer says the component is unchanged since its last tag, and nothing is ensured, packed or put

#### Scenario: A component unchanged since its newest prerelease

- **WHEN** a landing after `lib`'s prerelease `lib-v0.1.1-pre.1`, whose version is published, changes only `web`'s paths, and the publish names no component
- **THEN** `lib` is answered unchanged since `lib-v0.1.1-pre.1` and no tag of `lib` is made, and `web` takes the version `web-v0.1.1-pre.1`

#### Scenario: A landing that changes a component after its prerelease

- **WHEN** a landing after `lib`'s prerelease `lib-v0.1.1-pre.1` is a housekeeping commit on `lib`'s paths
- **THEN** `lib` takes the version `lib-v0.1.1-pre.2`

### Requirement: A component is unchanged only since a published version

A component SHALL be answered unchanged since a tag only where the
drive's store holds a publish record of the tag's name and revision,
which no registry is read for, or, holding none, where the bound store
holds the version under its name or its bare tag. Else it SHALL be
refused naming the tag and its revision, the refusal recorded and no
name claimed, and the other components SHALL go on
(`a-published-version-stays-where-it-was-published`,
`a-gate-check-fails-what-it-cannot-read`).

#### Scenario: A newest version published to another registry

- **WHEN** the drive's store holds the publish record of `lib`'s newest tag `lib-v0.1.1-pre.1` at the revision it names, the record names another registry than the bound one, and a landing after it changes only `web`'s paths
- **THEN** `lib` is answered unchanged since `lib-v0.1.1-pre.1`, and its version's name is resolved in no registry

#### Scenario: A record of the tag's name at another revision

- **WHEN** the drive's store holds a publish record of `lib-v0.1.1-pre.1` at another revision than the tag names, and the bound store does not hold the version
- **THEN** `lib` is refused naming `lib-v0.1.1-pre.1` and the revision the tag names

#### Scenario: A newest tag with no record whose version the bound store holds

- **WHEN** the drive's store holds no publish record of `lib`'s newest tag, and the bound store holds its version under its name or its bare tag
- **THEN** `lib` is answered unchanged since that tag

#### Scenario: A newest tag whose version is not published

- **WHEN** `lib`'s newest tag `lib-v0.1.1-pre.1` names a revision whose publish stopped after its claim, so the drive's store holds no record of it and the bound store does not hold its version, and a landing after it changes only `web`'s paths
- **THEN** `lib` is refused naming `lib-v0.1.1-pre.1` and the revision it names, the refusal is recorded, no tag of `lib` is made, and `web` takes its version

#### Scenario: A drive's store that cannot be read

- **WHEN** a landing leaves `lib` as its newest tag holds it, and the drive's store cannot be read
- **THEN** `lib` is answered unreadable with the drive store's words, and its version's name is resolved in no registry

#### Scenario: The version finished at its tag

- **WHEN** the revision `lib-v0.1.1-pre.1` names is published again, and then the landing after it
- **THEN** the first finishes `lib`'s version `0.1.1-pre.1`, and the second answers `lib` unchanged since it

### Requirement: Each output names the projection that packs it

Each output a component declares SHALL name, in the policy file at the
landed revision, the ecosystem of the projection that packs it (C.10).
An output that names none SHALL refuse the component naming the output,
and an ecosystem no projection is bound for SHALL be answered absent
naming it, before the build is asked anything.

#### Scenario: An output with no projection

- **WHEN** a component declares an output the policy file names no projection for
- **THEN** the publish of that component is refused naming the output, and the fake build records no call

#### Scenario: A projection not bound

- **WHEN** an output names an ecosystem the binding holds no projection for
- **THEN** the publish of that component is absent naming the ecosystem, and the fake build records no call

### Requirement: Every output is ensured in one asking and its outcome read

Where the landing carries no verdicts for the revision, a publish SHALL
ask the build seam to ensure every output the component declares in one
asking, then read each output's build identity, outcome and files,
before anything is packed. An output the build could not make SHALL
refuse the version whole, naming each such output (74, 75, 16). Where
the landing carries verdicts, the publish SHALL ask no ensure and no
report.

#### Scenario: One asking for every output

- **WHEN** a component declaring two outputs is published from a landing with no verdicts
- **THEN** the fake build records one ensure naming both outputs, then a report of each, before any pack

#### Scenario: An output the build could not make

- **WHEN** the landing carries no verdicts, and the fake build cannot make one of a component's two outputs
- **THEN** the publish is refused naming that output, and nothing is packed or put

#### Scenario: The cache filled before the asking

- **WHEN** a landing with verdicts is published and the store holds the cache entry of each output's build identity
- **THEN** each entry's render into the checkout precedes the restore of its output, and the fake build records no ensure and no report

### Requirement: An output is a pass only by the build and the landing together

Where the landing carries no verdicts for the revision, an output SHALL
be a pass only where the build reports a pass. Where it carries verdicts,
an output SHALL be a pass only where a verdict of its task, the check the
policy names for it, passes, and its build identity SHALL be that
verdict's (111). A version any of whose outputs is not a pass SHALL be
refused whole, naming the output, with nothing offered (16).

#### Scenario: The build reports a failure

- **WHEN** the landing carries no verdicts and the fake build reports one output's outcome as a failure
- **THEN** the publish is refused naming that output and its outcome, and the store records no put

#### Scenario: Only a failing verdict names the build

- **WHEN** the landing carries verdicts and the only verdict of an output's task failed
- **THEN** the publish is refused naming that output and the failed verdict's build identity, and nothing is offered

#### Scenario: A landing with no verdicts

- **WHEN** the landing carries no verdicts for the revision and the build reports every output a pass
- **THEN** the publish offers the version, and each provenance claim carries no verdict (S13)

#### Scenario: Two passing verdicts of one task

- **WHEN** the landing carries two passing verdicts of an output's task, naming two build identities
- **THEN** the output's build identity is the one the first of them names, in the landing's order

### Requirement: An output no verdict names is refused naming both

Where the landing carries verdicts for the revision, an output whose task
no verdict of the landing is of, or that the policy names no task for,
SHALL be refused, naming the output, its task where it has one, and every
check the verdicts are of, and nothing of the version SHALL be offered
(15, I3).

#### Scenario: A build the landing never checked

- **WHEN** the landing's verdicts are of `test` alone, and an output's task is `site:make`
- **THEN** the publish is refused naming the output, `site:make` and `test`, and the store records no put

#### Scenario: An output with no task

- **WHEN** the landing carries verdicts, and the policy names no task for an output
- **THEN** the publish is refused naming the output and the checks the verdicts are of, and the store records no put

### Requirement: The name is claimed after the outputs are judged and before anything is packed

A publish SHALL claim the version's name only after every output is
ensured or restored and judged, and before any output is packed, so a
version refused for its outputs claims no name, and no build is handed
the version (22, core.12, core.13).

#### Scenario: A refused version claims nothing

- **WHEN** a publish is refused because an output is not a pass
- **THEN** no tag of the version's name exists in the local or the shared history

#### Scenario: The claim before the first pack

- **WHEN** a version is published
- **THEN** the tag of its name exists before the first pack is asked, and no ensure, report or restore the fake build records names a version

### Requirement: Each artifact is packed, put and checked by its digest

Each output SHALL be packed with the version by its projection, its
bytes put in the store, and its metadata put as an artifact naming
those bytes (84, 66, 67). A store that answers a digest for the bytes
other than the bytes' own SHALL be refused naming both, and the publish
SHALL stop before the index (2, core.5).

#### Scenario: Two artifacts put

- **WHEN** a component with two outputs is published
- **THEN** the store holds each output's packed bytes under their own digest and an artifact for each naming its ecosystem, name and the version

#### Scenario: A store that names bytes wrongly

- **WHEN** the store answers put-bytes with a digest that is not the digest of the bytes put
- **THEN** the publish is refused naming both digests, and no index is put

### Requirement: Each artifact carries one provenance claim in the host's identity

Each output's artifact SHALL be attached one provenance claim, signed in
the identity of the party running the publish, naming the artifact's
digest, the revision, the output and the output's build identity (11,
13, 79, core.8, core.9). The version's notes carry a provenance claim of
their own, naming no build (134). Where no identity is at hand, the
publish SHALL stop before the index and answer absent naming the signer
(17).

#### Scenario: A provenance claim attached

- **WHEN** a version is published
- **THEN** claims-of each output's artifact digest answers one provenance claim signed by the host's signer, naming the revision and the output's build identity

#### Scenario: No identity at hand

- **WHEN** the fake signer has no identity at hand
- **THEN** the publish answers absent naming the signer, and no index is put and no version's name moved

### Requirement: The landing's verdicts are carried as made

A provenance claim SHALL carry each verdict of the landing that names the
artifact's build identity, but an earlier pass that no listed signer
replayed. Each envelope SHALL be byte for byte as the landing recorded it,
with every signature and key id it holds. The claim SHALL say where it was
found: the landing, the revision it was asked for, and where the landing says
it found the verdict. timber SHALL never re-sign another party's verdict as
its own (12, core.8, C.5).

#### Scenario: A verdict carried byte for byte

- **WHEN** a version is published from a revision the landing recorded two verdicts for, both naming the build identity of one output
- **THEN** that output's provenance claim carries both verdicts' envelopes byte for byte with the landing named as where they were found, and no envelope the store holds is signed by the host over a verdict's payload

#### Scenario: Where the landing found it

- **WHEN** the landing answers a verdict found in an earlier run's record
- **THEN** the provenance claim that carries it names that record as the landing named it

### Requirement: Attestations are held beside their digest

Every claim a publish makes SHALL be attached to the digest it is about
in the store the artifact is offered to, and kept nowhere apart from
that digest (8, core.27), but for the publish's link, which the
drive store's record of the publish also carries whole
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: Nothing attested elsewhere

- **WHEN** a version is published
- **THEN** every envelope the publish signed is answered by claims-of the digest it names as its subject, and the host's record holds no envelope but the link, byte for byte the one claims-of the index answers

### Requirement: The index is offered last, then the version is named

The index SHALL be put only after every artifact it names is put and its
claims attached. The publisher's layout-policy claim, where one is
attached, SHALL be attached next; then each artifact's name SHALL be
made at the index's digest; and only then SHALL the version's name be
moved in the store from nothing to the index's digest. A version exists
only once its index is held, and a publish that stops before its index
has published nothing (6, 17, 113, 138, core.12, core.6).

#### Scenario: The order of puts

- **WHEN** a component with two outputs is published
- **THEN** the fake store records both artifacts and their attachments before the index, the index before either artifact's name, and both artifacts' names before the version's name

#### Scenario: A stopped publish

- **WHEN** a publish stops after one artifact is put
- **THEN** no index is held, the version's name and every artifact's name resolve to nothing, and the host's record holds no entry for the version

### Requirement: A second publish of a revision ends at the same index

A publish of a revision whose version's name already names an index,
or for a declared component whose bare tag does, as a publish before
version names carried their component left it, SHALL compare each packed
artifact's digest with the one the index names for that ecosystem name.
All the same, it SHALL attach the layout policy and the link where the
index lacks them, make each artifact's name the store lacks at it, write
nothing else, and answer the same index (5, 18, 113, 138, 144, S2).

#### Scenario: The same revision again

- **WHEN** a revision is published twice with projections that pack the same
- **THEN** the second answer names the same index and digests, and the store, the history and the host's record hold after it exactly what they held before it

#### Scenario: A version named before its artifacts were

- **WHEN** the store holds a version's index and its tag but no artifact's name, no layout-policy claim and no link, as a publish before this change left it, and the revision, whose file writes a policy for layouts, is published again
- **THEN** the layout-policy claim and the link are attached to that index, each artifact's name is then made from nothing at it, nothing is put, and the answer names the same index

#### Scenario: A projection that packs differently

- **WHEN** a revision is published twice and the fake projection packs different bytes the second time
- **THEN** the second publish is refused naming the artifact, the digest the index names and the digest packed now, the store records no put and no name, and the version's name still names the first index

### Requirement: A publish whose record is not kept says that its version is out

A publish names its version before it hands the drive store the version's
record. Where the drive store cannot be read for that record, the
component's answer SHALL be unreadable with the drive store's own words,
and SHALL say that the version is published, that its record is not kept,
and the one command that records it: `timber publish` of the same revision,
with the branch, the component and the drive that the asker named.

#### Scenario: The drive store is held as a publish records

- **WHEN** `lib` is published and another command holds the drive's store past the record's wait
- **THEN** the version's name is at its index, and the answer is unreadable, saying that `lib` 0.2.0 is published, that its record is not kept, and the `timber publish` command that records it

#### Scenario: The command the answer names

- **WHEN** that command runs once the store is free
- **THEN** the drive store holds one record of the version, at the same index

### Requirement: A publish answers what a program reads

A publish SHALL end with an answer readable by a program that names, for
each component, the version, the tag, the revision, the index's digest,
each artifact's digest, ecosystem, name and store name, whether its
projection promises the same bytes again, and each claim with its kind,
its signer, its envelope's digest and the digest it is attached to; and,
where the index names notes, the notes' digest, their bytes' digest,
their claim and their text (19, 57, 134, 138).

#### Scenario: The answer names every digest

- **WHEN** a component with two outputs is published and its answer is read as JSON
- **THEN** it names the index's digest, the version, both artifacts' digests, ecosystem names and store names, and for each artifact the provenance claim's envelope digest and the artifact digest it is attached to, each equal to what the fake store holds

#### Scenario: The answer shows the notes

- **WHEN** a version is published and its answer is read as JSON and as text
- **THEN** the JSON names the notes' digest, their claim's envelope digest and their text equal to the bytes the fake store holds, and the text answer prints the notes beneath the version's line

### Requirement: A publish offers and does nothing more

A publish SHALL never accept, promote, move a channel or reach a target,
SHALL tell nothing of what it offered, and SHALL move no name in the
store but its version's and its artifacts' names (20, 138, core.10,
I2). A channel that follows each publish moves only at the policy's
move, a step of its own after the publish
(publish-offers-only-what-the-verdicts-name-and-moves-nothing).

#### Scenario: No channel moved

- **WHEN** a version of two artifacts is published with a target and a drive store bound
- **THEN** the fake drive store and the fake target record no call, and the fake store records three names made, the two artifacts' and the version's

#### Scenario: A following channel stays where it was

- **WHEN** a version is published in a repository where `beta` follows each publish
- **THEN** `beta`'s chain holds no new promotion, the store's name `beta` is not moved, and no claim but the publish's own is attached to the index

### Requirement: The index carries the publisher's layout policy

Where the publishing repository's file writes a policy for layouts at
the judging revision the landing names, or at the landed revision where
it names none, a publish SHALL sign it as a layout-policy claim about
the index, in the identity of the party running the publish and naming
the landed revision, and attach it to the index after the index is put
and before any artifact's name or the version's name is made (113, 8,
138, core.8, core.9).

#### Scenario: A publish under a policy for layouts
- **WHEN** a revision whose policy file declares a policy for layouts is published
- **THEN** the index carries one layout-policy claim by the publishing host naming the revision and the claims that policy requires, attached before the first artifact's name was made

#### Scenario: A publish with no layout line
- **WHEN** a revision whose policy file lists a signer that may claim a promotion and no `[layout]` is published
- **THEN** the index carries no layout-policy claim, and the given is left for a consumer to lay beneath itself

#### Scenario: A publish with no policy file
- **WHEN** a revision whose tree holds no policy file is published
- **THEN** the index carries no layout-policy claim, and the given is left for a consumer to lay beneath itself, and the publish answers as before

#### Scenario: A repeat publish
- **WHEN** the same revision is published again and ends at the same index
- **THEN** the index still carries one layout-policy claim

#### Scenario: A layout line that the landing adds
- **WHEN** a landing adds a `[layout]` line, its judging revision writes none, and the landing is published
- **THEN** the index carries no layout-policy claim

### Requirement: Each artifact is named by its ecosystem, its name and its version

A publish SHALL make, for each artifact of the version, the store name
`artifact/<ecosystem>/<name>@<version>` at the index's digest, made from
nothing and spelled from the artifact's metadata alone, naming no host,
store, component, prefix or repository (138, 3, 49, core.18).

#### Scenario: Two artifacts named

- **WHEN** a component whose two outputs pack as `eco` artifacts `site` and `cli` is published at version 1.3.0
- **THEN** the store's names `artifact/eco/site@1.3.0` and `artifact/eco/cli@1.3.0` each resolve to the index's digest, beside the version's tag at the same digest

#### Scenario: A consumer finds the artifact by name and version alone

- **WHEN** the name `artifact/eco/site@1.3.0` is resolved and the digest it names is read
- **THEN** the read answers an index naming one artifact of ecosystem `eco`, name `site` and version 1.3.0, and the claims attached to that index are read from it

#### Scenario: The same name for every publisher

- **WHEN** one revision is published by two hosts whose bindings name different stores
- **THEN** each store holds the artifact under the same name, which holds neither store's name nor the component's prefix

### Requirement: Every artifact name is read before any is made

A publish SHALL resolve every artifact name of the version before it
makes any. A name already at this index SHALL be left as it is. A name
at another digest SHALL refuse the version, naming the name, the digest
it is at and this index, and no name SHALL be made (70, 109, core.6).

#### Scenario: A name another index holds

- **WHEN** a store already names `artifact/eco/site@1.3.0` at another index and a component packing `site` at 1.3.0 is published
- **THEN** the publish is refused naming the name, the other index's digest and this index's, no artifact name is made, the version's tag is not made, and the store is asked to move no name

#### Scenario: A name already at this index

- **WHEN** a publish stopped after making one artifact's name, and the revision is published again
- **THEN** that name is not moved again, the other artifact's name is made from nothing, and the version's tag is made last

#### Scenario: A make refused by the store

- **WHEN** the fake store refuses the make of an artifact's name, naming the digest the name is at
- **THEN** the publish answers that refusal with the store's words, the make is not asked again, and the version's tag is not made

### Requirement: The index names its revision and its repository

A new index SHALL name the revision it was published from, and the
publishing repository by the owner and name of its landed branch's
remote's address, as the address is written (13, 138). Where the branch
names no remote, or its address gives no owner and name, the index SHALL
name no repository, and the publish SHALL go on.

#### Scenario: A repository with a remote

- **WHEN** a revision of a repository whose branch's remote is `https://example.com/acme/site.git` is published, on a host whose git rewrites that address to a local path
- **THEN** the index names the revision and the repository `acme/site`

#### Scenario: A repository with no remote

- **WHEN** a revision of a repository whose branch names no remote is published
- **THEN** the index names the revision and no repository, and the publish answers as it otherwise would

### Requirement: A declared component's version is named with its component

A publish of a declared component SHALL make the version's store name
`<component>:<tag>`, and a publish of a repository that declares none
the bare tag, as it did before; the policy's move, a person's
promotion, the host's record and verify SHALL resolve a version by the
same name (22, 125, C.1, core.4).

#### Scenario: A declared component published and accepted

- **WHEN** the component `lib` with prefix `lib-v` is published at 1.2.0, and the policy's move, `timber follow`, is asked of `lib` 1.2.0
- **THEN** the fake store's name `lib:lib-v1.2.0` resolves to the index, the store holds no name `lib-v1.2.0`, and the policy's move resolves `lib:lib-v1.2.0` to that index

#### Scenario: A version held under its bare tag

- **WHEN** the store holds a declared component's index under the bare tag `lib-v1.2.0`, as a publish before this change left it, and the revision is published again with projections that pack the same
- **THEN** `lib:lib-v1.2.0` is made from nothing at that index after the artifacts' names, no index is put, the bare tag still names the index, and the answer names the same index

### Requirement: A pack is handed its component

A publish SHALL hand each output's pack, with the version, the component
the output belongs to, the component's declared outputs with the files
the build left for each, and a way to ask whether the component's paths
hold a path of the repository, matched as the version rule matches them
(84, 123). It SHALL do so only once every output of the component has
been built and its outcome read (core.12).

#### Scenario: The component and its outputs

- **WHEN** a component declaring the outputs `fam-a` and `fam-b` publishes
- **THEN** each output's pack is given the component and both outputs, each with the files its build left

#### Scenario: The component's paths

- **WHEN** a component declaring the paths `crates/fam-*/**` publishes an output, and its projection asks of `crates/fam-b/Cargo.toml` and of `crates/base-c/Cargo.toml`
- **THEN** the first is held by the component's paths and the second is not

### Requirement: Where the landing carries verdicts, the outputs come from the store

Where the landing carries verdicts, a publish SHALL resolve the cache
entry of each output's build identity, once each, and render each the
store holds into the checkout through every bound projection that renders
cache entries, before the build is asked to restore it (52, 135). It
SHALL ask the store only to resolve and read for this, write nothing to
it, and a render's refusal or unreadable answer SHALL be the publish's
whole answer.

#### Scenario: Entries rendered from the store

- **WHEN** a landing whose verdicts pass on the two outputs' tasks with two build identities is published, and the store holds both entries
- **THEN** both are resolved and rendered into the checkout, and the store records no put and no name for them

#### Scenario: Entries of a pushed folder

- **WHEN** a landing's run pushed the folder of its files, its pass names their digests, and the landed revision is published
- **THEN** the output is restored from the entry under its build identity and digest, and the build is asked to make nothing

#### Scenario: A failed verdict's build identity

- **WHEN** a landing's verdicts fail on one build identity, and pass on the outputs' tasks and on a check that is no output's task
- **THEN** only the entries of the outputs' build identities are resolved

#### Scenario: A landing with no verdicts fills nothing

- **WHEN** the landing carries no verdicts for the revision
- **THEN** no cache name is resolved and nothing is rendered before the build is asked (C.6)

### Requirement: An output whose entry the store lacks refuses the version

Where the landing carries verdicts, an output whose build identity's
cache entry was not rendered from the store SHALL refuse the version
whole, naming the output and its build identity, before the version's
name is claimed and with nothing packed or offered (15, 16, 58, I3). A
publish SHALL never offer bytes a build made on its own host in place of
the landing's.

#### Scenario: One output's entry missing from the store

- **WHEN** a component's two outputs' tasks pass in the landing's verdicts on two build identities, and the store holds the entry of only one
- **THEN** the publish is refused naming the other output and its build identity, no tag is claimed, and the store records no put

#### Scenario: Every entry held

- **WHEN** the store holds the entry of every output's build identity
- **THEN** the publish offers the version, and each artifact's bytes are packed from what the build restored from the output's entry

#### Scenario: A plain branch builds on the publishing host

- **WHEN** the landing carries no verdicts and the store holds no cache entry
- **THEN** the publish offers what the build left on the host, and is not refused for an entry missing (135, S13)

### Requirement: A landing answered from the host's copy

Where the landing answered not landed from the host's copy as last
fetched, the refusal SHALL also name when the copy was fetched, carry
the remote's words and say to ask again once the remote answers (77). A
revision the landing answered landed from such a copy SHALL be
published as one it answered landed from its remote.

#### Scenario: Not landed while the remote cannot be reached

- **WHEN** the landing answers a revision not landed from the host's copy fetched at a time, with the remote's words that it cannot be reached
- **THEN** the publish is refused naming the branch, the revision, that time and the remote's words, and says to ask again once the remote answers

### Requirement: A second publish that packs differently is refused

Where an artifact the second publish packs differs from the digest the
index names for its ecosystem name, the publish SHALL be refused naming
the artifact and both digests, nothing SHALL be offered or named, and
the name SHALL stay with the first index (18, 87).

#### Scenario: One of two artifacts packed differently

- **WHEN** a revision of two outputs is published twice, and the second time one output's projection packs different bytes
- **THEN** the second publish is refused naming that artifact and both its digests, neither artifact is offered or named, and the version's name stays with the first index

### Requirement: A revision with no layout policy carries none, and none is attached twice

Where the publishing repository's file writes no policy for layouts at
the landed revision, or the revision holds no policy file, a publish
SHALL attach no layout-policy claim. A publish whose index already
carries that claim SHALL attach nothing more (113).

#### Scenario: Published twice with no layout line

- **WHEN** a revision whose policy file writes no `[layout]` is published twice
- **THEN** the index carries no layout-policy claim after either publish

### Requirement: A publish reads its root before anything is built

A publish SHALL, after the landing check and before it records the
policy or derives, builds, claims or offers any component, read the root
its store is bound for and the last root the record of claimed versions
names (22, 62, C.1). Where the store places no name by repository it
SHALL read and write neither. An empty record SHALL be written the bound
root, and a record whose last root is the bound one SHALL be written
nothing. Only a carry SHALL read the declarations to read the root.

#### Scenario: A first root recorded

- **WHEN** a repository whose record names no root publishes to a store bound for `acme/site`
- **THEN** the record names `acme/site` before the version's name is claimed, and the answer says the root was recorded

#### Scenario: The same root

- **WHEN** a repository whose record's last root is `acme/site` publishes to a store bound for `Acme/Site`
- **THEN** nothing is carried or recorded, and the answer says nothing of the root

#### Scenario: A layout

- **WHEN** a repository publishes to a layout
- **THEN** the record is neither read nor written

### Requirement: A moved repository's first publish carries its history

Where the record's last root is another than the bound one, the publish
SHALL mark the root left with the bound one, then copy into the bound
root every version the record claims, with every claim on its digests,
then make each channel's name there at its chain's head, then record
the bound root, all before any component is built (C.1, 103, 105). No
cache entry SHALL be carried.

#### Scenario: A move carried

- **WHEN** a repository that published `v1.2.0`, whose index carries an acceptance as an older timber attached it, and moved `beta` to it under `acme/app` publishes from a checkout whose remote now names `acme/site`
- **THEN** `acme/app` holds the mark naming `acme/site`, `acme/site` holds `v1.2.0` with every claim on it, the acceptance as it was made and the promotion among them, and `beta` at its index, and the record's last root is `acme/site`, each before the new version is claimed

#### Scenario: A version published before the move promoted after it

- **WHEN** after the carry a person promotes `v1.2.0` to `stable` at `acme/site` with `timber promote`, `stable` being at `v1.1.0` under `acme/app`
- **THEN** the promotion is appended after the head `stable` had under `acme/app`

#### Scenario: Cache entries stay

- **WHEN** a move is carried from a root whose cache repository holds entries
- **THEN** nothing of the cache is read or written

### Requirement: Each carried chain goes on from its head

A carry SHALL read each channel's chain from the root left as the
source holds it, a chain answered as last read being unreadable. Where
the channel's name at the bound root is elsewhere than the head left,
the bound chain SHALL hold that head, or the carry SHALL be refused as
a fork naming both heads (105). After the carry, each bound chain's head
SHALL be the head left or a claim after it.

#### Scenario: A chain as last read

- **WHEN** the root left's drive store answers `beta`'s chain as last read
- **THEN** the carry is unreadable with its words, and the record still names the root left

#### Scenario: A channel moved on after an earlier carry

- **WHEN** a carry runs again after `beta` was promoted at the bound root past the head left
- **THEN** `beta`'s name is left where it is, and the carry goes on

#### Scenario: Two heads

- **WHEN** `beta`'s name at the bound root is at an index whose chain does not hold the head left
- **THEN** the carry is refused as a fork naming both heads, and the record still names the root left

### Requirement: A carry writes only what is missing

A carry SHALL write only what the bound root lacks, so a carry run again
writes nothing, and a carry that stopped partway, which leaves the
record at the root left, SHALL be run again by the next publish and
write what the last one did not (core.6).

#### Scenario: A carry again

- **WHEN** a carry runs again after one that finished all but recording the root
- **THEN** the mark, every version and every channel's name are answered held already, and the root is recorded

### Requirement: A publish under a root left is refused

Where the root the store is bound for holds a mark naming another root,
the publish SHALL be refused naming the bound root and where it moved,
before anything is carried, recorded, claimed or offered. This SHALL
hold for another repository at an address one left, a checkout whose
remote still names the old address, and a repository moved back alike.

#### Scenario: A stale address

- **WHEN** a checkout whose remote still names `acme/app` publishes after the history moved to `acme/site`
- **THEN** the publish is refused naming `acme/app` and `acme/site`, and nothing is written or claimed

### Requirement: A publish answers the root it recorded or carried

A publish's answer SHALL say the root it recorded, or the roots it
carried between with each version's name, whether it was copied, held
already or not held at the root left, and each channel with its head
and whether its name was made, and SHALL say nothing of the root where
it wrote nothing (57).

#### Scenario: A carry in the answer

- **WHEN** a publish carries two versions and one channel from `acme/app` to `acme/site`
- **THEN** its answer names both roots, both versions as copied and the channel with its head

### Requirement: A moved repository's chains are read across its roots

The drive store SHALL read a channel's chain across the roots the record of
claimed versions names, oldest first, each root's promotions in the
order they were appended, and SHALL append under the bound root alone.
A carry SHALL hand the drive store those roots, the bound one last, before
it reads any chain, and SHALL append nothing to the promotion chain (105, 120,
121).

#### Scenario: A move read across its roots

- **WHEN** a repository that moved `beta` to `v1.2.0` under `acme/app` publishes from a checkout whose remote now names `acme/site`, through a drive store the host's bindings bind for `acme/site` with no roots, and the policy's move then moves `beta` again
- **THEN** the carry appends no promotion, and `beta`'s chain answers the promotion appended under `acme/app` and then the one under `acme/site`, which names it as its predecessor

### Requirement: A refused publish is recorded

A publish the core answers refused SHALL be recorded through the drive store
as a refusal of the act `publish`, naming the branch, the revision, the
component and version where the refusal names them, the refusing source
and its words verbatim, after the answer is made and before it is
returned. A drive store that cannot record it SHALL leave the publish's
answer as it is, with the drive store's words beside it.

#### Scenario: A revision the branch has not landed

- **WHEN** a revision the fake landing has not landed on the branch is published
- **THEN** the answer is refused naming the branch and the revision, the fake build, projections, signer and store record no call, and the fake drive store records one refusal of the act `publish` naming them

#### Scenario: A publish that offered nothing more

- **WHEN** a publish is refused because the store answers an artifact's put with another digest
- **THEN** the fake drive store records the refusal naming the store and its words, and no publish

### Requirement: A publish records the policy its landing declares

Once the root is read, and before the declarations are read or any
component is derived, a publish SHALL read the channels and the
installations the policy declares at the landing's own revision and hand
them to the drive store as that revision's and branch's policy, whatever
it then publishes (65, 131, 136,
`timbers-records-are-events-of-its-store-for-each-drive`). It SHALL
start nothing the policy names
(`the-core-starts-nothing-after-an-offer-or-a-landing`).

#### Scenario: A policy recorded before the version

- **WHEN** a revision whose policy declares `srv` following `beta` and applied by `{ ci = "github-actions" }` is published as `0.2.0` of `lib`
- **THEN** the fake drive store records the policy, naming the revision, the branch, `srv`, `beta` and what runs its apply, before it records the publish of `0.2.0`, and the fake target records no call

#### Scenario: A landing that touched no component

- **WHEN** a revision that touched no component since its last release is published, and its policy declares `srv`
- **THEN** every component is answered unchanged, and the fake drive store holds the policy naming `srv`

#### Scenario: One component asked for

- **WHEN** a publish names `lib` in a repository that declares `lib` and `web`, each with an installation
- **THEN** the policy recorded names both installations, each with its component

#### Scenario: A revision not landed

- **WHEN** a revision the fake landing has not landed on the branch is published
- **THEN** the fake policy is asked nothing, and the fake drive store records no policy

#### Scenario: A publish under a root left

- **WHEN** a publish runs from a checkout whose record marks its root left
- **THEN** the publish is refused as before, and the fake drive store records no policy

#### Scenario: The landing's own policy, not its judging revision's

- **WHEN** a landed revision declares `srv`, its judging revision declares no installation, and it is published
- **THEN** the fake drive store records the policy of the landed revision, naming it and `srv`

### Requirement: A publish answers the policy it handed the drive store

A publish's answer SHALL name the policy it handed the drive store: the
revision and branch, each installation with its component, the channel it
follows and what runs its apply or none, and each channel in force with
its component, the channel it is bound to or none and the installations
it comes after; or why it handed none. A publish refused whole SHALL
name no policy (57).

#### Scenario: The policy in the answer

- **WHEN** a revision whose policy declares `eu` after `us` is published and its answer is read as JSON
- **THEN** the answer's `policy` is an answer naming the revision, `us` and `eu` each with its channel, and the channel `eu` bound to `us` and coming after `us`

### Requirement: Each publish signs a link to its landing

A publish SHALL sign, for each version it publishes, a link about the
version's index in the identity of the party running it, made for the
landed revision and naming the digest of each verdict the landing
recorded for that revision, every one and not only those naming the
version's builds, or none where it recorded none (11, 78, 144,
`every-publish-signs-a-link-to-its-landing`).

#### Scenario: A landing that recorded two verdicts

- **WHEN** a revision whose landing recorded a passing `test` verdict and a failing `lint` verdict on another build is published as `0.2.0`
- **THEN** `0.2.0`'s index carries one link by the publishing host, naming the revision and both verdicts' envelope digests in the landing's order

#### Scenario: A landing that recorded no verdict

- **WHEN** a revision whose landing recorded no verdict is published
- **THEN** the index carries one link naming the revision and no verdict

### Requirement: The link is attached before the version is named

The link SHALL be attached beside the index after the index is put and
the publisher's layout policy attached, and before any artifact's name
or the version's name is made, so a version the store names carries its
link (8, 138, 144). A link that cannot be signed or attached SHALL stop
the version before its name is made.

#### Scenario: The order of a link

- **WHEN** a version whose revision's file writes a policy for layouts is published
- **THEN** the fake store records the index put, then the layout-policy claim, then the link attached to the index, and only then the first artifact's name

#### Scenario: A signer that cannot sign the link

- **WHEN** the signer signs each provenance and answers the link's signing unreadable with the words `agent locked`
- **THEN** the version is answered unreadable with `agent locked`, its name and every artifact's name resolve to nothing, and the drive store holds no publish of it

### Requirement: A repeat publish signs no second link

A publish of a version whose index carries a link by the publish's
signer that counts for the repository and the component, made for the same
revision and naming the same verdicts, SHALL sign none, and SHALL answer and record that link; where the index
carries none of its signer with that body, it SHALL sign one and attach
it (10, 144).

#### Scenario: The same revision again

- **WHEN** a revision is published twice by the same host
- **THEN** the index carries one link, and both answers name it by the same envelope digest

#### Scenario: Another host's repeat

- **WHEN** a revision published by the host `laptop` is published again by the host `main`
- **THEN** the index carries a link by `laptop` and a link by `main`, and the second answer names `main`'s

### Requirement: A publish answers its link

A publish's answer SHALL name, for each version it published, its link:
its kind, its signer, its envelope's digest and the index it is
attached to (19, 57, 144).

#### Scenario: The answer names the link

- **WHEN** a version is published and its answer is read as JSON
- **THEN** it names the link of kind `link`, the publishing host, the envelope digest the fake store holds beside the index, and the index's digest

### Requirement: The drive store's publish carries its link

The publish of each version SHALL be recorded through the drive store with
its link whole, the envelope attached beside the index
(`timbers-records-are-events-of-its-store-for-each-drive`, 61).

#### Scenario: The link recorded

- **WHEN** a version is published
- **THEN** the fake drive store holds one publish of it whose link is byte for byte the link the fake store holds beside the index, and verifies under the publishing host

### Requirement: A publish hands the drive store each channel's gate

A publish SHALL read, at the landed revision, the policy for acceptance
and for each channel in force, and hand the drive store each channel with its
promotion policy, the claims each version requires followed by the
channel's own, and each team it names as its approvers
(`a-stores-gate-records-use-the-gates-words`,
`every-gate-names-its-approvers-as-members`, 65, 136). An absent
acceptance SHALL require no claim, as a check of a move reads it.

#### Scenario: A manual stable recorded with its gate

- **WHEN** a revision whose acceptance requires a verdict of `test` from `landing`, and whose `stable` is manual, requires a review from `qa` and names the team `@release` as its approvers, is published as `0.2.0` of `lib`
- **THEN** the fake drive store records the policy before the publish of `0.2.0`, naming `stable` manual, requiring the verdict and then the review, with the approvers `@release`

#### Scenario: No acceptance declared

- **WHEN** a revision whose file holds no `[acceptance]`, and whose `beta` writes no line, is published
- **THEN** the fake drive store records the policy naming `beta` auto, requiring no claim and naming no approver

### Requirement: A channel's policy that cannot be read stops no component

Where the policy for acceptance or for a channel in force answers
unreadable, or a channel's is absent, the publish's policy SHALL be that
answer, the drive store SHALL record no policy, and each component SHALL be
published as if the policy were read
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: A gate's policy unreadable

- **WHEN** the fake policy answers the next policy for an audience it is asked unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake drive store holds no policy

### Requirement: A landing's policy whose channels or installations cannot be read or held stops no component

A policy whose channels or installations the policy seam answers
unreadable or absent, or that the drive store cannot hold, SHALL be answered
apart in the publish's answer with its source's words, and every
component SHALL be published as it would be otherwise. No refusal SHALL
be recorded for it, since an answer absent or unreadable records none
(58, 59).

#### Scenario: Installations that cannot be read

- **WHEN** the fake policy answers the installations unreadable with the words `bad table`, and a revision is published as `0.2.0` of `lib`
- **THEN** `0.2.0` is published and recorded, the publish's policy answers unreadable with `bad table`, and the fake drive store holds no policy and no refusal

#### Scenario: A drive store that cannot hold the policy

- **WHEN** the fake drive store's record of a policy is scripted unreadable with the words `disk full`, and a revision is published as `0.2.0` of `lib`
- **THEN** `0.2.0` is published and its publish recorded, and the publish's policy answers unreadable with `disk full`

### Requirement: A publish with verdicts asks the build to make nothing

Where the landing carries verdicts, a publish SHALL ask the build seam no
ensure and no report. It SHALL ask the build to restore each output,
handed its task and the build identity of its passing verdict, from the
entry rendered from the store, and pack what the build answers. Any other
answer of a restore SHALL be the publish's whole answer, before the name
is claimed (`a-publish-runs-no-build-tool@425b9e23a77d`).

#### Scenario: Each output restored

- **WHEN** a landing whose verdicts pass on both outputs' tasks is published and the store holds both entries
- **THEN** the fake build records a restore of each output with its task and its verdict's build identity, and no ensure and no report, and each provenance claim names that build identity

#### Scenario: An entry that restores nothing

- **WHEN** the fake build answers absent to the restore of one of two outputs
- **THEN** the publish answers that absent, no tag of the version is claimed, and the store records no put

### Requirement: A component that declares no outputs asks the build nothing

A publish of a component that declares no outputs SHALL ask the build
seam nothing, and SHALL resolve and render no cache entry, whatever
verdicts the landing carries; it SHALL offer the version with its notes
(`a-publish-runs-no-build-tool@425b9e23a77d`).

#### Scenario: No outputs and no verdicts

- **WHEN** the one component declares no outputs, and a revision landed with no verdicts is published
- **THEN** the fake build records no call, and the version is offered

#### Scenario: No outputs and passing verdicts

- **WHEN** the one component declares no outputs, and a revision landed with passing verdicts whose entries the store holds is published
- **THEN** the fake build records no call, no cache name is resolved, and the version is offered

### Requirement: A policy that names a check is refused and stops no component

Where the drive store refuses the landed policy because a channel of it
requires a check, the publish's policy SHALL be that refusal with its
reason, every component SHALL be published as it would be otherwise, and
no refusal of an act SHALL be recorded for it. `timber publish` SHALL
exit 1 where every component was published.

#### Scenario: stable requiring a check

- **WHEN** the drive store refuses a policy whose `stable` requires `cli:test-tools`, and a revision is published as `0.2.0` of `lib`
- **THEN** `0.2.0` is published and recorded, the publish's policy answers refused naming `stable`, `lib` and `cli:test-tools` and saying to take the entry out until a timber that can keep it, no refusal is recorded, and the command exits 1

### Requirement: A publish reads its declarations after its policy

A publish SHALL read the declarations once it has handed the drive store
the policy of the landing's own revision, or found why it cannot, and
before any component is derived, at the judging revision the landing
names or at the landed revision where it names none
(`a-publish-records-its-landings-policy-after-its-root-and-before-its-components@379bced4f93b`).
A carry SHALL read them before the policy, and the publish SHALL then
take the carry's answer and ask no second time.

#### Scenario: The policy before the declarations

- **WHEN** a landed revision whose landing names the judging revision `4f2a9c1` is published
- **THEN** the fake policy is asked the channels and the installations at the landed revision before it is asked the declarations at `4f2a9c1`, and the fake drive store records the policy before any publish

#### Scenario: A carry reads them first

- **WHEN** a moved repository's first publish carries its history, and its landing names a judging revision
- **THEN** the declarations are asked once, at the judging revision, before the policy is asked, and every component published is one they declare

### Requirement: A publish answers its declarations

A publish's answer SHALL name its declarations, after its policy and
before its components: the revision they were read at and whether the
landing named it as its judging revision; or that the judging revision
declares no component, naming the revision and the file it lacks; or the
policy seam's unreadable or refused answer, with no component then
published (57). The text SHALL print one line for them where the
landing named a judging revision, or where they were not read.

#### Scenario: The declarations in the answer

- **WHEN** a landed revision whose landing names `4f2a9c1` is published, and its answer is read as JSON and as text
- **THEN** the JSON's `declarations` names `4f2a9c1` as the judging revision, and the text prints a line naming `4f2a9c1` after the policy's line and before the components

#### Scenario: A judging revision that declares no component

- **WHEN** the judging revision holds no policy file, and the landed revision is published
- **THEN** the answer's `declarations` says the revision declares no component, naming it and `.config/timber.toml`, the answer holds no component, and the text prints that line after the policy's

#### Scenario: Declarations that cannot be read

- **WHEN** the fake policy answers the judging revision's declarations unreadable with the words `bad file`
- **THEN** the answer's `declarations` is that unreadable answer with `bad file`, the answer holds no component, and the policy it handed the drive store stands in the answer

#### Scenario: A landing that names no judging revision

- **WHEN** a landed revision whose landing names none is published, and its answer is read as text
- **THEN** the text prints no line for the declarations, and the JSON's `declarations` names the landed revision as not named by the landing

### Requirement: A publish's exit counts its declarations

The exit of `timber publish` SHALL be the worst of its components'
answers, its policy's answer and its declarations' answer, a refused or
an unreadable answer of the declarations among them. A judging revision
that declares no component SHALL set no failing exit. A refused answer
of the declarations SHALL be recorded as a refusal of the act `publish`,
naming the branch and the revision, as a whole publish's refusal is.

#### Scenario: No component declared

- **WHEN** the judging revision holds no policy file, the landing's own policy is recorded, and `timber publish` runs
- **THEN** it exits 0

#### Scenario: Declarations unreadable

- **WHEN** the judging revision's declarations answer unreadable, and `timber publish` runs
- **THEN** it exits as for an unreadable answer, and the drive store records no refusal for it

#### Scenario: Declarations refused

- **WHEN** the judging revision's policy file gives two components one prefix, and `timber publish` runs
- **THEN** it exits as for a refusal, and the fake drive store records one refusal of the act `publish` naming the branch, the revision and both components

### Requirement: A version's index says whether the version breaks something

A new version's index SHALL say whether one of the commits that the
version is derived from holds a breaking change, yes or no, whatever part
of the number changed. The word SHALL come from the same reading of the
same commits that chooses the version's number
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`,
`a-breaking-change-bumps-the-minor-version-while-the-major-is-0`).

#### Scenario: A break below 1.0

- **WHEN** `lib` is at 0.3.1, and a landing of `feat!: drop the old flag` is published
- **THEN** its version is 0.4.0, and that version's index says yes

#### Scenario: A feature below 1.0

- **WHEN** `lib` is at 0.3.1, and a landing of `feat: add a flag` is published
- **THEN** its version is 0.4.0, and that version's index says no

#### Scenario: A break named in a footer

- **WHEN** the one breaking commit since the last release is a `fix` whose footer is `BREAKING CHANGE: the file moved`
- **THEN** the version's index says yes

#### Scenario: A break elsewhere in the repository

- **WHEN** a breaking commit changes only `web`'s paths, a fix changes `lib`'s, and both are published
- **THEN** the index of `web`'s version says yes, and the index of `lib`'s says no

#### Scenario: A prerelease

- **WHEN** a landing holds only a `chore` since the last release, and it is published as a prerelease
- **THEN** that version's index says no

### Requirement: A repeat publish leaves what the index says of a break

A publish of a revision whose version is held already SHALL answer the
index that is held, whether it says yes, no or nothing of a breaking
change, and SHALL write no such word for it.

#### Scenario: A version published before indexes said it

- **WHEN** the store holds the index of 0.4.0, which says nothing of a breaking change, and its revision, which holds one, is published again
- **THEN** the answer names the same index, and that index still says nothing

### Requirement: A repeat publish takes a claim of either form as made

A repeat publish of a version whose index carries this signer's link, in
either form, naming the same revision and the same verdicts, SHALL sign no
second link and SHALL answer that one. A layout policy in either form that
requires the same claims SHALL be signed no second time (10, 113). Each
SHALL be one that counts for the repository and the component.

#### Scenario: A version published by a newer timber

- **WHEN** a version whose link and layout policy are in the form that stays is published again at the same revision
- **THEN** its index carries one link and one layout policy, and the answer names that link

#### Scenario: A layout policy with a member added later

- **WHEN** an index carries two layout policies that require the same claims, one of them with a member that timber does not know
- **THEN** a consumer's layout reads them as one policy

#### Scenario: A version published before the names

- **WHEN** the store took a version's publish before the first that names its repository, and the version is published again at the same revision
- **THEN** no second link and no second layout policy is signed

#### Scenario: A version published with no address

- **WHEN** a version's link says that its repository has no address, and it is published again with a remote
- **THEN** a second link names the address, and the answer names that link

### Requirement: A computer's pass gives the digests of the files a publish takes

A publish SHALL take an output's cache entry by the digests of the files
that a passing result names, where a key that the judging revision's policy
lists for that check signed the result in the merge queue's signing name, as
it does for a workflow signer's.

#### Scenario: Files that a computer pushed

- **WHEN** `studio` is listed by its key for `cli:dist`, its signed pass names a file that its run pushed, and the store holds the entry under the build identity and that digest
- **THEN** the publish offers the version from that entry, and builds nothing

#### Scenario: A signer that the landing itself adds

- **WHEN** the landing adds `[signers.studio]`, and the judging revision lists no `studio`
- **THEN** the digests that `studio`'s pass names are not taken

### Requirement: A publish refused for an entry names the pass that did not count

Where an output's cache entry is not found, and a pass of its build names
files and does not count, the refusal SHALL also name the signer it was
recorded under, what the policy at the judging revision lacks, and the line
of `[signers]` that would name it.

#### Scenario: A pass by a key not listed

- **WHEN** the store holds the entry only under the digest that `studio`'s pass of `cli:dist` names, and no entry of the policy lists `studio`'s key
- **THEN** the publish is refused naming the output and its build identity, and its words name `studio` and give its `[signers.studio]` lines

#### Scenario: Every pass counts

- **WHEN** the pass that names the files counts, and the store holds no entry at their digests
- **THEN** the refusal names the output and its build identity alone, as before

### Requirement: Only a result that counts chooses the build a publish takes

Where the policy at the judging revision lists a signer of results, a
publish SHALL take each output's build identity from the first pass of its
task that counts by that policy. Where passes are recorded and none counts,
it SHALL be refused, naming the output, the task and why each does not count,
with nothing offered. A policy that lists no signer of results SHALL publish
as it would without this requirement
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: Two passes of one task

- **WHEN** a pass of `cli:dist` that counts by no signer of the policy is recorded before one by `studio`, which counts
- **THEN** the publish takes the build that `studio`'s pass names

#### Scenario: No pass counts

- **WHEN** no pass of `cli:dist` counts by the policy at the judging revision
- **THEN** the publish is refused naming the output, `cli:dist`, the revision and why, and offers nothing

#### Scenario: No signer of results is listed

- **WHEN** the policy lists no signer that may claim a verdict
- **THEN** the publish takes the first pass of each output's task

### Requirement: A provenance carries an earlier pass only by a listed signer's replay

A provenance SHALL carry a pass of another commit only where a signer that
the policy at the judging revision lets claim a verdict of its check signed a
replay that answers with it
(`a-replay-counts-only-through-a-trusted-pass-for-its-key`). A policy that
lists no signer of results SHALL let none be carried. Every other verdict of
the build SHALL be carried, counted or not.

#### Scenario: A replay by no listed signer

- **WHEN** `mini` passed `cli:dist` for another commit, and only a key that the policy does not list signed the replay
- **THEN** the provenance carries no pass of `mini`'s, and carries every verdict of the build that the landing's own runs recorded

#### Scenario: A replay by a listed signer

- **WHEN** `studio`, listed for `cli:dist`, signed the replay
- **THEN** the provenance carries `mini`'s pass byte for byte

#### Scenario: A landing that lists the first signers of results

- **WHEN** the policy at the judging revision lists no signer of results, the landing lists `studio` and `mini`, and `studio` signed the replay
- **THEN** the version is published, and its provenance carries no pass of `mini`'s for another commit

### Requirement: Only a pass of the output's own task chooses its files

A publish SHALL take an output's build identity and the digests of its files
only from passes of the task that makes it, whatever other check passed on that
build and whichever is recorded first
(`a-pass-names-the-digest-of-each-file-its-check-made`). Where two tasks'
passes give one build other files, it SHALL be refused. A sync, which is told
of no output, SHALL take no files of a build that counted passes of two checks
name.

#### Scenario: Another check's pass on the same build

- **WHEN** `mini`, listed for `cli:test` alone, passed it on the archive's build and names a file, and `studio`, listed for `cli:dist`, names another
- **THEN** the publish takes the file that `studio`'s pass names, whichever is recorded first

#### Scenario: A sync of a build that two checks name

- **WHEN** a sync finds counted passes of `cli:test` and `cli:dist` on one build, and they name files
- **THEN** that entry is refused naming both checks, and every other entry is rendered

### Requirement: A record that cannot be read stops no publish beside a pass that counts

A record of the tested commit that cannot be read SHALL be none of the
verdicts of a publish or of a sync, whatever ref it is in, and the command
SHALL name it. Where a pass of an output's task counts, it SHALL stop
nothing: the landing says that the gate passed, and timber does not judge the
gate a second time.

#### Scenario: Beside a pass that counts

- **WHEN** `studio`, listed for a verdict, passed the archive's task, and a file under the tested commit in the ref of `studio`, or of any other name, is no record
- **THEN** the version is published with the archive of that pass, and a sync renders its entry

### Requirement: A refusal with no pass that counts names each record that cannot be read

Where the policy lists a signer of results and no pass of an output's task
counts, a publish SHALL be refused, and the refusal SHALL name each record
that the landing answers it could not read, since one of them could be that pass
(`absent-refused-and-unreadable-are-three-answers`). A landing with such a
record under its tested commit and no verdict SHALL be refused so too, and
nothing built in its place.

#### Scenario: Beside a failure

- **WHEN** the one verdict of the archive's task failed, and a file under the tested commit is no record
- **THEN** the publish is refused naming the failed build and the file, and offers nothing

#### Scenario: Beside nothing

- **WHEN** a file that is no record is all that the tested commit has
- **THEN** the publish is refused naming the file, and the build is asked for nothing

#### Scenario: A file and a stray ref

- **WHEN** a file that is no record is all that the tested commit has, and a signer's ref points at no commit
- **THEN** the publish is refused naming both, and the build is asked for nothing

### Requirement: A ref that points at no commit stops no build

Where the landing has no verdict, and each record that it could not read was
found under no revision, as a signer's ref that points at no commit is, a
publish SHALL build the outputs as it does for a landing with no result, and
the command SHALL name each such ref. The ref says nothing of the tested
commit, so it is no record of the landing's.

#### Scenario: A stray ref beside no result

- **WHEN** the policy lists `studio` for results, the landing has no result, and the ref of `studio`, or of any other name, points at no commit
- **THEN** the build is asked to ensure each output, the version is published with no verdict carried, and the command names the ref

#### Scenario: A stray ref beside a pass that does not count

- **WHEN** the one pass of the archive's task is by a signer that the policy does not list, and another ref points at no commit
- **THEN** the publish is refused, naming why the pass does not count and the ref

### Requirement: A publish takes the result that its landing commit names

Where the landing commit names signed results for an output's check, a publish
SHALL take the output's build and file only from a recorded pass that is one
of them, by its digest, and that counts by the policy at the judging revision.
Where none is recorded, counts and pushed a file, the version SHALL be refused
naming the output, the check and each digest named, and nothing is offered. A
commit that names none for the check leaves the choice as it was.

#### Scenario: Two passes that count

- **WHEN** two passes of `site:release` that count are recorded, and the landing commit names the second
- **THEN** the publish packs the file that the second names

#### Scenario: The named result is not recorded

- **WHEN** the landing commit names a digest for `site:release` that no recorded pass has
- **THEN** the publish is refused naming the output, `site:release` and that digest, and nothing is offered

#### Scenario: The named result is not recorded, beside a stray ref

- **WHEN** the landing has no verdict, its commit names a digest for `site:release`, and a signer's ref points at no commit
- **THEN** the publish is refused naming the output, `site:release`, that digest and the ref, and the build is asked for nothing

#### Scenario: The named result does not count

- **WHEN** the named pass was signed by a key that the judging revision's policy does not list for `site:release`
- **THEN** the publish is refused saying why that pass does not count, and another pass that counts is not taken in its place

### Requirement: A provenance names the signed result that its file came from

Where the landing commit names a signed result, each output's provenance SHALL
name the check that made the output and, where the commit names a result for
that check, the digest of the result and of the file taken from it, and SHALL
carry that result as made. Where the commit names none, the provenance SHALL
name neither check nor result.

#### Scenario: A result named

- **WHEN** a version is published from a landing whose commit names a result for `site:release`
- **THEN** the site's provenance names `site:release`, that result's digest and the file's digest, and carries the result's envelope byte for byte

#### Scenario: No result named

- **WHEN** a version is published from a landing whose commit names none
- **THEN** no provenance of the version names a check that made its output, or a signed result

#### Scenario: A check that the commit does not name

- **WHEN** the commit names a result for `cli:dist` alone, and the site is made by `site:release`
- **THEN** the site's provenance names `site:release` and no result

### Requirement: Each provenance states its executor

Each provenance that a publish signs, an output's and the notes' alike, SHALL
state in its signed body the executor that made it: the name of the signer
that the publish signs as, and that the executor was not confined. A publish
SHALL state no confined executor, whatever machine it runs on, and SHALL name
no host (`a-channels-policy-says-which-executors-it-trusts`).

#### Scenario: A computer's publish

- **WHEN** a host that signs as `studio` publishes `0.2.0`
- **THEN** the provenance of each output and of the notes states the executor `studio`, not confined

#### Scenario: A workflow's publish

- **WHEN** a workflow's run that signs as `main` publishes `0.2.0`
- **THEN** each provenance states the executor `main`, not confined, in the same form

### Requirement: An output's provenance follows SLSA's layout

An output's provenance SHALL name the build type
`https://timber.dev/build/output/v1` and the builder
`https://timber.dev/publish/v1`; the output and the component as external parameters; its ecosystem, name
and version, and what made its file, as internal parameters; the
repository's address and the revision as the `uri` and the `gitCommit` of
the dependency `source`; and the build identity as the invocation's id
(13).

#### Scenario: The parts of a provenance

- **WHEN** the output `web:package` is published from `4f2a9c1` as npm's `@acme/web` 1.4.0
- **THEN** its provenance holds each of those facts at its place in SLSA's layout, and nothing else but the policy it names, its executor and the verdicts it carries

### Requirement: Each provenance names the policy that judged the version

Each provenance of a version SHALL name, as the `sha256` of the
dependency `policy`, the policy file that the publish read its
declarations from: the judging revision's, or the version's own
revision's where the landing names none. Every provenance of one version
SHALL name one digest (`each-check-of-a-move-works-out-the-acceptance`).

#### Scenario: A landing that names its judging revision

- **WHEN** a version whose landing names the judging revision `4f2a9c1` is published, and its own revision holds another policy file
- **THEN** each of its provenances, the notes' among them, names the digest of the file at `4f2a9c1`, and a check of its move counts it

#### Scenario: A landing that names none

- **WHEN** a version whose landing names no judging revision is published
- **THEN** each of its provenances names the digest of the policy file at the version's own revision

### Requirement: A carried verdict is a byproduct of the provenance

Each verdict that a provenance carries SHALL be one of its byproducts,
named by its check: its envelope's own bytes as the content, that
envelope's digest, and as annotations the build identity, `PASSED` or
`FAILED`, the signer, the revision it was asked for and where the
landing found it (12).

#### Scenario: A failing verdict carried

- **WHEN** a provenance carries a failing `lint` verdict by `landing`
- **THEN** a byproduct `lint` says `FAILED` and `landing`, and its content decodes to the envelope byte for byte, under the digest it names
