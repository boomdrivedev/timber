# seam-fakes Specification

## Purpose
One in-memory fake for each seam, keeping the contract its seam states
and scriptable per test, so timber's core and its conformance suite
run with no registry, task runner, merge queue, key or target on the
host.

## Requirements

### Requirement: One fake per seam

There SHALL be exactly one fake for each of the eight seams and for the
trust domain's ledger, each implementing that seam's interface and no
other (core.2), holding its state in memory, and needing nothing
outside the process: no network, no file outside a test's own, no key
and no tool.

#### Scenario: The core bound to fakes alone

- **WHEN** a test binds every seam to its fake and asks each fake every one of its operations
- **THEN** each answers with no network, no task runner, no merge queue and no key reached

### Requirement: Scripted refusals and unreadable answers

A test SHALL be able to make any operation of any fake answer refused
or unreadable, with words of the test's choosing as the source's own,
once or until the test stops it, and the fake SHALL answer those words
verbatim (58, 59).

#### Scenario: A store that cannot be reached

- **WHEN** a test makes the fake store's claims-of unreadable with the words `connection refused`
- **THEN** claims-of answers unreadable carrying `connection refused` verbatim, and never an empty list

#### Scenario: A fault scripted once

- **WHEN** a test makes the next put-bytes refused, and put-bytes is asked twice
- **THEN** the first is refused with the scripted words and the second holds the bytes

### Requirement: Scripted faults the core must catch

The fakes SHALL let a test script what the core is bound to detect: a
store holding other bytes under a digest (2), a build leaving an output
unmade or failed (74, 16), a signer whose identity has expired (81) or
an attestation whose bytes were changed after signing, a projection
whose packing is not the same twice (87), and a drive store holding a fork
(105).

#### Scenario: Other bytes under a digest

- **WHEN** a test makes the fake store hold other bytes under a digest it holds
- **THEN** read of that digest answers those other bytes, so the core can refuse naming both

#### Scenario: An attestation changed after signing

- **WHEN** an envelope the fake signer made has its claim changed, and is verified against that signer
- **THEN** verify refuses it

#### Scenario: A fork held

- **WHEN** a test makes the fake drive store hold two claims naming one predecessor
- **THEN** chain refuses naming the fork and both claims

### Requirement: Every call recorded

Each fake SHALL record every operation it is asked, in order, with what
it was given and what it answered, readable by the test, so a test can
check what the core asked, in what order, and that nothing was written.

#### Scenario: Nothing written the second time

- **WHEN** the same bytes and artifact are put twice into the fake store
- **THEN** the record shows both asks, and the fake store's contents after the second are what they were after the first

#### Scenario: The order of asks

- **WHEN** two artifacts and then an index are put into the fake store
- **THEN** the fake store's record shows the index put after both artifacts

### Requirement: The fake projection packs cache entries or none

The fake projection SHALL pack an output given a build identity and no
version as a cache entry, whose bytes name the build identity and the
output's files and no ecosystem, name or version, and SHALL render
cache entries as a layout holding their build identities (84, 85). A
test SHALL be able to script it to pack no cache entries, after which
both answer absent for one.

#### Scenario: A cache entry packed by the fake

- **WHEN** the fake projection packs one output twice at one build identity with no version, and once at another
- **THEN** the first two answers are the same bytes with no metadata, the third is other bytes, and none of them names an ecosystem, a name or a version

#### Scenario: The fake renders cache entries

- **WHEN** the fake projection renders two cache entries
- **THEN** the layout holds those two build identities and no version

#### Scenario: The fake scripted to pack none

- **WHEN** a test scripts the fake projection to pack no cache entries
- **THEN** a pack with no version and a render of cache entries each answer absent, and a pack with a version answers as before

### Requirement: The fake projection answers the pins a test sets
The fake projection SHALL answer pinned, for a checkout, the pins and
ranges a test set for that checkout, each an ecosystem name with a
version or with a range, in the order set, and absent naming the
lockfile for a checkout given none; it SHALL render artifacts as a
layout holding their metadata, recording what it was given, and write
nothing (137, 85).

#### Scenario: Pins set by the test
- **WHEN** a test sets two pins for one checkout and asks the fake projection for that checkout's pins and another's
- **THEN** the first answer is the two pins in the order set, and the second is absent naming the lockfile

#### Scenario: A pin and a range set by the test
- **WHEN** a test sets a checkout's pins to `app` 1.0.0 and a range `^1` of `lib`
- **THEN** pinned of that checkout answers both, as set and in the order set

#### Scenario: The fake renders artifacts
- **WHEN** the fake projection renders two artifacts at a place
- **THEN** the layout holds those two artifacts' metadata and no other, and the test reads back the place and the artifacts it was given

### Requirement: The fake projection answers the requirements a test sets
The fake projection SHALL answer requires, for an artifact, the
requirements a test set for that artifact's digest, in the order set,
and absent naming the manifest of that artifact's name and version for
an artifact given none; it reads no bytes (140). requires SHALL be
recorded and can be faulted, as every operation of a fake is.

#### Scenario: Requirements set by the test
- **WHEN** a test sets two requirements for one artifact and asks the fake projection what that artifact and another require
- **THEN** the first answer is the two requirements in the order set, and the second is absent naming the other artifact's manifest

#### Scenario: requires faulted and recorded
- **WHEN** a test faults requires once and asks it
- **THEN** it answers the fault, and the fake's calls record requires with the artifact it was given

### Requirement: The fake projection orders versions by Semantic Versioning
The fake projection SHALL answer satisfying with the versions given
that satisfy the range by Semantic Versioning, newest first by its
precedence (23, 140). A range it cannot read SHALL be refused carrying
the range parser's own words (59), and a version it cannot read SHALL
satisfy no range. satisfying SHALL be recorded and can be faulted.

#### Scenario: Newest first, not by spelling
- **WHEN** the fake projection is asked which of `1.9.0`, `2.0.0`, `1.10.0`, `1.2.0` and `1.1.9` satisfy `^1.2`
- **THEN** it answers `1.10.0`, `1.9.0`, `1.2.0`, in that order

#### Scenario: A range it cannot read
- **WHEN** the fake projection is asked which versions satisfy a range that is not a Semantic Versioning range
- **THEN** the answer is refused carrying the parser's words, never absent and never an empty list

#### Scenario: satisfying faulted and recorded
- **WHEN** a test faults satisfying once and asks it
- **THEN** it answers the fault, and the fake's calls record satisfying with the range and versions it was given

### Requirement: The fake drive store answers as last read

The fake drive store SHALL keep, per channel, the chain as it last answered
it, and once made unreachable SHALL answer a channel it has answered
with that chain, the time it answered by the fakes' clock and the words
it was made unreachable with, and a channel it never answered
unreadable with those words; append SHALL then be unreadable (C.13,
C.14). Every chain it answers while reachable SHALL say it was read from
the drive store itself.

#### Scenario: Unreachable after a read

- **WHEN** the fake drive store answers `stable`'s chain, is made unreachable with the words `ref unreadable`, and is asked again
- **THEN** it answers the same claims, the fakes' fixed moment as the time of the first answer, and `ref unreadable`, and an append is unreadable with those words

### Requirement: The fake landing answers as last fetched

The fake landing SHALL keep, as its copy, what it held when it last
answered, and once made unreachable SHALL answer every question from
that copy, saying so, with the time of that answer by the fakes' clock
and the words it was made unreachable with; made unreachable before it
answered anything, it SHALL answer unreadable with those words (77, C.5,
C.6). While reachable, every answer SHALL say it was read from the
landing itself.

#### Scenario: Unreachable after a read

- **WHEN** the fake landing answers a landed revision, is made unreachable with the words `remote hung up`, and is asked again
- **THEN** it answers landed from the copy, with the fakes' fixed moment as the time of the first answer, and `remote hung up`

#### Scenario: A landing after the last answer

- **WHEN** the fake landing answers of `main`, lands another revision on it, is made unreachable, and is asked of that revision
- **THEN** it answers not landed from the copy, with the time of its last answer

#### Scenario: Unreachable before any answer

- **WHEN** the fake landing is made unreachable before it answered anything, and landed and verdicts-of are asked
- **THEN** both answer unreadable with the words it was made unreachable with

### Requirement: The fake landing is cut off and reached again

A test SHALL be able to make the fake landing unreachable after its next
answer of one operation, as a remote that fails between two reads of one
act, and to make it reachable again (77).

#### Scenario: Cut off between two reads

- **WHEN** the fake landing is to be unreachable after it answers newest, newest and then verdicts-of are asked, it is made reachable, and verdicts-of is asked again
- **THEN** newest is read from the landing itself, the first verdicts from the copy, and the second from the landing itself

### Requirement: The fake projection serves its layouts

The fake projection SHALL serve a layout it rendered: a request whose
path names an ecosystem name and version the layout holds is answered
`200` with that artifact's metadata as its body; one naming a version the
layout lacks asks the core once and answers `200` where the core's answer
is held, and otherwise a status of `404`, `403` or `502` for absent,
refused or unreadable, with the answer's words as its body (86, 115).

#### Scenario: A version held and a version lacked
- **WHEN** the fake projection renders one version, then serves a request for it and a request for a second version the core answers refused
- **THEN** the first answer is `200` and asked the core nothing, the second is `403` carrying the refusal's words, and the test reads back both requests and the one version asked

#### Scenario: The fake scripted to serve none
- **WHEN** a test scripts the fake projection to serve none and asks it to serve a request
- **THEN** the answer is absent naming serving, and the core is asked nothing

### Requirement: The fake build answers what a checkout left

The fake build SHALL answer left, for a checkout a test names, with the
build identities the test scripted that checkout as holding, each with
its tasks, outcome and files, in the order scripted, and an empty list
for a checkout the test scripted nothing for; it SHALL record each
asking with the checkout it was given.

#### Scenario: A checkout scripted with two builds

- **WHEN** a test scripts a checkout as holding two build identities, one passed and one failed, and the core asks the fake build what that checkout left
- **THEN** the answer names both in the scripted order with their outcomes, and the fake's record holds one left naming the checkout

#### Scenario: A checkout scripted with nothing

- **WHEN** the core asks the fake build what a checkout no test scripted left
- **THEN** the answer is an empty list

### Requirement: The fake target answers the head it is handed

The fake target SHALL answer desired with the head the core hands it,
as a target that is pushed to does (88), and SHALL hold, per
installation, what it runs, or that it cannot be read, as a test sets.
Every call SHALL be recorded.

#### Scenario: The head handed

- **WHEN** the fake target's desired is asked with a head answering `i2`, and with one answering the channel empty
- **THEN** the first answers `i2` and the second absent

### Requirement: The fake target holds no marker where a test says so

Where a test says the fake target holds no marker, current and report
SHALL answer unreadable naming why after any apply, never the digest
applied (119).

#### Scenario: A fake that holds no marker

- **WHEN** a test says the fake target holds no marker, and a version is applied to an installation
- **THEN** current and report answer unreadable naming why, and the apply is recorded

### Requirement: The fake target reads only the settings a test lets it

The fake target SHALL read only the settings keys a test lets it read,
answering desired, current and apply unreadable naming the first other
key of an installation's settings, with nothing applied (45).

#### Scenario: A settings key the fake does not read

- **WHEN** a test lets the fake read `cache`, and an installation's settings hold `cache` and `token`
- **THEN** apply answers unreadable naming `token`, and nothing is applied

### Requirement: The fake policy lists a channel that comes after installations

A test SHALL be able to script the fake policy with a bound channel
coming after the installations it names, and with a policy for that
channel requiring a report of each. The fake policy SHALL answer both
as scripted, recording each call and faultable like every other (B.5).

#### Scenario: second scripted after first

- **WHEN** a test scripts `second` bound to `first`'s channel and coming after `first`, with a policy requiring a report of `first` by `deployer`
- **THEN** channels answers `second` coming after `first`, and policy-for `second` answers that requirement, both calls recorded

### Requirement: The fake projection records what it serves, and can serve none

The fake projection SHALL record every request and every version it
asked of the core, and a test SHALL be able to script it to serve none,
after which every request is absent naming serving (86, 115).

#### Scenario: Requests read back

- **WHEN** the fake projection serves two requests for versions its layout lacks, each of which the core answers held
- **THEN** the test reads back both requests and both versions asked

### Requirement: The fake roots bind a store and a drive store per root

The fake roots SHALL answer the root a test binds, or none, and, asked
for a root left, a fake store and a fake drive store of that root's own,
which a test holds handles to, absent for a root the test bound none
for; and SHALL record every asking (92).

#### Scenario: A root left asked

- **WHEN** a test binds `acme/site` and a root left `acme/app` with a store holding `v1.2.0`, and the core asks for `acme/app`
- **THEN** the core reads `v1.2.0` through that store, and the test's handle sees the asking

### Requirement: The fake store lists and removes cache entries with when each was pushed

The fake store SHALL stamp each name it makes or moves under `cache/`
with its clock, the fakes' fixed moment unless a test sets one, and
never the host's (logic-is-tested-as-units-and-few-tests-run-the-binary),
and SHALL let a test set an entry's moment, or none. It SHALL list and
remove cache entries as the store's contract says, keep the bytes a
removed name named, and record both operations (145, 54).

#### Scenario: A removed entry's bytes

- **WHEN** a test removes a cache entry from the fake store
- **THEN** the name is gone, the bytes it named are still held, and the record names the removal

#### Scenario: A moment a test sets

- **WHEN** a test sets the fake store's clock and a cache entry is then made
- **THEN** the listing answers the entry pushed at that moment

#### Scenario: A moment no test sets

- **WHEN** a cache entry is made in a fake store whose clock no test set
- **THEN** the listing answers the entry pushed at the fakes' fixed moment, the same on every run

### Requirement: The fake policy answers the keeping time a test sets

The fake policy SHALL answer thirty days, given, unless a test sets a
keeping time for every revision or for one, which it then answers as
written (145).

#### Scenario: A time set for one revision

- **WHEN** a test sets seven days at one revision and the core asks at another
- **THEN** the first is answered seven days written, and the other thirty days given

### Requirement: The fake policy answers the declarations a test sets

The fake policy SHALL answer declarations with what a test set for
every revision or for one, and with the one component `repository` over
every path under the given rule, with no output and no task, at a
revision given none; the call SHALL be recorded and faultable as
policy-for and channels are
(`the-policy-seam-answers-the-repositorys-declarations`).

#### Scenario: Declarations set for one revision

- **WHEN** a test sets declarations naming `lib` and `app` at one revision, and the core asks declarations at that revision and at another
- **THEN** the first answer is `lib` and `app` as set, and the second the one component `repository`, each call recorded

#### Scenario: Declarations made to fail

- **WHEN** a test scripts declarations to answer unreadable
- **THEN** declarations answer unreadable carrying the scripted words, and the call is recorded

### Requirement: The fake signer reads every listing but those a test names

The fake signer SHALL answer reads that it reads every listing, except a
listing whose verifier a test named as one it does not read; the call
SHALL be recorded (`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A listing the test named

- **WHEN** a test names `hello` as a listing the fake signer does not read, and reads is asked of `hello` and of `a public key`
- **THEN** the first is answered not read and the second read, each call recorded

### Requirement: The fake drive store keeps publishes, reports and refusals

The fake drive store SHALL keep in memory each publish, report and refusal
it is given, answer them back as the drive store's contract says, record
each call, and answer the sync a test sets, no backend where it sets
none. It SHALL answer its read from the source until a test makes it
unreachable, then as last read at the latest moment it answered from
the source, unreadable where it answered none. A test SHALL be able to
script any of these acts refused or unreadable.

#### Scenario: A refusal kept

- **WHEN** the core records a refused promotion through the fake drive store
- **THEN** the fake drive store's calls name the refusal with its act, its source and its words

#### Scenario: A record scripted unreadable

- **WHEN** a test scripts the fake drive store's record of a publish unreadable with the words `disk full`
- **THEN** recording a publish answers unreadable with `disk full`, the fake drive store holds no publish, and a refusal recorded meanwhile is held

### Requirement: The fake signer tells the run a scripted identity signs in

A test SHALL be able to script an identity of the fake signer as a CI
job's, signing in a run on a branch it names, or on no branch. The fake
SHALL then sign each claim as that identity in such a run at the
claim's revision, carrying the run in the signature's material, and
SHALL tell the run back at verify; an identity not so scripted SHALL
sign in no run. A test SHALL be able to forge a signature's run.

#### Scenario: main's CI job scripted

- **WHEN** a test scripts `main` as signing in a run on `main`, and the fake signs a provenance about revision `4f2a9c1` as `main`
- **THEN** verify names `main` and the run on `main` at `4f2a9c1`

#### Scenario: A key's identity

- **WHEN** the fake signs a claim as `desk`, which no test scripted as a CI job's
- **THEN** verify names `desk` and no run

#### Scenario: A run forged

- **WHEN** a test forges a signature of `main` as made in a run on `dev`
- **THEN** verify names `main` and the run on `dev`

### Requirement: The fake maker makes the target a test sets

The fake binding's maker of targets from definitions SHALL answer each
adapter's name with the fake target a test sets for it, or unreadable
with words a test gives, and SHALL record each name and definition it
is handed, in order. A name no test sets SHALL answer unreadable naming
it.

#### Scenario: A definition handed to the fake maker

- **WHEN** a test sets a fake target for `fly`, and the core hands the maker `fly` and a definition
- **THEN** the maker answers that fake target, and records `fly` and the definition as handed

#### Scenario: A definition the fake maker refuses

- **WHEN** a test sets the maker to answer `fly` unreadable with words of its own
- **THEN** the maker answers unreadable with those words, and records the call

### Requirement: The fake drive store keeps policies

The fake drive store SHALL keep in memory each policy it is given, holding
one once where its newest declares the same installations and channels
while it is reachable, and writing it whatever it holds once a test
makes it unreachable, as the drive store's contract says. It SHALL answer
them back, record each call, and let a test script a policy's record
refused or unreadable while the other records are held.

#### Scenario: A policy kept

- **WHEN** the core records a policy through the fake drive store
- **THEN** the fake drive store's calls name the record with the policy's revision, its installations and its channels, and its policies answer it

#### Scenario: A policy's record scripted unreadable

- **WHEN** a test scripts the fake drive store's record of a policy unreadable with the words `disk full`
- **THEN** recording a policy answers unreadable with `disk full`, the fake drive store holds no policy, and a publish recorded meanwhile is held

### Requirement: The fake signer tells a scripted identity as a member

The fake signer SHALL let a test script an identity as a member under a
root, by their principal's id and key, and SHALL tell each signature that
identity made as made by that member, and every other identity's with no
member, so the core's checks of a person's move are played over the fakes
(`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: A member scripted

- **WHEN** a test scripts `chuck` as the principal `sha256:7c2f…` under `acme`, and the fake signer verifies an envelope `chuck` signed
- **THEN** it names `chuck`, not expired, made by the member `sha256:7c2f…` with the key scripted

#### Scenario: A key's identity

- **WHEN** a test scripts `desk` with no member, and the fake signer verifies an envelope `desk` signed
- **THEN** it names `desk` and no member

### Requirement: The fake policy answers the installations a test sets

The fake policy SHALL answer installations, at a revision, the
installations a test set for that revision, ordered by component and then
name, each with its channel, whether it waits, its approvers and its
target's profile and settings, and an empty list at a revision given
none; the call SHALL be recorded and faultable as policy-for and
channels are (136).

#### Scenario: Installations set by the test

- **WHEN** a test sets `cache` of `web`, following `beta` of `web` with the target `nix_cache` and settings, at one revision, and asks installations at that revision and another
- **THEN** the first answer is `cache` of `web` as set, and the second an empty list

#### Scenario: Installations made to fail

- **WHEN** a test scripts installations to answer unreadable
- **THEN** installations answers unreadable carrying the scripted words, and the call is recorded

### Requirement: The fake drive store takes another host's append between a move's appends

The fake drive store SHALL let a test script a promotion that it appends to a
channel's chain just before its nth append to that channel, as another
host on the drive appends between two appends of one move, so that the
nth append is refused as not after the head.

#### Scenario: Another host's claim before the second append

- **WHEN** a test scripts a claim appended to `stable`'s chain before the fake drive store's second append to it, and a first promotion is appended with no predecessor and a second naming the first
- **THEN** the first is held, the scripted claim is held after it, and the second is refused naming the scripted claim as the head and the second as the promotion it refused

### Requirement: The fake policy answers the digests, members and first policy a test sets

The fake policy SHALL answer, for each revision, the policy's digest, its
roots with their digests and the members that a test sets. For the
digests, it SHALL answer those of no bytes and no root where the test sets
none. It SHALL answer the first policy that a test sets, and none where
the test sets none. It SHALL record each call and let a test script each
answer unreadable.

#### Scenario: Digests set for a revision

- **WHEN** a test sets, for revision B, a policy digest, the root `acme` with its digest and the member `chuck`, and the core asks what a signature at B is over
- **THEN** the fake policy answers them as set, and its calls name the revision

#### Scenario: A first policy set

- **WHEN** a test sets B as the first policy reached from the head, and the core asks for it
- **THEN** the fake policy answers B

### Requirement: The fake drive store keeps signed policies

The fake drive store SHALL keep in memory each signed policy it is given, once
by its envelope's digest, and SHALL answer them in the order recorded. Once
a test makes it unreachable, it SHALL answer them as last read. It SHALL
record each call, and let a test script a signed policy's record refused
or unreadable.

#### Scenario: A signed policy kept

- **WHEN** the core records a signed policy through the fake drive store
- **THEN** the fake drive store's calls name the record with its revision and its envelope's digest, and its signed policies answer it

#### Scenario: Signed policies as last read

- **WHEN** a test makes the fake drive store unreachable after it holds one signed policy
- **THEN** its signed policies answer that one as last read, with the time and the words the test sets

### Requirement: Each fake keeps its seam's contract

A fake's answers SHALL keep what Part B says of its seam, so that a
fake passes the conformance suite as a profile must (93): bytes held by
digest and never altered (73), the same bytes put twice held once (66,
5), a name moved only from where it is expected (70), a chain never
reordered (122).

#### Scenario: The same bytes put twice

- **WHEN** the fake store is given the same bytes twice
- **THEN** the second answer names the same digest and says the bytes were held already, and the store holds them once

#### Scenario: A name moved from where it is not

- **WHEN** the fake store is asked to move a name from a digest it is not at
- **THEN** it refuses naming the digest the name is at, and the name stays

#### Scenario: Attestations travel with their digest

- **WHEN** an attestation is attached to a digest the fake store holds
- **THEN** claims-of that digest answers it as attached, and claims-of a digest the store does not hold answers absent

#### Scenario: The drive store refuses a stale predecessor

- **WHEN** two promotions are appended to one channel naming the same predecessor
- **THEN** the first is held at the head and the second is refused naming the first as the head and the second as the promotion it refused

### Requirement: Each fake is scriptable per test

Each fake SHALL be set up by the test that uses it, with what its seam
holds (the revisions a branch has landed and their verdicts, the
outputs a build leaves and their identities and outcomes, the policy
for each audience, each channel with its component, and how each
channel moves, the signers and their identities, a projection's
ecosystem, an installation's channel head and what it runs), and SHALL
share that state with every copy the test hands to the core.

#### Scenario: A landing scripted for one test

- **WHEN** a test scripts the fake landing to have landed one revision on a branch, with two verdicts
- **THEN** landed answers yes for that revision and no for any other, and verdicts-of answers the two verdicts as scripted

#### Scenario: State seen through a copy

- **WHEN** a test keeps one handle to a fake store and puts bytes through a copy of it
- **THEN** the test's handle sees the bytes held

#### Scenario: The fake policy's channels

- **WHEN** a test scripts the fake policy with policies for `beta` of `lib`, which it says is auto, `stable` of `lib` bound to `beta`, and `edge` of no declared component at one revision only
- **THEN** channels at that revision answers `beta` of `lib` auto, `edge` manual and `stable` of `lib` manual and bound to `beta`, and at another revision only the two of `lib`, with the call recorded and faultable like policy-for

#### Scenario: A scripted following channel that takes prereleases

- **WHEN** a test scripts the fake policy with `nightly` auto with prereleases
- **THEN** channels answers `nightly` auto with prereleases

#### Scenario: A scripted auto channel bound to another

- **WHEN** a test scripts the fake policy with `next` of `lib` bound to `beta`, which it says is auto
- **THEN** channels answers `next` of `lib` auto and bound to `beta`, taking no prereleases of its own

#### Scenario: A scripted given held off

- **WHEN** a test scripts the fake policy with `canary` held off, auto, with the line `[channels.canary]`, and scripts no other
- **THEN** the channels answer carries `canary` held, with how it would move and its line, apart from the channels in force, which do not include it, and a fake scripted with none held carries an empty list held, the one call recorded and faultable as before

#### Scenario: The fake drive store's two components

- **WHEN** a test appends a promotion to `beta` of `lib` on the fake drive store
- **THEN** the chain of `beta` of `lib` holds it, and the chain of `beta` of `web` and of `beta` of no declared component are absent

### Requirement: The fake projection fetches what a test sets

The fake projection SHALL answer fetch, for an upstream and a pin, with
the bytes, address and checksum a test set for that upstream's version,
its metadata naming the pin's ecosystem name and version, and absent
naming the name, the version and the upstream for a version given none;
it reaches nothing outside the process, and records each fetch with the
upstream and the pin it was given (84).

#### Scenario: A version set and a version not set

- **WHEN** a test sets `left-pad` 1.3.0's bytes and checksum at an upstream, and the fake projection is asked to fetch 1.3.0 and 9.9.9 from it
- **THEN** the first answers those bytes, the address set, that checksum and metadata naming `left-pad` 1.3.0, the second is absent naming `left-pad`, 9.9.9 and the upstream, and the fake's calls record both fetches

#### Scenario: Bytes of another checksum set

- **WHEN** a test sets an upstream's version to serve bytes whose digest is not the checksum it gives
- **THEN** fetch answers those bytes and that checksum as set, so the core can refuse naming both

### Requirement: The fake policy answers the policy for upstream packages a test sets

The fake policy SHALL answer policy-for of upstream packages with the
required claims and signers a test set, marked as given or written as
set, and with the given for upstream packages, a fetch by the signers
set that may claim one, where the test set none (C.10).

#### Scenario: No upstream policy set

- **WHEN** a test sets signers of which `box` may claim a fetch, and no policy for upstream packages, and the fake policy is asked for one
- **THEN** it answers a fetch by `box`, marked as given

#### Scenario: An upstream policy set

- **WHEN** a test sets a written policy for upstream packages requiring a fetch by `ci`
- **THEN** the fake policy answers that fetch by `ci`, not marked as given

### Requirement: The fake build restores what a test scripts

The fake build SHALL answer restore of an output at a revision, given a
cache entry, with its build identity, a pass and the files the test
scripted the output as leaving at the revision, and absent naming the
output where the test scripted none; it SHALL record each asking with
the revision, the output, its task and the entry's build identity and
digest, and build nothing.

#### Scenario: An output scripted

- **WHEN** a test scripts `site` as leaving `dist/site` at a revision, and the core asks the fake build to restore `site` there with an entry of the build identity `b7e1`
- **THEN** the answer is `b7e1`, a pass and `dist/site`, and the fake's record holds one restore naming the revision, `site`, its task, `b7e1` and the entry's digest

#### Scenario: An output not scripted

- **WHEN** the core asks the fake build to restore an output no test scripted at the revision
- **THEN** the answer is absent naming the output

### Requirement: The fake policy answers the commit of timber's action a test sets

The fake policy SHALL answer, at every revision, the commit of timber's
action that a test sets, and none where the test sets none. It SHALL
record each call and let a test script its answer unreadable.

#### Scenario: A commit set

- **WHEN** a test sets `ac1f56638787cfcb935fb41984584ae95ca201f5` as timber's action's commit, and an apply reads the policy
- **THEN** the fake policy answers that commit, and its calls name the revision

### Requirement: The fake landing answers each branch's newest landing

The fake landing SHALL answer newest with each branch a test landed on,
at the revision it landed there last, and SHALL forget a branch a test
deletes, so newest no longer answers it. Once unreachable, it SHALL
answer newest from its copy as it answers landed (77, C.5).

#### Scenario: Landed twice and deleted

- **WHEN** a test lands `r1` and then `r2` on `main` and `r3` on `bolt/x`, then deletes `bolt/x`, and newest is asked
- **THEN** the fake answers `main` at `r2` alone, read from the landing itself

### Requirement: The fake landing answers scripted results at a revision

The fake landing SHALL answer checks-at with the results a test recorded
at a revision, apart from the verdicts recorded for it, SHALL record each
ask of it as a call of its own, and SHALL answer it as last fetched once
made unreachable, as it answers its other operations.

#### Scenario: Results beside verdicts

- **WHEN** a test records a verdict of `lint` for a revision and a result of `cli:test-tools` at it
- **THEN** verdicts-of answers `lint` alone, checks-at `cli:test-tools` alone, and the calls name each operation once

#### Scenario: Made unreachable

- **WHEN** checks-at answered once and the fake landing is then made unreachable with the words `no route`
- **THEN** checks-at answers the same results as last fetched, with `no route`

### Requirement: The fakes answer the store and the kept address a test sets

The fake policy SHALL answer, at every revision or at one, the store and the
sign-in names that a test sets, and none where it sets none. A fake SHALL answer
the kept address that a test sets for an installation, and none where it
sets none. Each SHALL record its calls and let a test script its answer
unreadable.

#### Scenario: A store and an address set

- **WHEN** a test sets the store `awssm://eu-west-1` and the same address as kept for `site/live`, and the core applies `site/live`
- **THEN** each fake answers what was set, and the calls name the revision and the installation

### Requirement: The fake landing names the judging revision a test scripts

The fake landing SHALL answer, for a revision a test lands on a branch
naming a judging revision, landed with that judging revision, and for a
revision landed naming none, landed with none, as last fetched as well
as from itself (C.5). It SHALL check no history: the test chooses the
revision it names.

#### Scenario: A landing scripted with its judging revision

- **WHEN** a test lands `7b0e3d9` on `main` naming `4f2a9c1` as its judging revision, and landed is asked of `7b0e3d9`
- **THEN** the fake landing answers landed with the judging revision `4f2a9c1`

#### Scenario: A landing scripted with none

- **WHEN** a test lands `4f2a9c1` on `main` naming no judging revision, and landed is asked of it
- **THEN** the fake landing answers landed with no judging revision

#### Scenario: The judging revision as last fetched

- **WHEN** the fake landing answers a revision landed with its judging revision, is made unreachable, and is asked again
- **THEN** it answers landed with the same judging revision from the copy

### Requirement: The fake policy answers the workflow's policy that a test sets

The fake policy SHALL answer, for timber's workflow, the channel
patterns, the installations, the commit of timber's action and the store
that a test sets for the checkout, and none of each where the test sets none. It
SHALL answer none of what a test sets at a revision there. It SHALL
record each call and let a test script its answer unreadable.

#### Scenario: A commit set

- **WHEN** a test sets `ac1f56638787cfcb935fb41984584ae95ca201f5` as timber's action's commit, and the core makes the workflow
- **THEN** the fake policy answers that commit, and its calls hold the one ask, which names no revision

#### Scenario: An installation at a revision alone

- **WHEN** a test declares an installation at a revision, and sets nothing for the checkout
- **THEN** the workflow's policy names no installation

### Requirement: The fake target answers the output settings a test sets

The fake target SHALL answer, of an installation, each setting a test
says names outputs, with the outputs the handed settings give it, a
string one and a list each, and whether the test says it is required. It
SHALL answer unreadable naming a required one that the settings do not
give, none for another left out, and none where a test sets none. It
SHALL record the asking as it records each other.

#### Scenario: A list and a string

- **WHEN** a test says `files` and `archive` name outputs, and the target is asked of settings naming `files = ["a", "b"]` and `archive = "c"`
- **THEN** it answers `archive` with `c`, and `files` with `a` and `b`

#### Scenario: A required one left out

- **WHEN** a test says `files` names outputs and is required, and the target is asked of settings with no `files`
- **THEN** it answers unreadable naming `files`

#### Scenario: Nothing set

- **WHEN** a test sets no output setting, and the target is asked
- **THEN** it answers none

### Requirement: The fake policy answers the signers a test sets

The fake policy SHALL answer the signers a test sets at a revision, else
those it sets at every revision, and else each signer that the policies
it holds for that revision name, once each with all they let it claim.
It SHALL record each call and let a test script its answer unreadable.

#### Scenario: Signers set at a revision

- **WHEN** a test sets `laptop` and `main` at every revision and `main` alone at `7b0e3d9`
- **THEN** the fake policy answers `main` alone at `7b0e3d9`, and both at any other revision

#### Scenario: No signers set

- **WHEN** a test sets no signers, and requires provenance by `host` for acceptance and names `host` a promoter of `beta`
- **THEN** the fake policy answers `host` once, as one that may claim a provenance and a promotion

### Requirement: The fake policy answers the unknown keys a test sets

The fake policy SHALL hold the unknown keys that a test sets at a revision.
Asked of that revision in the plain way, each answer SHALL be unreadable
naming the first of them. Asked as of an older revision, each answer SHALL
be what the test set for the revision, and the unknown keys SHALL be those
set.

#### Scenario: A key set at one revision

- **WHEN** a test sets one unknown key at a revision and none at another
- **THEN** the channels of the first are unreadable naming the key, those of the first as of an older revision are answered, and the second is answered in both ways

### Requirement: The fake policy answers one audience unreadable each time

Where a test says that the policy for an audience cannot be read, the fake
policy SHALL answer it unreadable with the test's words each time it is
asked, at every revision, and every other audience as scripted.

#### Scenario: One channel's policy

- **WHEN** a test says that the policy for `stable` cannot be read, with the words `bad table`, and `stable` is asked twice and `beta` once
- **THEN** `stable` is unreadable with `bad table` both times, and `beta` is answered as scripted

### Requirement: The fake landing names the results a test sets

The fake landing SHALL answer the results, the empty set or the earlier
landing that a test sets for a revision, read a result in a form of its own that a test
writes, and give a command that names the branch, the revision and the
check, and SHALL record each asking.

#### Scenario: A result set

- **WHEN** a test sets a result of `app:build` for a revision, and the landing is asked for the revision's results
- **THEN** it answers that result, and the record has the asking

#### Scenario: Nothing set

- **WHEN** a test sets none
- **THEN** the answer is that no landing says anything of results

### Requirement: The fake landing answers scripted asks

The fake landing SHALL answer an ask for checks with the state a test
scripted for each check, and waiting for one it scripted none for. It
SHALL record each ask as a call of its own, with its branch, its revision
and its checks, SHALL refuse one as a test scripts it, and SHALL answer
unreadable with its words once made unreachable, never from its copy.

#### Scenario: One check scripted

- **WHEN** a test scripts `shop:load-test` running, and it is asked for with `shop:accessibility`
- **THEN** the answer gives the first running and the second waiting, and one call names both

#### Scenario: Made unreachable

- **WHEN** the fake landing is made unreachable with the words `no route`, and a check is asked for
- **THEN** the ask is unreadable with `no route`

### Requirement: The fake policy answers the tools a test sets

The fake policy SHALL answer, at a revision and for the checkout, the tools
told of each deploy that a test set, and none where it set none. The call
SHALL be recorded and faultable as installations is.

#### Scenario: A tool set at one revision

- **WHEN** a test sets `tracker`, told of `site/production`, at one revision, and asks that revision and another
- **THEN** the first answer is `tracker` as set, and the second is none

### Requirement: The fake tools record what they are told

The fake tools SHALL record each state that a tool is told, in order among
the calls of the other seams, with the deploy and the names of the keys it
was handed, and each untold line. A test SHALL be able to make a tool take
nothing, with words of its own.

#### Scenario: A tool made to fail

- **WHEN** a test makes `tracker` take nothing, answering `503`, and an apply deploys
- **THEN** the fake records `started` and `succeeded` as tried, and two untold lines that hold `503`

### Requirement: The fake target reports a note that a test sets

The fake target SHALL answer, in each report of an installation, the note that
a test set for it, and none where it set none.

#### Scenario: A note set for one installation

- **WHEN** a test sets a note for `cli/jira`, and applies `cli/jira` and `site/production`
- **THEN** the report of `cli/jira` holds the note, and that of `site/production` holds none

### Requirement: The fake target says what a test sets of who gives its credentials

The fake target SHALL answer that what runs an installation gives its
credentials for each thing that a test names, a CI service, a kind or a
schedule by its name, and for no other. It SHALL answer no where a test
names none. It SHALL record the asking as it records each other.

#### Scenario: One CI service set

- **WHEN** a test says that the CI service `builds` gives the target's credentials, and the target is asked of `builds`, of the CI service `other` and of the kind `builds`
- **THEN** it answers yes, no and no, and its record holds the three asks

#### Scenario: Nothing set

- **WHEN** a test names nothing, and the target is asked of the CI service `builds`
- **THEN** it answers no

### Requirement: The fake target fills in what a test sets

The fake target SHALL give a table's settings as written, but for each key
that a test says it fills in where one thing runs the installation. It SHALL
record the asking as it records each other.

#### Scenario: One key set

- **WHEN** a test says that the target fills in `credential` where the CI service `builds` runs the installation, and it is asked of a table with none and of one that names `OWN`
- **THEN** the first is given with the test's `credential`, and the second as written, and its record holds both asks

### Requirement: The fake tools give the credential that a test sets

The fake tools SHALL answer the credential that a test says one thing that
runs a deploy gives a tool, and none for any other. They SHALL answer
unreadable for a tool that a test says nothing defines.

#### Scenario: One credential set

- **WHEN** a test says that the CI service `builds` gives `tracker` the credential `BUILDS_TOKEN`, and it is asked of `builds` and of the kind `builds`
- **THEN** the first answer is `BUILDS_TOKEN`, and the second is none

### Requirement: The fakes give the words of a CI service that does not exist

The fakes' binding SHALL give the words of the CI service `builds`, which
no profile knows, so a test of the core tells the words that the core was
given from words of its own.

#### Scenario: The fakes bound

- **WHEN** a test binds the fakes and sets no words
- **THEN** the words are for the service `builds`, each names `Builds`, and none names `GitHub`

### Requirement: The fake signer records what each envelope was told as

The fake signer SHALL record with each verify whether it was asked of a
claim of timber's or of a merge queue's result, and SHALL answer both by the
same signatures. It SHALL answer the listing that a test scripts for an
identity's signatures, and none otherwise.

#### Scenario: Both recorded

- **WHEN** one envelope is verified as a claim and then as a result
- **THEN** both answer the same, and the calls name the one and then the other

#### Scenario: A scripted listing

- **WHEN** a test scripts a listing for `studio`, and the listing is asked of an envelope by `studio` and of one by `box`
- **THEN** the first answers that listing and the second none

### Requirement: The fake ledger of a trust domain keeps its entries in memory

The fake of the trust domain's ledger SHALL hold its entries in memory,
answer them in order with their numbers and a leaf of its own form that
is the same on every read and differs between entries, take an append
only after its head, record every call, and answer unreadable carrying
a test's scripted words.

#### Scenario: Two entries appended

- **WHEN** a test appends two entries to the fake ledger, each after the head it read, and reads the entries twice
- **THEN** both reads answer entries 1 and 2 with the same two leaves, the leaves differ, and each call is recorded

#### Scenario: The ledger made to fail

- **WHEN** a test scripts the fake ledger's entries to answer unreadable
- **THEN** entries answers unreadable carrying the scripted words, and the call is recorded

### Requirement: The fake policy answers the domains a test sets

The fake policy SHALL answer domains with the roots and digests that a
test set for every revision or for one, and an empty list at a revision
given none; the call SHALL be recorded and faultable as policy-for and
channels are (`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A domain set for one revision

- **WHEN** a test sets the domain `sha256:9be0…` under `local` at one revision, and the core asks domains at that revision and at another
- **THEN** the first answer is `local` with `sha256:9be0…`, and the second an empty list, each call recorded

### Requirement: The fakes make a person's key in software

The fakes SHALL make, from a seed, a plain `ssh-ed25519` key that signs
a message in the namespace it is given, a key of each of the two
security key types whose signature always leaves the user-presence flag
unset, since no person touched it, and a key that gives no signature,
each through weir-sign's signer of a person's act, reaching no device
and no tool (`no-gate-task-signs-with-a-persons-key`,
`every-tool-takes-a-passkey-and-both-security-key-types`).

#### Scenario: A plain key and a security key that no one touched

- **WHEN** a test signs one message in `timber-key` with a software `ssh-ed25519` key, and again with a software `sk-ssh-ed25519` key
- **THEN** weir-sign's check takes the first signature as one with no touch, and refuses the second for its user-presence flag

#### Scenario: A key that gives no signature

- **WHEN** a test asks the key made to give no signature to sign a message
- **THEN** it answers a refusal carrying the test's words, and signs nothing

### Requirement: The fake ledger takes an entry a test writes as held

The fake of the trust domain's ledger SHALL take an entry that a test
writes at the head with no check, as a host's copy holds an entry that
a host pushed, so that the core's check of each entry's proof runs over
it (`a-key-event-counts-only-with-its-domains-proof`).

#### Scenario: An entry with no owner's signature

- **WHEN** a test writes into the fake ledger an entry that registers a machine's key with no owner's signature
- **THEN** entries answers it as held, and the core counts it for nothing

### Requirement: The fake keys answer what a test sets

The fake of the keys' seam SHALL answer, for each domain a test sets,
each key's principal, registration and revocation, and each act's
standing as the test scripts it by the act's envelope or its place, or by
the heads that the test sets. It
SHALL answer an act it is told nothing of as counting for good where its
key is held and not revoked. It SHALL record each call and let a test
script each answer unreadable.

#### Scenario: An act scripted to wait

- **WHEN** a test scripts the act of `chuck`'s move to wait, and the core asks how it stands
- **THEN** the fake answers waiting, and its calls name the domain, the key and the place

#### Scenario: An act told nothing of

- **WHEN** a test sets `chuck`'s key as held, and the core asks how an act of it stands
- **THEN** the fake answers that it counts for good

#### Scenario: A domain no test set

- **WHEN** holder is asked in a domain that no test set
- **THEN** the fake answers unreadable naming the domain, and unheld says that the host holds no ledger of it

### Requirement: The fake drive store places each envelope it holds

The fake drive store SHALL give each event it holds its number, from 1 in
the order recorded, and SHALL answer the place of an envelope by it. It
SHALL let a test script an envelope as held with no place yet.

#### Scenario: Two records placed

- **WHEN** a test appends a promotion and then records a signed policy, and asks the place of each
- **THEN** the numbers are 1 and 2

### Requirement: The fake signer lists a scripted identity by a key

A test SHALL be able to script an identity of the fake signer as listed by a
key, and the fake SHALL then say that its listing names a key. An identity not
so scripted SHALL be told as none, so a test that scripts neither a key nor a
run still sees its policy's move refused as made in no run.

#### Scenario: A computer scripted

- **WHEN** a test scripts `studio` as listed by a key, and the fake signs a promotion as `studio`
- **THEN** the fake says that `studio`'s listing names a key, and verify names `studio` and no run

#### Scenario: An identity not scripted

- **WHEN** the fake is asked of the listing of `desk`, which no test scripted
- **THEN** it says that the listing names no key

### Requirement: The fake landing names the signed results a test scripts

A test SHALL be able to script the signed results that a landed revision's
commit names, each by its check, its system and its digest, and a signed
result that the fake reads back from its envelope's own bytes. Results-of
SHALL answer the first for that revision alone.

#### Scenario: A landing scripted with a result

- **WHEN** a test lands `7b0e3d9` on `main` naming a result of `site:release`, and results-of is asked of it and of the landing before it
- **THEN** the first answer names that result, and the second says nothing of any

### Requirement: The fake drive store answers its tree

The fake drive store SHALL answer tree with a size that counts each
event it holds, and a root that is a function of that size alone, and absent where it
held none, so the core's write of a head runs over it.

#### Scenario: Two writes

- **WHEN** a test records a publish and a refusal in the fake drive store and asks its tree
- **THEN** it answers the size 2, and asked again after a third write, the size 3 and another root

### Requirement: The fake signer signs a note with a key made in software

The fake signer SHALL answer note key and sign a note with an Ed25519
key made in software that a test sets, so a signed note it answers
verifies under that key's public half; where the test sets none, it
SHALL refuse a note, naming the identity.

#### Scenario: A note the fake signs

- **WHEN** a test sets a software key on the fake signer and asks it to sign a checkpoint's text
- **THEN** the signed note verifies under the key's public half, which note key answers

### Requirement: The fake ledger of a trust domain holds a store's head

The fake ledger of a trust domain SHALL hold a store's head appended
after the head its caller read, as it holds a key event, and answer it
among the entries in order.

#### Scenario: A head after a key event

- **WHEN** a test appends a machine's key event and then a store's head to the fake ledger
- **THEN** entries answers both in order, the head with its checkpoint as appended

### Requirement: The fake store lists signed results as the stores do

The fake store SHALL list each name under `cache/runs/` among its cache
entries, as `runs/` and the rest of the name, SHALL remove an entry only at
the digest and the moment given, and SHALL let a test read the moment that
each name under `cache/` was made at.

#### Scenario: A result beside an entry

- **WHEN** a signed result and a build's entry are named in the fake store
- **THEN** the listing has both, and the result's moment is the fake's clock

#### Scenario: An entry pushed again

- **WHEN** an entry is listed, named again after the clock moved, and removed as it was listed
- **THEN** the removal is refused naming the later moment

### Requirement: The fake landing answers the recent landings that a test dates

The fake landing SHALL let a test give a landing a date, or none that can be
read, and lines that cannot be read, and say that a branch or a tag still
reaches it after its branch is deleted, and SHALL answer the recent landings
by that. It SHALL let a test make the clone one
that is not whole, and refuse the question then.

#### Scenario: A dated landing of a deleted branch

- **WHEN** a test dates a landing of `bolt/x` that names a result, deletes `bolt/x`, and says that the landing is still reached
- **THEN** the landing is answered for a moment before its date, and not for one after it

#### Scenario: A landing with no date and one with a line

- **WHEN** a test gives one landing no date that can be read, and another, of the branch asked about, a line that cannot be read
- **THEN** both are answered, the first last and with no date, the second with its line and as the branch's

#### Scenario: A clone that is not whole

- **WHEN** a test says that the clone is shallow
- **THEN** the recent landings are refused, and the newest landings are answered as before

### Requirement: The fake policy answers what starts a publish as a test sets it

The fake policy SHALL answer what starts a publish, with a build's project and
region, as a test sets it at a revision and for the checkout, each on its own,
and none where the test sets none. It SHALL record each call and let a test
script its answer unreadable.

#### Scenario: Set at a revision

- **WHEN** a test sets the kind `timber/publish` at a revision, and nothing for the checkout
- **THEN** the fake policy answers the kind at that revision, and none for the checkout

### Requirement: The fake target keeps its version's moves where a test says so

The fake target SHALL keep no moves until a test says that it does. It SHALL then
answer keeps-moves with yes, and SHALL record each version that keep-moves hands it,
as it records the version of an apply.

#### Scenario: A version that runs

- **WHEN** a test says that the target keeps moves, and an apply finds the version running already
- **THEN** the fake target holds one keep-moves with that version, and no second apply

### Requirement: The fake drive store keeps starts and runs

The fake drive store SHALL keep each start, begin, end, lapse and ask in the order
given and answer an installation's events by it. A test SHALL be able to place
another writer's event before the core's own, hold a record as waiting for the
cloud, and script each record refused or unreadable.

#### Scenario: Another computer's begin first

- **WHEN** a test places another run's begin before the core's, and an apply runs under that start
- **THEN** the core's begin does not count, and the fake target records no call
