# seam-contracts Specification

## Purpose
The eight seams of Part B as the one interface each by which timber's
core reaches a store, a build, a landing, a signer, a policy, a
projection, a target and a keeper, with the values that cross them and
the answers they give.

## Requirements

### Requirement: One interface per seam
Each seam of Part B SHALL be exactly one interface holding that seam's
operations and no other: the store (66 to 72, 138, 145), the build (74,
75, 139), the landing (77, 78, 145), the signer (79, 80,
`a-listed-signer-that-cannot-be-read-is-unreadable`), the policy (82,
131, 136, 145, `the-policy-seam-answers-the-repositorys-declarations`),
a projection (84 to 86, 137, 140), a target (88 to 91) and the drive store
(120, 121). A profile implements one interface and nothing of the core
(core.2).

#### Scenario: Each seam's operations
- **WHEN** a reader lists the operations of each seam's interface
- **THEN** the store has put-bytes, put-artifact, put-copy, attach, claims-of, name, resolve, read, bytes-of, versions, cache-entries and remove-cache-entry; the build has ensure, report, left and restore; the landing has landed, verdicts-of, newest, naming-since, results-of, read-result, again, checks-at and ask-checks; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept, declarations and domains; a projection has pack, render, serve, pinned, requires, satisfying and fetch; a target has desired, current, apply, keeps-moves, keep-moves, report, credentials, outputs, settings-handed and run-gives-credentials; the drive store has append and chain; the trust domain's ledger has entries and append; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile

### Requirement: The types that cross a seam

Every value an operation takes or gives SHALL be a type defined with the
seams, in the statement's words, and nowhere else: those "The seams
define the types of bytes, builds and claims" and "The seams define the
types of policies, channels and ranges" name. Every such type SHALL be
readable by a program (57).

#### Scenario: A value written and read back

- **WHEN** any value of these types is written in its machine-readable form and read back
- **THEN** it is the same value

#### Scenario: A cache entry is no artifact

- **WHEN** a cache entry is written in its machine-readable form
- **THEN** it names a build identity and a digest and nothing else, and reading it as artifact metadata is rejected

#### Scenario: A requirement keeps the manifest's spelling

- **WHEN** a requirement naming a scoped name and a range with an operator and a prerelease is written in its machine-readable form
- **THEN** it names that name and that range, character for character, and reads back as the same requirement

#### Scenario: A declared channel names its component

- **WHEN** a channel a policy declares is written in its machine-readable form
- **THEN** it names the channel's name, its component or that the repository declares none, and how it moves in the gate's words: `policy`, `auto` or `manual`; `promotes_from`, the channel it is bound to, where it is bound; `after`, the installations it comes after, where an `after` makes it; and `prereleases` where an auto channel bound to no other takes them

#### Scenario: A channel spelled

- **WHEN** the channel `beta` of no declared component and the channel `beta` of `lib` are spelled
- **THEN** they are `beta` and `lib/beta`, and the two are not equal

### Requirement: A digest is a function of bytes alone

A digest SHALL be computed from bytes alone, and the same bytes SHALL
give the same digest on every host and in every store (1). A text
that is not a digest SHALL be rejected when read as one, naming the
text.

#### Scenario: Same bytes, same digest

- **WHEN** the digest of two equal byte sequences is computed
- **THEN** the two digests are equal, and differ from the digest of any other byte sequence in the tests

#### Scenario: A text that is not a digest

- **WHEN** a text with no algorithm, or a digest of the wrong length or with characters outside its alphabet, is read as a digest
- **THEN** it is rejected, naming the text

### Requirement: An artifact says what its bytes are

Artifact metadata SHALL name the ecosystem whose form it takes, its
name in that ecosystem and its version (4). Index metadata SHALL name
one component and one version, and an index SHALL name every artifact
of that component at that version by digest (6, 110). Index metadata
SHALL also name the revision it was published from and the publishing
repository by its remote's owner and name, each where it has one, and
index metadata naming neither SHALL still be read (13, 138).

#### Scenario: Metadata with a part missing

- **WHEN** artifact metadata is made with an empty ecosystem, name or version
- **THEN** it is rejected, naming the part that is missing, and no metadata is made

#### Scenario: An index names its artifacts

- **WHEN** index metadata is made for a component, a version and a set of artifacts
- **THEN** it names each artifact's digest and metadata, and every artifact it names carries that version

#### Scenario: An index names where it came from

- **WHEN** index metadata naming a revision and the repository `acme/site` is written in its machine-readable form and read back
- **THEN** it is the same value, naming that revision and that owner and name

#### Scenario: An index that names no origin

- **WHEN** index metadata in the machine-readable form that names no revision and no repository is read
- **THEN** it is read, naming neither, and written again it gives the same form

### Requirement: A claim is about one digest by one signer

A claim that timber signs SHALL be about one digest, SHALL name its kind and the
revision it was made for, and SHALL name the build identity where it
has one (7, 13). A signed envelope SHALL have a digest of its own by
which a promotion names its predecessor (105, 120). An envelope holding
a claim of timber's form SHALL hold exactly one claim and the
signature of exactly one signer, and one holding any other number of
signatures SHALL be read as no claim of timber's form (7).

#### Scenario: A second signature

- **WHEN** a second signature is added to a move's envelope
- **THEN** it is read as no claim of timber's form, and a move that names it as its predecessor names another digest

#### Scenario: A claim with no build identity

- **WHEN** a claim is made with a revision and no build identity
- **THEN** it is a claim, and reading it back answers no build identity rather than an empty one

#### Scenario: An envelope's digest

- **WHEN** the same signed envelope is held in two places
- **THEN** both answer the same envelope digest

#### Scenario: A claim carried inside another

- **WHEN** a claim holds another party's signed envelope as found
- **THEN** reading the claim back answers that envelope byte for byte as it was made (12)

#### Scenario: Another party's envelope with two signatures

- **WHEN** a claim carries an envelope signed twice, each signature with its own key id
- **THEN** reading the claim back answers both signatures with their key ids, in the order made

#### Scenario: Timber's form with two signatures

- **WHEN** an envelope holding a claim of timber's form carries two signatures
- **THEN** it is read as no claim of timber's form

### Requirement: Four answers, and no other

Every seam operation SHALL answer what was asked, or absent, refused or
unreadable, and nothing else: no operation answers an error of another
kind, an empty value for a failed read, or unknown (58, core.19).
Absent, refused and unreadable SHALL each name the seam and the
profile that answered.

#### Scenario: Absent is not refused

- **WHEN** a store is asked to read a digest it does not hold
- **THEN** the answer is absent, naming the digest, and never refused or unreadable

#### Scenario: A failed read is not empty

- **WHEN** a store cannot be reached while it is asked for the claims of a digest
- **THEN** the answer is unreadable, naming what could not be read, and never an empty list of claims

### Requirement: A refusal carries the source's own words

A refusal SHALL name what Part B says that refusal names, and an
unreadable answer SHALL name what could not be read; each SHALL carry
the refusing or failing source's own words verbatim, where it gave
any, beside timber's own (59, core.19).

#### Scenario: The source's words kept

- **WHEN** a store refuses with words of its own
- **THEN** the refusal carries those words unchanged, byte for byte, beside the reason timber gives

#### Scenario: What each refusal names

- **WHEN** a name is refused because it is at another digest (70), an append because its predecessor is not the head (120), an ensure because outputs could not be made (74), or a verify because no signer the policy names made the attestation (80)
- **THEN** the refusal names, in turn, the digest the name is at or that it is at nothing, the claim at the head and the promotion refused, each output not made, and the signers it was checked against

### Requirement: The store's contract

The store SHALL answer put-bytes with the digest and whether it held
the bytes already (66, 5); put-artifact with the artifact's digest
(67); attach with the attestation held beside its digest (68, 8);
claims-of with every attestation as attached, or absent (69); name
with the name moved, or refused naming where it is (70); resolve with
a digest, or absent (71); and read with what the digest holds, or
absent (72).

#### Scenario: A name moved only from where it is expected

- **WHEN** name is asked to move a name from a digest it is not at
- **THEN** the answer is refused, naming the digest the name is at, and the name does not move

#### Scenario: A name made from nothing

- **WHEN** name is asked to move a name that names nothing, from nothing
- **THEN** the name is made

#### Scenario: An artifact read back

- **WHEN** read is asked for the digest put-artifact answered
- **THEN** it answers the artifact's metadata and the digests it names

#### Scenario: A name's versions listed

- **WHEN** the store names `artifact/eco/site@1.0.0`, `artifact/eco/site@1.1.0` and `artifact/eco/site-cli@1.0.0`, and the versions of `eco` `site` and of `eco` `web` are asked
- **THEN** the first answer is 1.0.0 and 1.1.0 and no other, and the second is the empty list, neither absent nor refused

### Requirement: The store gives what it holds by a digest alone

The store SHALL take a digest, and never a name, where it answers bytes, a
manifest or attestations, and where it attaches one. Resolve SHALL answer a
name's digest and nothing of what the digest holds
(`every-act-resolves-a-name-to-a-digest-first@9fcc1b417272`).

#### Scenario: A publish repeated

- **WHEN** a landed revision is published a second time
- **THEN** past the landing's cache entries, the version's name is resolved first, and each read is of the digest it named or of one that its index names, as the conformance scenario `the same revision again` holds

#### Scenario: A version that a record names

- **WHEN** `timber verify` checks a version whose record names its index
- **THEN** that index is read by its digest first, and no name is resolved, as the conformance scenario `a verdict from a signer the policy does not name` holds

### Requirement: The build's contract

The build SHALL answer ensure, given a revision and every output
declared in one asking, each with the build task the policy names for
it, with those outputs present, or refused naming each output it could
not make (74); and report, given an output and its build task, with the
build identity the output came from, the build's outcome, and where its
files are (75). It SHALL take each task from what it is handed and
read no policy
(`the-policy-seam-answers-the-repositorys-declarations`).

#### Scenario: Outputs that could not be made

- **WHEN** ensure is asked for three outputs and the build can make two
- **THEN** the answer is refused, naming the one it could not make

#### Scenario: Each output handed with its task

- **WHEN** the core ensures the outputs `site` and `server` at a revision whose declarations name the tasks `web:build` and `app:build` for them
- **THEN** the build is handed `site` with `web:build` and `server` with `app:build`, and report of `site` is handed `web:build`

#### Scenario: What a checkout left

- **WHEN** left is asked of a checkout whose build state holds the outputs of two build identities
- **THEN** the answer names both, each with its tasks, its outcome and where its files are, and names no build identity the checkout's build state does not hold

#### Scenario: A checkout that ran nothing

- **WHEN** left is asked of a checkout whose build has recorded no run
- **THEN** the answer is an empty list, which is neither absent nor unreadable

### Requirement: The landing's contract

The landing SHALL answer landed with whether a branch has landed a
revision (77), and verdicts-of with every verdict recorded for a
revision, each naming its check, its build identity, its outcome and
its signer, with its signed envelope as the landing recorded it, and
where the landing found it, in the landing's own words (12, 78).

#### Scenario: A revision with no verdicts

- **WHEN** verdicts-of is asked for a revision the landing recorded no verdict for
- **THEN** it answers an empty set of verdicts, which is not absent and not unreadable

#### Scenario: Where a verdict was found

- **WHEN** verdicts-of answers a verdict
- **THEN** the verdict says where the landing found it

#### Scenario: An answer read from the remote

- **WHEN** landed or verdicts-of is answered while the landing's remote answers
- **THEN** the answer says it was read from the landing itself

#### Scenario: An answer read as last fetched

- **WHEN** landed or verdicts-of is answered while the landing's remote does not answer, from a copy the host fetched before
- **THEN** the answer says it was read from the copy, with the time the copy was fetched and the remote's words verbatim, and it is neither refused nor unreadable

### Requirement: The landing says when a merge runs a check

The landing SHALL answer, for a branch, the revision that judged a merge, the
merged revision and a check, that the check runs before the merge, after it, or
never, by its own policy of checks at the revision that judged it. A policy or
a task that it cannot read SHALL be unreadable, never a check that does not
run. A landing with no such policy SHALL answer absent.

#### Scenario: A gate that names the check, or a tag of its task

- **WHEN** the gate of `main` requires `web:dist`, or a tag that moon's files give that task
- **THEN** the check runs before the merge

#### Scenario: A gate that names neither

- **WHEN** the gate of `main` requires `web:lint` alone, or no table gives the branch a gate
- **THEN** `web:dist` never runs

#### Scenario: A policy in a form that the reader does not know

- **WHEN** sluice's policy holds a key that the reader of this timber refuses
- **THEN** the answer is unreadable in the reader's words

### Requirement: The signer's contract

The signer SHALL answer sign with the claim signed in the identity of
the party running timber, or absent when no identity is at hand
(79); verify with which of the signers given made an attestation,
or refused when none did (80); and reads with whether a listing's
verifier is of the profile's own form, one that cannot be read included.
A signature by an identity that has expired SHALL be answered as made by
that signer and expired, never as current and never as absent (81).

#### Scenario: An expired signer

- **WHEN** verify is asked of an attestation whose signer's identity has expired
- **THEN** it answers that signer, marked expired

#### Scenario: A listing of the profile's form

- **WHEN** reads is asked of the listing that the profile's own rig names its identity by
- **THEN** it answers that the profile reads it

#### Scenario: A listing of no profile's form

- **WHEN** reads is asked of a listing whose verifier is `hello`
- **THEN** it answers that the profile does not read it, and the profile reaches nothing to answer

### Requirement: The policy's contract

The policy SHALL answer policy-for, given a repository at a landed
revision and an audience of acceptance, the claims each version
requires, a channel with its component, or a layout, with the claims
required, each with the signers that may make it and what each may
claim (82), or absent where no policy is declared. The policy for
acceptance SHALL name no channel (83). The policy seam SHALL have no
operation for the held givens apart from channels (136).

#### Scenario: Acceptance names no channel

- **WHEN** policy-for is asked for acceptance
- **THEN** its answer names no channel, and requirements for acceptance cannot be made naming one

#### Scenario: The channels and policy-for agree on a binding

- **WHEN** channels answers a channel bound to another, and policy-for is asked for that channel at the same revision
- **THEN** both name the same channel it is bound to

#### Scenario: A channel's promoters

- **WHEN** policy-for is asked for a channel
- **THEN** it names the signers whose promotion of that channel counts, each with what it may claim

#### Scenario: A channel's approvers

- **WHEN** policy-for is asked for a channel whose policy names who may ask for it, and for one whose policy names none
- **THEN** the first names those signers, and the second names none, which a check reads as any signer the policy lets claim a promotion

#### Scenario: A given held off

- **WHEN** the channels are asked at a revision whose policy holds a given the repository has not switched on
- **THEN** the one answer carries the channels in force and, apart from them, the held given marked held, naming its component, how it would move and the line that would switch it on, and no channel is both in force and held

#### Scenario: A channels answer written and read back

- **WHEN** a channels answer holding a channel in force and a given held off is written in its machine-readable form and read back
- **THEN** it is the same value, the held given naming the channel, its component or that the repository declares none, how it would move and its line, apart from the channels in force

### Requirement: A projection's contract

A projection SHALL answer pack, given an output at a build identity and,
where the bytes are an artifact's, the version, the component the output
belongs to, the component's declared outputs as the build left them, and
a way to ask whether the component's paths hold a path of the
repository, with the ecosystem's own bytes, their metadata only where a
version was given, and whether the same outputs and version, or the same
build identity, pack to the same bytes (84, 87, 100, 110, 123).

#### Scenario: A projection that cannot promise the same bytes
- **WHEN** pack answers bytes it cannot promise to make again
- **THEN** its answer says so

#### Scenario: An output packed as an artifact
- **WHEN** pack is given an output, a build identity and a version
- **THEN** its answer carries metadata naming the ecosystem, the name and that version

#### Scenario: An output packed as a cache entry
- **WHEN** a projection that packs cache entries is given an output and a build identity and no version
- **THEN** its answer carries the bytes and no artifact metadata, so nothing about it makes an offer

#### Scenario: A layout of cache entries
- **WHEN** a projection that packs cache entries renders a layout from cache entries
- **THEN** the answer names the build identities the layout holds, and no version

#### Scenario: A projection that packs no cache entries
- **WHEN** a projection that packs no cache entries is asked to pack an output with no version, or to render cache entries
- **THEN** each answer is absent naming cache entries, never refused and never unreadable

#### Scenario: A checkout with no lockfile
- **WHEN** pinned is asked of a checkout holding no lockfile of the projection's ecosystem and no manifest declaring a range
- **THEN** the answer is absent naming the lockfile, never refused and never an empty list of pins

#### Scenario: A pin written and read back
- **WHEN** a pin, an ecosystem name and a version, and a range, an ecosystem name and a range's text, are each written in its machine-readable form and read back
- **THEN** each is the same as written

#### Scenario: What a held version requires
- **WHEN** requires is asked of an artifact whose manifest requires two names the layout serves, each with a range
- **THEN** the answer is those two names, each with its range as the manifest spells it

#### Scenario: Versions that satisfy a range, newest first
- **WHEN** satisfying is given a range and versions listed in neither the ecosystem's order nor spelling order
- **THEN** the answer is the versions that satisfy the range, newest first by the ecosystem's ordering, and no other

#### Scenario: An ecosystem with no manifest
- **WHEN** a projection whose ecosystem has no manifest is asked requires of an artifact, or satisfying of a range
- **THEN** each answer is none, an empty list, never absent, refused or unreadable

#### Scenario: An output packed with its component
- **WHEN** pack is given an output with the version, the component the output belongs to, the component's declared outputs and a way to ask whether the component's paths hold a path
- **THEN** the file, image and moon cache projections each answer the same bytes and metadata they answer given that version alone

#### Scenario: A request served
- **WHEN** a projection whose clients read no files is asked to serve a request for a version its layout holds
- **THEN** it answers the response its client reads, and asks the core for nothing

#### Scenario: A request for a version the layout lacks
- **WHEN** a projection is asked to serve a request for a version its layout lacks
- **THEN** it asks the core for that one version, by its ecosystem name and version, and answers the core's answer in its client's protocol: the version's response where the core rendered it, and otherwise a response carrying the refusal, the absence or the unreadable answer in the source's own words

#### Scenario: A projection whose clients read files
- **WHEN** a projection whose ecosystem's clients read files is asked to serve any request
- **THEN** the answer is absent naming serving, and the core is asked for nothing

#### Scenario: A request and a response written and read back
- **WHEN** a request and a response are written in their machine-readable form and read back
- **THEN** each is the same, a response's bytes included

### Requirement: The publisher's layout policy is a kind of claim
The claim kinds SHALL include the publisher's layout policy: a claim
about a version's index that holds the claims a layout must require,
each with the signers that may make it and what each may claim, as the
publishing repository declared them at the revision the claim names
(113). It SHALL be written under its own predicate type as every other
kind is.

#### Scenario: A layout-policy claim written and read back
- **WHEN** a layout-policy claim is made about an index, signed and read back from its envelope
- **THEN** it is a claim of the layout-policy kind about that index, naming the revision and no build identity, with the required claims as made

### Requirement: The policy for a layout says whether it is given
The policy's answer for a layout SHALL say whether the repository's file
writes it or it is the given laid beneath a file that writes none, so a
consumer stacks the publisher's policy above the given and never above
its own line (113, C.10). No other audience's answer SHALL carry it.

#### Scenario: A given layout policy written and read back
- **WHEN** a policy for a layout marked as given is written in its machine-readable form and read back
- **THEN** it is the same policy, still marked as given, and a written one reads back unmarked

### Requirement: The policy for a layout carries the file's signers
The policy's answer for a layout SHALL carry the signers the file names,
each with what it may claim, so a consumer reads a claim through its
file's signers alone where the file names one for it, and through its
host's trusted signers only where the file names none (C.10, 118). No
other audience's answer SHALL carry them.

#### Scenario: A layout policy's signers written and read back
- **WHEN** a policy for a layout carrying the file's signers is written in its machine-readable form and read back
- **THEN** it carries the same signers, and one carrying none reads back carrying none

### Requirement: The promotion claim's body

A promotion claim's body SHALL be one type defined with the drive store,
readable by a program and read back the same (57): the channel, the
component, the version and index it moves to and from or none, the
predecessor's digest or none, the asker's kind, the policy's revision and
the claims that satisfied it, and when, in RFC 3339 text in UTC
(33, 39, 105). It SHALL hold no member that says who asked, whom the
signature names.

#### Scenario: A promotion's body read back

- **WHEN** a promotion claim is made with a body and its envelope is read back
- **THEN** the body read is the body made, value for value, and a report claim's envelope reads as no promotion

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

### Requirement: The refusals a promotion gives

A promotion's refusal SHALL name, as Part A says each names: the first
claim found wanting, by its kind, its check, suite, installation and
soak time where it names them, and the signers that may make it, and
for a soak the time it ran, none where no report started it (57, 58);
the version and index a channel is at, or that it is empty, where a
promotion expected it elsewhere (35); and the channel a bound channel
is bound to, where the version was never a subject of its chain (37).

#### Scenario: Each refusal read back

- **WHEN** each of the three refusals is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

#### Scenario: A soak's refusal read back

- **WHEN** a refusal wanting a soak of `staging` for `48h` by `deployer`, which ran `20h`, is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming `staging`, `48h`, the seconds of `20h` and `deployer`, and a refusal wanting a review names no suite, soak time or time run

### Requirement: Not landed as last fetched is a refusal of its own

A revision the landing answers not landed from the host's copy SHALL
be refused naming the branch, the revision and the time the copy was
fetched, carrying the remote's words verbatim beside timber's and
saying to ask again once the remote answers; it SHALL be told apart
from a revision the landing answers not landed from its remote, in the
JSON form as in the text (14, 57, 58, 59, 77).

#### Scenario: The two refusals told apart

- **WHEN** one revision is refused as not landed by a landing that answered from its remote, and another by a landing that answered from its copy as last fetched
- **THEN** the second's refusal names the copy's time and the remote's words and says to ask again, the first's names neither, and both read back from JSON as they were made

#### Scenario: A yes from the copy

- **WHEN** the landing answers landed from its copy as last fetched
- **THEN** the revision is landed, and the landed revision says it was read from the copy and when

### Requirement: A required claim names the artifacts it is asked of

Each claim the policy's answer requires, for every audience, SHALL name
the artifacts it is asked of: every artifact a version names; a built
artifact alone, leaving a rendered artifact unasked (82, 134); or, for a
required check, none, being asked of the version once. The core reads it
from the policy and decides none of it (core.7). Its machine-readable
form SHALL name nothing of the artifacts where a claim is asked of every
one, and SHALL read it so (57).

#### Scenario: A required claim written and read back

- **WHEN** a claim required of built artifacts alone, and one required of every artifact, are written in their machine-readable form and read back
- **THEN** each is the same value, the first naming built artifacts and the second naming nothing of the artifacts it is asked of

#### Scenario: A required claim asked of every artifact

- **WHEN** a layout-policy claim's body whose required claims name nothing of the artifacts they are asked of is read
- **THEN** each required claim reads as asked of every artifact

#### Scenario: A required check written and read back

- **WHEN** a required check of `cli:test-tools` from `forge` is written in its machine-readable form and read back
- **THEN** it is the same value, of the kind `check`, naming that it is asked of the version

### Requirement: An artifact's store name is spelled once

The store name of an artifact's version SHALL be spelled
`artifact/<ecosystem>/<name>@<version>` by one function of the seams,
and read back into its ecosystem, name and version by its one inverse,
which every writer and reader of the name uses (138).

#### Scenario: A scoped name read back

- **WHEN** the store name of ecosystem `npm`, name `@acme/site` and version `1.3.0+b.1` is spelled and read back
- **THEN** it is `artifact/npm/@acme/site@1.3.0+b.1`, and reading it back answers that ecosystem, name and version

#### Scenario: A name outside the artifact space

- **WHEN** `cache/b7e1`, `artifact/npm` or `artifact/npm/site@` is read back as an artifact's store name
- **THEN** each answers none

### Requirement: A version's store name names its declared component

The store name of a version SHALL be spelled by one function of the
seams from its component and its tag: the tag alone for the one
component of a repository that declares none, and `<component>:<tag>`
for a declared component; its one inverse SHALL read a name back into
the component and the tag, and every writer and reader of a version's
name SHALL use them (22, 123, 125, C.1, core.37).

#### Scenario: A declared component's version

- **WHEN** the store name of the component `lib`'s tag `lib-v1.2.0` is spelled and read back
- **THEN** it is `lib:lib-v1.2.0`, and reading it back answers `lib` and `lib-v1.2.0`

#### Scenario: A repository that declares no component

- **WHEN** the store name of the undeclared component's tag `v1.2.0` is spelled and read back
- **THEN** it is `v1.2.0`, and reading it back answers none

#### Scenario: Names that hold a colon elsewhere

- **WHEN** `cache/sha256:ab`, `artifact/eco/site@1:2`, `:v1` or `lib:` is read back as a version's store name
- **THEN** each answers none

### Requirement: An output whose cache entry the store lacks is a refusal of its own

The refusal a publish gives for an output whose build identity's cache
entry the store does not hold SHALL name the output and the build
identity, and SHALL round-trip through the machine-readable form as
every other refusal does (57, 58).

#### Scenario: The refusal round-trips

- **WHEN** the refusal naming an output and a build identity whose entry the store lacks is written as JSON and read back
- **THEN** it reads as the same refusal, naming the same output and build identity

### Requirement: A bound channel names the installations it comes after

The channels answer SHALL carry, for a bound channel an installation's
`after` makes, the installations it comes after, each by its name within
the channel's component (125, 131, C.10). A bound channel that no
`after` makes SHALL carry none. Its machine-readable form SHALL name no
installation for a bound channel that comes after none, and SHALL read it
so (57).

#### Scenario: second after first

- **WHEN** the channels answer lists `second`, bound to `first`, made by `second`'s `after = ["first"]`
- **THEN** `second` names `first` as the one installation it comes after

#### Scenario: A bound channel that comes after none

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

### Requirement: The seams define the types of bytes, builds and claims

The seams SHALL define digest, revision, branch, component, output,
build identity, version, ecosystem and ecosystem name, artifact metadata
and index metadata (4, 6), cache entry (52), claim and signed envelope
(7, 8), and verdict (78). A cache entry SHALL be named by its build
identity and its digest alone, and SHALL carry no ecosystem, name or
version (53).

#### Scenario: A verdict read back

- **WHEN** a verdict naming its check, a build identity and its outcome is written in its machine-readable form and read back
- **THEN** it is the same verdict

### Requirement: The seams define the types of policies, channels and ranges

The seams SHALL define signer, audience and the policy's requirements
(82), a gate's promotion policy, `auto` or `manual`, the channel a
policy declares with how it moves (131), a given channel held off with
the line that would switch it on (C.10), installation and channel, and
a manifest's range and the requirement that pairs an ecosystem name
with one (140). A range and a requirement SHALL carry the text as the
manifest spells it, unchanged.

#### Scenario: A held given read back

- **WHEN** a given channel held off, with how it would move and the line that would switch it on, is written in its machine-readable form and read back
- **THEN** it is the same value

#### Scenario: A promotion policy spelled

- **WHEN** a gate's promotion policy is written in its machine-readable form
- **THEN** it is `auto` or `manual`, and reads back as the same policy

### Requirement: A channel is its component and its name

A channel SHALL be its component and its name together, its component
none where the repository declares no component (125). The name of the
one component of a repository that declares none (123) SHALL be defined
with the seams, so every profile and the core name it alike.

#### Scenario: The one component's name

- **WHEN** two profiles name the one component of a repository that declares none
- **THEN** both name it by the name the seams define

### Requirement: An envelope carried from another party is kept as made

An envelope carried from another party SHALL hold every signature it
was made with, each with its signer and its key id as made, and the
payload and its type byte for byte (12, C.5).

#### Scenario: Another party's payload type

- **WHEN** a claim carries another party's envelope whose payload type is not timber's
- **THEN** reading the claim back answers that payload type and that payload byte for byte

### Requirement: The store lists a name's versions

The store SHALL answer the listing, given an ecosystem and a name, with
every version the store names that name at, an empty list where it names
none, or unreadable where the listing cannot be read (138, core.19).

#### Scenario: A listing that cannot be read

- **WHEN** the listing is asked while the store cannot be read
- **THEN** it answers unreadable with the store's words, never an empty list

### Requirement: The build answers what a checkout left

The build SHALL answer left, given a checkout, with the build identities
whose outputs the checkout's own build state holds, each with its tasks,
its outcome and where its files are, read from the build's own records
and from nothing of timber's (139).

#### Scenario: left reads nothing of timber's

- **WHEN** left is asked of a checkout whose build state holds one build identity's outputs, and timber's own records name another
- **THEN** the answer names the first alone

### Requirement: Each landing answer says how it was read

Each answer of the landing SHALL say how it was read: from the landing's
remote, or the repository itself where no remote is bound, or from the
host's copy as last fetched, because the remote did not answer, with
when that copy was fetched and the remote's own words of why it did not
answer, the two ways a chain says it was read (59, 60, 61, 77, C.5,
C.6).

#### Scenario: An answer with no remote bound

- **WHEN** landed is answered by a landing bound to no remote
- **THEN** the answer says it was read from the repository itself

### Requirement: The policy for a channel names its promoters, its askers and its binding

The policy for a channel SHALL name its promoters, who may sign the
policy's move of it (a-channel-move-is-signed-by-whoever-makes-it), and
its approvers, the teams of the account it names
(`every-gate-names-its-approvers-as-members`); where the channel names
none, it SHALL say so and answer each member the policy lets claim a
promotion as one that may sign a person's move (C.10). The policy for a
channel bound to another SHALL name the channel it is bound to (83).

#### Scenario: A bound channel's policy

- **WHEN** policy-for is asked for `stable`, bound to `beta`
- **THEN** it names `beta` as the channel it is bound to, its promoters and its approvers

#### Scenario: A channel that names a team

- **WHEN** policy-for is asked for `rc`, whose policy names the team `@release` as its approvers
- **THEN** it names `@release` as `rc`'s approvers, and no member as one that may sign a person's move of it

#### Scenario: A channel that names no approvers

- **WHEN** policy-for is asked for `stable`, which names no approvers, and the policy lets `main`, a workflow, and `chuck` and `dana`, members, claim a promotion
- **THEN** it answers that `stable` names no approvers, and `chuck` and `dana` as the signers that may sign a person's move of it

### Requirement: The policy answers the channels in force

The policy SHALL answer channels, given a repository at a landed
revision, with every channel its policy declares or gives, once each,
ordered by name and then by component, each with the one component it
belongs to (125) and how it moves: its promotion policy, `auto` or
`manual`; the channel of the same component it is bound to, where it is
bound; the installations it comes after, where an `after` makes it; and
whether an auto channel bound to no other takes prereleases (37, 83,
131, C.10).

#### Scenario: Channels ordered by name, then component

- **WHEN** the channels are asked at a revision declaring `lib` and `web`, each with `beta` and `stable`
- **THEN** the answer is `beta` of `lib`, `beta` of `web`, `stable` of `lib` and `stable` of `web`, in that order, once each

#### Scenario: An auto channel and a manual one

- **WHEN** the channels are asked at a revision declaring `edge` auto and `next` manual and bound to `edge`
- **THEN** `edge` is answered auto and bound to no channel, and `next` manual and bound to `edge`

### Requirement: One component or none holds every channel

A repository that declares one component SHALL have every channel in it,
and one that declares none SHALL have every channel in that one, its
channels spelled by name alone (123).

#### Scenario: One component declared

- **WHEN** the channels are asked at a revision declaring the one component `lib`
- **THEN** every channel answered is of `lib`

### Requirement: The channels answer carries the held givens apart

The same channels answer SHALL carry, apart from the channels in force,
every channel the profile gives but holds until the repository switches
it on, and the repository has not switched on, marked held, once each,
ordered by name and then by component, each with its component, how it
would move once switched on, and the line that would switch it on, in
the profile's own words (131 as amended at boomdrivedev/blueprints
1ae1cc5, C.10).

#### Scenario: Held givens of two components

- **WHEN** the channels are asked of a profile holding `alpha` and `lts` back, at a revision declaring `lib` and `web` that switches on neither
- **THEN** the held givens are `alpha` of `lib`, `alpha` of `web`, `lts` of `lib` and `lts` of `web`, in that order, each marked held with how it would move and its line

### Requirement: The held givens are an empty list where none is held, and never a channel in force

The held givens SHALL be an empty list where the profile holds none
back, and SHALL never hold a channel in force (131 as amended at
boomdrivedev/blueprints 1ae1cc5, C.10).

#### Scenario: Nothing held back

- **WHEN** the channels are asked of a profile that holds no given back
- **THEN** the held givens are an empty list

### Requirement: A projection renders a layout

A projection SHALL answer render, given artifacts and their metadata or
cache entries by build identity, with a consumer layout and the versions
or build identities it holds (85).

#### Scenario: A layout of two artifacts

- **WHEN** a projection renders a layout from two artifacts
- **THEN** the answer names the two versions the layout holds

### Requirement: A projection serves its client's requests

A projection SHALL answer serve, given a layout, one request of the
ecosystem's own client with the base address it reached, and a way to
ask the core for a version the layout lacks, with the response to that
request in the client's own protocol, or absent naming serving, for
every request, from a projection whose ecosystem's clients read files
(86, 115).

#### Scenario: A request under its base

- **WHEN** a projection whose clients read no files is given a request with the base address it reached
- **THEN** the response answers the request in the client's own protocol

### Requirement: A projection answers what a checkout pins

A projection SHALL answer pinned, given a checkout, with the ecosystem
names and versions its lockfile pins as the lockfile spells them, and,
for a name its manifest declares and no lockfile pins yet, the
manifest's range as the manifest spells it, or absent where the checkout
holds no lockfile of that ecosystem and its manifest declares no such
range (137).

#### Scenario: A pin and a range

- **WHEN** pinned is asked of a checkout whose lockfile pins one name and whose manifest declares another that no lockfile pins
- **THEN** it answers the pin as the lockfile spells it and the range as the manifest spells it

### Requirement: A projection answers what a held version requires

A projection SHALL answer requires, given an artifact of its ecosystem a
layout holds, with every name its manifest requires that the layout
serves and the range it requires of it, as the manifest spells them, a
name the layout serves being one the consuming checkout's own
configuration of the ecosystem routes to the served address (140).

#### Scenario: A name the checkout does not route

- **WHEN** requires is asked of an artifact whose manifest requires one name the consuming checkout routes to the served address and one it does not
- **THEN** the answer is the first alone, with its range as the manifest spells it

### Requirement: A projection answers which versions satisfy a range

A projection SHALL answer satisfying, given a range and versions, with
those versions that satisfy the range by the ecosystem's own rules,
newest first by the ecosystem's own ordering, never by spelling or by
the order given (23, 140).

#### Scenario: No version within the range

- **WHEN** satisfying is given a range and versions none of which satisfy it
- **THEN** the answer is an empty list

### Requirement: An ecosystem with no manifest requires nothing

A projection whose ecosystem has no manifest SHALL answer requires and
satisfying with none, an empty list, reading nothing, and never absent
(140).

#### Scenario: The file projection asked what an artifact requires

- **WHEN** the file projection is asked requires of an artifact
- **THEN** it answers none, an empty list, and reads nothing

### Requirement: The core holds ranges and reads no manifest

pinned's range and requires' ranges SHALL be one type, so the core
holds a checkout's range and a held version's alike and reads neither.
The core SHALL learn what a manifest requires and how versions order
only through requires and satisfying, and SHALL never read a manifest or
order versions itself (140, core.1).

#### Scenario: A range from pinned and from requires

- **WHEN** a range pinned answers and a range requires answers, each of one name and one text, are compared
- **THEN** they are values of one type, and equal

### Requirement: A projection reaches the store, the policy and the paths only through what it is handed

A projection SHALL never reach the store but through the store it is
handed, nor the policy or a version's claims at all, nor match a
component's paths itself: a version a served layout lacks is asked of
the core, which judges it, and whether the component's paths hold a path
is asked of the core through pack's input (core.2).

#### Scenario: A served miss judged by the core

- **WHEN** a projection serving a layout is asked for a version the layout lacks
- **THEN** it asks the core for it, reads no claim or policy of the version itself, and reads the store only through the store it was handed

### Requirement: A target reports, and one that holds no marker reports nothing it applied

A target SHALL answer report with what it runs and when it last
converged (91). A target that can hold no marker of the digest it
applied SHALL answer current and report unreadable with the reason,
never a digest and never converged (119).

#### Scenario: A report after a converged apply

- **WHEN** a version is applied to an installation whose target holds a marker, and report is asked
- **THEN** it answers the digest applied and when it converged

### Requirement: A target says that nothing is live only where it knows

current and report SHALL answer absent where what the target reads through
says that nothing was put there yet. Any other failure of the read, such as a
credential not taken or no network, SHALL be unreadable, never absent
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: Nothing live yet

- **WHEN** current is asked of an installation of the fake target that was never applied
- **THEN** the answer is absent, and an apply goes on

### Requirement: A target reads its own settings alone

The installation a target is handed SHALL carry the target's own settings
as that target gives them, and a target SHALL read no setting but its
own, answering unreadable naming a key it does not read (45, C.10).

#### Scenario: A key the target does not read

- **WHEN** a target is handed an installation whose settings hold a key it does not read, and desired is asked
- **THEN** it answers unreadable naming that key

### Requirement: A chain with a fork is refused

A chain that holds two claims naming one predecessor SHALL be refused
as a fork, naming both, never answered by choosing one (105, 122).

#### Scenario: Two claims after one

- **WHEN** chain is asked of a channel whose claims include two naming one predecessor
- **THEN** it is refused as a fork naming both

### Requirement: A chain answered from the copy says when it was read

A chain answered from the copy the host last read, because the source
holding the chain did not answer, SHALL say when that copy was read and
carry the source's words of why it did not answer, a channel the copy
holds no claim of answered as a chain of no claims saying so, never as
an absence (60 as amended at boomdrivedev/blueprints b64d367, 61, C.13,
C.14).

#### Scenario: A copy of two claims

- **WHEN** the host last read `stable`'s chain holding two claims, and the source holding it then cannot be reached
- **THEN** chain answers the two claims, with when the copy was read and the source's words

### Requirement: A chain read from its source says so, and no copy holds an append

A chain read from the source itself SHALL say so. An append SHALL never
be held by the copy the host last read alone (60 as amended at
boomdrivedev/blueprints b64d367, 61, C.13, C.14).

#### Scenario: A chain read from its source

- **WHEN** chain is asked while the source holding the chain answers
- **THEN** the answer says it was read from the source

### Requirement: A claim of another form reads as no promotion

Reading a claim's body SHALL answer none for a claim that is not a
promotion of timber's form.

#### Scenario: A report's body read

- **WHEN** the body of a report claim is read as a promotion's
- **THEN** it answers none

### Requirement: The binding answers the roots

The binding the core is handed SHALL carry the roots: the repository its
store is bound for, or none where the store places no name by
repository, and, asked for a root the repository left, the store and
the drive store bound for it (92, C.1). A binding that moves no repository
SHALL answer no root and bind no root left.

They SHALL answer the public half of the key by which the computer's own
merge queue signs its results, none where it signs by none (`claim-names`).

#### Scenario: No roots

- **WHEN** a binding with no roots is asked its root and a root left
- **THEN** it answers no root, and the root left absent

### Requirement: A root moved is a refusal of its own

A read or write of a root its repository left SHALL be refused with a
reason of its own naming the root and the root it moved to, which reads
"`<from>`'s history moved to `<to>`" and round-trips through JSON (58,
59, C.1).

#### Scenario: The words of a root moved

- **WHEN** a refusal names the root `acme/app` moved to `acme/site`
- **THEN** it reads `acme/app's history moved to acme/site`

### Requirement: The mark of a root left

The mark of a root left SHALL be the store name the seam's one function
makes, `moved`, which no version's, channel's, cache entry's or
artifact's name can be, at bytes that are the canonical JSON
`{"moved_to":"<owner>/<name>"}`, the root moved to lowercased (C.1,
core.48).

#### Scenario: The mark's bytes

- **WHEN** the mark naming `Acme/Site` is written and read back
- **THEN** its bytes are `{"moved_to":"acme/site"}`, and reading them answers `acme/site`

### Requirement: The store lists and removes cache entries

The store seam SHALL list every cache entry it holds for the repository and
build profile it is bound for, each by its build identity with the digest
its name is at and its push moment where the store holds one, and an entry
it cannot read answered on its own. It SHALL remove one entry by its build
identity, only where its name is at the digest and has the push moment
given, and no other name or bytes another name reaches (145, 54, 100).

#### Scenario: An entry listed

- **WHEN** a store holds a cache entry made at some bytes
- **THEN** the listing names its build identity, the bytes' digest and its push moment

#### Scenario: A removal from where the name is not

- **WHEN** a cache entry's removal names a digest the entry's name is not at
- **THEN** it is refused naming the digest the name is at, and the entry is still listed

#### Scenario: A removal of no entry

- **WHEN** a removal names a build identity the store holds no entry for
- **THEN** it is absent naming the entry

#### Scenario: A removal of an entry pushed again

- **WHEN** an entry is listed, named again where it is at a later moment, and then removed as it was listed
- **THEN** the removal is refused naming the later moment, and the entry is still listed

### Requirement: The policy answers how long cache entries are kept

The policy seam SHALL answer, for a landed revision, for how long the
repository keeps its cache entries from their push, and whether that is
the givens' time, which is thirty days (145, C.10, rule core.43).

#### Scenario: No time written

- **WHEN** the policy at a revision writes no keeping time
- **THEN** it answers thirty days, given

### Requirement: A cache entry's store name is spelled once

A cache entry's store name SHALL be `cache/` and its build identity,
made by the seams' one function, which the core and every store profile
call (52, rule core.48).

#### Scenario: The name of an entry

- **WHEN** the seams spell the name of the cache entry of build identity `b7e1`
- **THEN** it is `cache/b7e1`

### Requirement: A listing that no bound signer profile reads is unreadable

Before it tells any envelope by the signers a policy gives, the core
SHALL ask the bound signer profiles whether they read each signer's
listing. Where no bound profile reads a listing, the core SHALL answer
unreadable naming the signer seam, the signer and its listing, ask no
profile to verify, and tell nothing
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A listing no bound profile reads

- **WHEN** the policy requires provenance from the signers `laptop` and `x`, the bound signer profile reads `laptop`'s listing and not `x`'s listing `hello`, and verify is asked of a version whose provenance `laptop` made
- **THEN** the answer is unreadable naming `x` and `hello`, and no signer profile was asked to verify

#### Scenario: A listing one of two bound profiles reads

- **WHEN** two signer profiles are bound, the first reads none of the policy's listings and the second reads each of them, and verify is asked
- **THEN** the envelopes are told as before, by the profile that reads them

### Requirement: The policy answers the repository's declarations

The policy SHALL answer declarations, given a landed revision, with the
components the repository declares, each with its name, its outputs,
its paths and its tag prefix (123); each output's build task where one
is named; the version rule; and each component's projections, the
ecosystem of each output (C.10). Where the revision declares no
component, the answer SHALL be the one component `repository` over
every path under the given rule.

#### Scenario: Two components declared

- **WHEN** declarations are asked at a revision declaring `lib` with the output `library` over `lib/**` with the prefix `lib-v` packed as `file`, and `app` with the output `server` over `app/**` with the prefix `app-v` packed as `image` and made by the task `app:build`
- **THEN** the answer names both components with those outputs, paths and prefixes, `server`'s task `app:build`, no task for `library`, the given rule and each output's ecosystem

#### Scenario: No component declared

- **WHEN** declarations are asked at a revision that declares no component
- **THEN** the answer is the one component `repository` over every path, with the given prefix `v` and the given rule

#### Scenario: Declarations that cannot be reached

- **WHEN** the policy cannot be read while declarations are asked
- **THEN** the answer is unreadable with the source's words, never the one component

#### Scenario: Declarations written and read back

- **WHEN** a declarations answer holding two components, a task, a rule and projections is written in its machine-readable form and read back
- **THEN** it is the same value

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

### Requirement: A promotion names its asker's kind, and the policy's move its cause

A promotion claim's body SHALL name its asker's kind: `ci` for a move
the policy makes, or `person` for a move a person asks for. A `ci` body
SHALL also name its cause: `{ "publish": { "revision", "index" } }`,
`{ "reports": [<digest>…] }`, or `{ "requirements": [<digest>…] }`, the
claims that met its requirements. A body naming no asker's kind SHALL
read as no promotion's
(a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).

#### Scenario: The policy's move on a publish read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of a publish at a revision and an index, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci`, that revision and that index

#### Scenario: The policy's move on reports read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of two reports by their digests, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci` and both digests in the order made

#### Scenario: A person's move read back

- **WHEN** a promotion's body names the asker's kind `person`, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `person` and no cause

#### Scenario: A body with no asker's kind

- **WHEN** a promotion claim whose body names no asker's kind is read
- **THEN** it reads as no promotion

#### Scenario: The policy's move on requirements read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of requirements, a promotion, a test and a report by their digests, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci` and the three digests in the order made

### Requirement: Nothing signs that a version meets its acceptance

The claim kinds SHALL hold none that says a version met what
`[acceptance]` requires. No act of timber SHALL sign such a claim, and no
policy SHALL name one as a kind a signer may claim or a claim required
(timber-signs-under-the-public-catalogue-of-claim-kinds).

#### Scenario: What a version's life signs

- **WHEN** a version is published, moved by the policy's move, moved by a person and applied, over the fakes
- **THEN** each claim that the fake signer records is a provenance, a link, a layout policy, a promotion or a report

### Requirement: A signature carries the material its profile verifies it by

A signature SHALL carry, beside its signer, its key id and its bytes,
the material its signer profile verifies it by where the policy's
listing alone does not hold it: for a workflow identity's signature,
its certificate and the log's entry or a timestamp, with the media type that names their
form, as Sigstore's bundle writes both. The core SHALL read none of it. A signature that carries
none SHALL be written with no word of it (10, 142).

#### Scenario: A workflow identity's signature read back

- **WHEN** an envelope whose signature carries a certificate and a log entry is written in its machine-readable form and read back
- **THEN** it is the same envelope, its signature carrying the same certificate and log entry

#### Scenario: A host key's signature written as before

- **WHEN** an envelope whose signature carries no material is written in its machine-readable form
- **THEN** its signature has no member `material`

### Requirement: verify names the run a CI job's signature was made in

verify SHALL answer, beside the signer and whether it expired, the run
of a CI job that the signature was made in where its signer profile
tells one: the branch it ran on, or none where it ran on no branch, and
the revision it ran at. A signature made in no run, as a key's is, SHALL
be answered with no run (13,
`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: A run read back

- **WHEN** verify's answer naming `main`, not expired, made in a run on the branch `main` at revision `4f2a9c1`, is written in its machine-readable form and read back
- **THEN** it is the same answer

#### Scenario: A key's signature

- **WHEN** verify tells a signature made with a host key
- **THEN** its answer names the signer and no run

### Requirement: The refusals of a move's run and of a version's build record

A move's refusal SHALL name, besides those a promotion gives: a policy's move
by no key and made in no run on the branch the policy governs, naming its
signer, the branch and where it ran; a version whose build record is wanting,
naming the first artifact, the branch, the version's revision and why, the
signed result or the file that it lacks among them; and a person's move made
in a CI job's run, naming its signer and the run (58).

#### Scenario: Each refusal read back

- **WHEN** each of the three refusals is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

### Requirement: The maker of targets from definitions

The binding's maker SHALL answer, given an adapter's name and the
repository's definition of it as written, a target that applies through
that definition, or unreadable naming the definition's table and what
it cannot read, before any target is asked anything
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A definition the maker reads

- **WHEN** the maker is handed `fly` and a definition that reads
- **THEN** it answers a target, which answers desired, current, apply and report as the definition gives them

#### Scenario: A definition the maker cannot read

- **WHEN** the maker is handed `fly` and a definition holding `command`
- **THEN** it answers unreadable naming `[adapters.fly]` and `command`

### Requirement: What runs an installation's apply, written and read back

The installations answer's machine-readable form SHALL write what runs
an installation's apply under `applied_by`, as one key, `ci`, `kind`,
`schedule` or `preview`, whose value is the name, as the policy file writes `runs`,
and SHALL write no `applied_by` for an installation that names none. It
SHALL read an installation written with no `applied_by` as naming none
(57).

#### Scenario: Written and read back

- **WHEN** an installations answer holding `production`, applied by the CI service `github-actions`, is written in its machine-readable form and read back
- **THEN** `production` is written with `applied_by` `{ "ci": "github-actions" }`, and reads back the same

#### Scenario: An installation that names none

- **WHEN** an installations answer whose installations carry no `applied_by` is read
- **THEN** each installation reads as naming nothing that runs its apply, and writes back with no `applied_by`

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

### Requirement: A policy is held once where its branch's newest declares the same

The drive store SHALL write a policy only where its own branch's newest
declares other installations or channels or another start of a publish; a
branch holding none counts as one that declares none of them. Otherwise it
SHALL answer it held and write nothing. It SHALL compare only while it reads
its store from the source, and write the policy whatever it holds otherwise
(`timbers-drive-store-holds-a-policy-once-where-its-newest-read-from-its-source-declares-the-same`).

#### Scenario: One policy declared by two landings

- **WHEN** one policy is recorded for revision `4f2a9c1` and then for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers one policy, naming `4f2a9c1`

#### Scenario: A policy back as it was

- **WHEN** a policy A is recorded, then a policy B that declares another installation, then A again
- **THEN** the drive store answers three policies, A, B and A, in that order

#### Scenario: A first policy that declares nothing

- **WHEN** the drive store holds no policy and a policy declaring no installation, no channel and no start of a publish is recorded
- **THEN** it answers held, and the policies are absent

#### Scenario: A bolt's policy landed on main

- **WHEN** `main` records a policy A, `bolt/next` a policy B that declares another channel, and then `main` B for two revisions
- **THEN** the drive store answers A, B of `bolt/next` and B of `main` once, in that order, also where the bolt's channel closed before `main` recorded B

#### Scenario: A branch's first policy that declares nothing

- **WHEN** `main` holds a policy, and `bolt/next` records first one that declares nothing and then one that declares what `main`'s does
- **THEN** the drive store holds none of the first, and the second as the policy of `bolt/next`

#### Scenario: A start of a publish named by a later landing

- **WHEN** a policy with no `[publish]` is recorded for revision `4f2a9c1`, and the same policy whose `[publish]` names `{ schedule = "launchd" }` for revision `7b0e3d9`
- **THEN** the drive store answers two policies, the second naming the schedule `launchd`

#### Scenario: A policy recorded as last read

- **WHEN** a policy is recorded and read back, the drive store's source then cannot be reached, and the same policy is recorded again
- **THEN** the record answers held, and the drive store holds the policy twice

### Requirement: A publish's link is a kind of claim

The claim kinds SHALL include `link`: a claim about a version's index,
made for the landed revision and naming no build identity, that names
the digest of each signed verdict the landing recorded for that
revision, in the order the landing answers them, and none where it
recorded none (7, 78, 144). It SHALL be in-toto's Link of the step
`publish`, its materials the revision, `source`, and each verdict
(`a-publishs-link-is-in-totos-link`).

#### Scenario: A link written and read back

- **WHEN** a link about an index, made for revision `4f2a9c1` and naming the digests of two verdicts, is signed and read back from its envelope
- **THEN** it is a claim of the kind `link` about that index, naming `4f2a9c1`, no build identity and both digests in the order given

#### Scenario: A link of a landing that recorded no verdict

- **WHEN** a link is made for a revision whose landing recorded no verdict, and read back
- **THEN** it names the revision and no verdict

### Requirement: A signer may claim a link, and a policy may require one

The policy SHALL let a signer be listed for `link`, beside the other
kinds (116). A claim the policy requires of kind `link` SHALL be asked
of every artifact, and a link on the version's index SHALL satisfy it
(7).

#### Scenario: A link requirement written and read back

- **WHEN** a requirement of a link by the signers `main` is written in its machine-readable form and read back
- **THEN** it is the same value, of kind `link`, asked of every artifact

#### Scenario: A link on the index

- **WHEN** a version's index carries a link by `main`, and a channel's policy requires a link by `main`
- **THEN** the requirement is satisfied for every artifact the index names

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

### Requirement: A member's listing carries its root

A signer the policy names SHALL carry, where it lists a member, the
member's principal's id, the name of the root they are listed under and
the digest of the trust domain that the root pins, so that no profile
reads a file for it. A listing with no root SHALL be written and read in
the form it had before
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A member's listing read back

- **WHEN** a signer listing a member under `acme`, carrying the domain `acme` pins, is written in its machine-readable form and read back
- **THEN** it is the same signer, carrying the same principal's id, root and domain

#### Scenario: A host key's listing written as before

- **WHEN** a signer listed by a host key is written in its machine-readable form
- **THEN** its bytes are those it had before this change

### Requirement: verify names the member a signature was made by

verify SHALL answer, beside the signer and whether it expired, the member
a signature was made by where its signer profile tells one: the id of the
principal who holds the key, the key, and whether a touch made the
signature. A signature by a host's key, a key service's or a workflow
identity SHALL be answered with no member
(`a-yes-that-moves-a-channel-is-the-members-signed-ask`).

#### Scenario: A member read back

- **WHEN** verify's answer naming `chuck`, not expired, made by the principal `sha256:7c2f…` with a security key's touch, is written in its machine-readable form and read back
- **THEN** it is the same answer

#### Scenario: A key's signature

- **WHEN** verify tells a signature made with a host key
- **THEN** its answer names the signer and no member

### Requirement: The refusals of a person's move and its member

A move's refusal SHALL name, besides those a promotion gives: a
person's move signed by no member, naming its signer and the channel; a
signed move that is no person's, naming its asker's kind; a signed
person's move that names a cause, naming it; and a channel no member may sign a person's move of, naming the
channel (58).

#### Scenario: Each refusal read back

- **WHEN** each of the four refusals is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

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

### Requirement: The drive store answers an installation's reports

The drive store SHALL answer every report it holds of one installation and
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

### Requirement: The policy's installations carry each one's address

The policy's installations answer SHALL carry, for each installation, the
address the policy gives it, as written, or none where the policy gives
none (`an-installations-address-is-declared-in-its-policy`). The policy
SHALL carry it and act on none of it: no apply, publish, check or move
reads an installation's address.

#### Scenario: An installation at its address

- **WHEN** the policy at a revision declares `staging` of `web`, following `beta`, at the address `https://staging.acme.example`
- **THEN** installations answers `staging` of `web` following `beta`, at the address `https://staging.acme.example`

#### Scenario: An installation the policy gives no address

- **WHEN** the policy at a revision declares `prod`, to which it gives no address
- **THEN** installations answers `prod` with no address

### Requirement: An installation's address, written and read back

The installations answer's machine-readable form SHALL write an
installation's address under `address`, as text, as the policy file
writes it, and SHALL write no `address` for an installation that has
none. It SHALL read an installation written with no `address` as having
none (57).

#### Scenario: Written and read back

- **WHEN** an installations answer holding `staging` at `https://staging.acme.example` is written in its machine-readable form and read back
- **THEN** `staging` is written with `address` `"https://staging.acme.example"`, and reads back the same

#### Scenario: An installation with no address

- **WHEN** an installations answer whose installations carry no `address` is read
- **THEN** each installation reads as having no address, and writes back with no `address`

### Requirement: The drive store records each installation's address with its policy

The drive store SHALL record, with each installation of a policy it is given,
the installation's address, or none, and SHALL answer the policies it
holds with each installation's address as recorded
(`an-installations-address-is-declared-in-its-policy`, 65, 136). A
policy recorded with no address SHALL answer each of its installations with none.

#### Scenario: A policy with an address recorded and read back

- **WHEN** a policy of revision `4f2a9c1` on `main` declaring `staging` of `web`, following `beta` at `https://staging.acme.example`, and `prod` of `web` with no address, is recorded, and the policies are asked
- **THEN** the record answers held, and the drive store answers that policy as it was given, `staging` at `https://staging.acme.example` and `prod` with no address

### Requirement: A policy that moves an installation's address is another policy

The drive store SHALL count an installation's address in what a policy
declares, so a policy that differs from its branch's newest only in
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
teams it names as its approvers, each `@<name>`, and SHALL answer the policies it
holds with each channel's gate as recorded
(`a-stores-gate-records-use-the-gates-words`, 65, 136). A channel
recorded with no gate SHALL be answered with no promotion policy, no claim
and no approver.

#### Scenario: A policy's gates recorded and read back

- **WHEN** a policy of revision `4f2a9c1` on `main` declaring `beta` of `lib`, auto and requiring a verdict of `test` from `landing`, and `stable` of `lib`, manual, bound to `beta`, requiring that verdict and naming the team `@release` as its approvers, is recorded, and the policies are asked
- **THEN** the record answers held, and the drive store answers that policy as it was given, each channel with its promotion policy, its claims in order and its approvers

#### Scenario: A declared policy's JSON

- **WHEN** a declared policy whose `stable` is manual, requires a verdict of `test` from `landing` and names the team `@release` as its approvers is written as JSON and read back
- **THEN** `stable` holds `"policy": "manual"`, `"require"` with that verdict's kind, check and signers, and `"approvers": ["@release"]`, and reads back the same

#### Scenario: A channel recorded with no gate

- **WHEN** a declared policy's JSON whose channel holds no `policy`, `require` or `approvers` is read
- **THEN** the channel reads as having no promotion policy, no claim and no approver

### Requirement: A policy that changes a channel's gate is another policy

The drive store SHALL count each channel's gate in what a policy declares, so
a policy that differs from its branch's newest only in a channel's
promotion policy, its claims or its approvers SHALL be written, and one
whose gates are the newest's SHALL be answered held and written once
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: stable made auto by a later landing

- **WHEN** a policy whose `stable` is manual is recorded for revision `4f2a9c1`, and the same policy with `stable` auto for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers two policies, the first naming `4f2a9c1` and `stable` manual, the second `7b0e3d9` and `stable` auto

#### Scenario: An approver added

- **WHEN** a policy whose `stable` names the team `@release` is recorded, and then the same policy whose `stable` names `@release` and `@ops`
- **THEN** the drive store answers two policies, the second naming both teams

#### Scenario: The same gates declared by two landings

- **WHEN** a policy whose `stable` is manual with the team `@release` as its approvers is recorded for revision `4f2a9c1` and then for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers one policy, naming `4f2a9c1`

### Requirement: A signed policy is a kind of claim

`policy_change` SHALL be a kind of claim, written under timber's predicate
type for it, since the public catalogue holds no kind for a member's
signature over a policy
(`timber-signs-under-the-public-catalogue-of-claim-kinds`). Its subject
SHALL be the digest of the policy file. It SHALL name the landed revision
the file was read at, and its body SHALL name each root file of that
policy by its name and path, with the file's digest.

#### Scenario: A signed policy written and read back

- **WHEN** a claim of the kind `policy_change` about a policy file's digest, at revision `4f2a9c1`, naming the root `acme` at `.config/timber/roots/acme.json` with its digest, is written in its machine-readable form and read back
- **THEN** it is the same claim, its predicate type timber's for `policy_change`

#### Scenario: Read as no other kind

- **WHEN** a claim of the kind `policy_change` is read as a promotion
- **THEN** it is no promotion

### Requirement: The policy answers what a signature of it is over

The policy SHALL answer, for a landed revision, the digest of its policy
file's bytes, or of no bytes where the revision holds no file. It SHALL
answer each root that the policy names, by its name and path, with the
digest of its file's bytes, in order by name. Beside these it SHALL answer
each member that the policy lets claim a promotion: the approvers of a
channel that names none. An unreadable policy SHALL be unreadable.

#### Scenario: A policy with one root

- **WHEN** the policy at a revision names the root `acme` and lists `chuck` as a member that may claim a promotion
- **THEN** the answer names the digest of the policy file, `acme` with its path and the digest of its file, and `chuck` among the members

#### Scenario: A revision with no policy file

- **WHEN** the revision holds no policy file
- **THEN** the answer names the digest of no bytes, no root and no member

### Requirement: The policy answers the repository's first policy

The policy SHALL answer, for a landed revision, the repository's first
policy reached from that revision. This is the oldest revision on its
first-parent line, the revision itself among them, whose policy lets a
member claim a promotion. Where no revision on the line does, it SHALL
answer none, never absent. A revision on the line whose policy cannot be
read lets no member claim a promotion.

#### Scenario: Members listed from a later revision

- **WHEN** the branch's line holds revisions A, B and C, oldest first, and B is the first whose policy lets a member claim a promotion
- **THEN** the answer for C is B

#### Scenario: No member on the line

- **WHEN** no revision on the line lets a member claim a promotion
- **THEN** the answer is none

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

### Requirement: The refusals of a signed policy

A signed policy's refusal SHALL name one of these: a claim of another
kind, naming the kind; a claim whose digests are not those of the policy
or its roots at its revision, naming the revision and each digest; or a
signed policy that would count for no channel, naming its signer and each
channel whose change waits with who may sign it, or saying no change
waits. A refusal of its record SHALL name the act `policy` (58).

#### Scenario: Each refusal read back

- **WHEN** each of the three refusals, and a refusal of the act `policy`, is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

### Requirement: A person's refusal names the change that waits

The refusal of a person's move that a signer who is no counted approver
signed SHALL name the change that waits, by its revision, where that
signer is an approver of the head's policy alone. A refusal
with no such change SHALL name none, written and read back.

#### Scenario: An approver of the head alone

- **WHEN** a person's move of `stable` signed by `alice` is refused naming `chuck` as the counted approver, and `alice` is an approver at the head, whose change waits
- **THEN** the refusal names the head's revision as the change that waits

#### Scenario: A refusal with no change that waits

- **WHEN** a refusal of a person's move where no change waits is written and read back
- **THEN** it is the same refusal, and names no change that waits

### Requirement: The policy's channels carry the installations each one's followers see

The policy's channels answer SHALL carry, for each channel, the
installations of its component that its followers see, in the order the
policy names them, each once, and none where it names none
(`a-follow-carries-where-the-publisher-runs-each-version`). The policy
SHALL carry them and act on none of them: no move, apply, check,
publish or record of the drive's store reads them.

#### Scenario: Stable's followers see production

- **WHEN** the policy at a revision declares `production`, following `stable`, and `stable` names `production` as an installation its followers see
- **THEN** channels answers `stable` with `production` as the installation its followers see, and `beta` with none

#### Scenario: A move reads none of it

- **WHEN** `stable`'s followers see `production`, and a person's move of `stable` to a version is asked at a fixed moment
- **THEN** the move to sign is byte for byte the one asked where `stable` names no installation its followers see

### Requirement: The installations a channel's followers see, written and read back

A channel of the channels answer SHALL be written with `followers_see`,
a list of installation names in the policy's order, where its followers
see any, and with no `followers_see` key where they see none. A channel
written with no `followers_see` key SHALL read as one whose followers
see none.

#### Scenario: A channel whose followers see two installations

- **WHEN** `stable`, whose followers see `production` and `staging`, is written and read back
- **THEN** it is written with `"followers_see": ["production", "staging"]` and reads back the same

#### Scenario: A channel whose followers see none

- **WHEN** a channel written with no `followers_see` key is read
- **THEN** it reads as a channel whose followers see no installation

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

### Requirement: A projection fetches one version from an upstream

A projection SHALL answer fetch, given an upstream's address and a pin,
with that one version's bytes as the upstream served them, the address
they were read from, the checksum the upstream gives for them and their
metadata; absent where the upstream holds no such name or version; and
unreadable with the upstream's own words otherwise (84, 58, 59).

#### Scenario: A version fetched

- **WHEN** fetch is given an upstream that serves `left-pad` 1.3.0 and the pin `left-pad` 1.3.0
- **THEN** the answer carries the bytes served, the address read, the upstream's checksum, and metadata naming the ecosystem, `left-pad` and 1.3.0

#### Scenario: A version the upstream does not hold

- **WHEN** fetch is given a pin whose version the upstream's listing does not name
- **THEN** the answer is absent naming the name, the version and the upstream, never refused

#### Scenario: A projection that fetches nothing

- **WHEN** the file, image or moon cache projection is asked to fetch
- **THEN** the answer is absent naming fetching, and nothing is reached

### Requirement: A fetch is a kind of claim

The claim kinds SHALL include `fetch`: a claim about a kept artifact's
digest, naming no revision and no build identity, whose body names the
ecosystem, the name and the version, the upstream as the host binds it,
the address the bytes were read from, the upstream's checksum and the
moment of the fetch. It SHALL take timber's own predicate type, since
the public catalogue carries none for it
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

#### Scenario: A fetch claim written and read back

- **WHEN** a fetch claim about an artifact, naming `npm`, `left-pad`, 1.3.0, the upstream `https://registry.npmjs.org`, the tarball's address, its integrity and a moment, is signed and read back from its envelope
- **THEN** it is a claim of the kind `fetch` about that artifact, of the type `https://timber.dev/claim/fetch/v1`, naming no revision and no build identity, and its body is as made

### Requirement: A public package's store name is spelled once

The store name of a kept public package SHALL be spelled
`upstream/<ecosystem>/<name>@<version>` by one function of the seams,
and read back into its ecosystem, name and version by its one inverse,
which every writer and reader of the name uses (138). It SHALL never be
the name of an owner's artifact, a version, a channel or a cache entry.

#### Scenario: An upstream name read back

- **WHEN** the store name of ecosystem `npm`, name `@types/node` and version `20.1.0` is spelled and read back
- **THEN** it is `upstream/npm/@types/node@20.1.0`, and reading it back answers that ecosystem, name and version

#### Scenario: A name of another space

- **WHEN** `artifact/npm/left-pad@1.3.0` is read back as an upstream name, and `upstream/npm/left-pad@1.3.0` as an artifact's store name
- **THEN** each answers none

### Requirement: The policy answers the policy for upstream packages

The policy's policy-for SHALL answer, for upstream packages, the claims
a public package requires in order, each asked of its artifact, marked
whether it is the given, and carrying the file's signers with what each
may claim, in the same machine-readable form as a layout's (C.10).

#### Scenario: An upstream policy written and read back

- **WHEN** a policy for upstream packages, marked as given and requiring a fetch by `ci`, is written in its machine-readable form and read back
- **THEN** it is the same policy, still marked as given, requiring that fetch asked of the package's artifact, with the same signers

### Requirement: A required claim carries its suite and its soak time

A required claim SHALL carry, beside its kind, its check, its
installation and its signers, the suite a test is of and the soak time
of a soak, each none where it names none and left out of its
machine-readable form then. A soak time SHALL be a length of time of `"1s"` or more,
answering its seconds, and no other text SHALL make one.

#### Scenario: A soak read back

- **WHEN** the policy for `stable` requiring a soak of `staging` for `48h` by `deployer` is written in its machine-readable form and read back
- **THEN** it is the same policy, its claim a report of `staging` with the soak time `48h`, which is 172800 seconds

#### Scenario: A claim with neither

- **WHEN** a required verdict naming no suite and no soak time is written in its machine-readable form
- **THEN** its form names neither

#### Scenario: A soak time outside its form

- **WHEN** a soak time is made of `"1h30m"`, `"0m"`, `"1.5h"` or `"h"`
- **THEN** none is made, and the answer names the text

### Requirement: A test's body names its suite, its installation and its result

A test claim SHALL be in-toto's Test Result: `result`, `PASSED`,
`WARNED` or `FAILED`, and `configuration`, whose entry `source` names
the revision and, where the test has them, the build identity, the suite
and the installation it ran on. A test SHALL be passed only where its
result is `PASSED`, and one whose body is of no form that timber reads
SHALL read as no test's
(`timbers-claims-move-to-the-catalogued-kinds`).

#### Scenario: A passed test read back

- **WHEN** a test's body naming `result` `PASSED`, the suite `e2e` and the installation `staging` is written and read back
- **THEN** it is the same body, and the test passed

#### Scenario: A test that warned

- **WHEN** a test's body names `result` `WARNED`
- **THEN** the test did not pass

#### Scenario: A body of another form

- **WHEN** a test claim's body is `{ "says": "ok" }`
- **THEN** it reads as no test's body, and the test did not pass

#### Scenario: A test in in-toto's layout

- **WHEN** a Test Result says `PASSED`, and its configuration `source` is annotated with the suite `e2e` and the installation `staging`
- **THEN** it reads as a passed test of that suite on that installation

### Requirement: A channel that waits is answered with its version and its requirement

The policy's move SHALL answer a channel that waits with the version it
judged and the first requirement that version wants, a soak with the
time its installation ran the version or a later one, or none, in its
machine-readable form as in its words, read back the same (57).

#### Scenario: A wait read back

- **WHEN** an answer that `stable` waits naming `1.4.3` and a soak of `staging` for `48h` that ran `20h` is written in its machine-readable form and read back
- **THEN** it is the same answer, naming `stable`, `1.4.3`, `staging`, `48h` and `20h`

### Requirement: The policy's installations carry each one's rules for agents' acts

The policy's installations answer SHALL carry, for each installation,
its rules for an agent's act as the policy answers them: its policy,
`auto` or `manual`; its approvers, teams, or none named; and its access
as written, or none (`an-agents-act-passes-its-installations-rules`).
The policy SHALL carry them and act on none of them: no apply, publish,
check or move reads an installation's rules for agents' acts.

#### Scenario: An installation whose agents' acts wait

- **WHEN** the policy at a revision declares `production` of `control-plane`, following `stable`, its agents' acts `manual`, waiting on `@ops`, with the access `1h`
- **THEN** installations answers `production` of `control-plane`, its agents' acts `manual`, waiting on `@ops`, with the access `1h`

#### Scenario: An installation whose agents' acts go at once

- **WHEN** the policy at a revision declares `staging` of `control-plane`, following `beta`, its agents' acts `auto`
- **THEN** installations answers `staging` of `control-plane`, its agents' acts `auto`, naming no approver and no access

### Requirement: An installation's rules for agents' acts, written and read back

The installations answer's machine-readable form SHALL write an
installation's rules for agents' acts under `agents`, as `policy`,
`approvers`, a list of teams, and `access`, as written, writing no
`access` where it has none, and SHALL read it so (57). An installation
written with no `agents` SHALL NOT read.

#### Scenario: Written and read back

- **WHEN** an installations answer holding `production`, its agents' acts `manual`, waiting on `@ops`, with the access `1h`, is written in its machine-readable form and read back
- **THEN** `production` is written with `agents` `{ "policy": "manual", "approvers": ["@ops"], "access": "1h" }`, and reads back the same

#### Scenario: Acts that go at once, written with no access

- **WHEN** an installations answer holding `staging`, its agents' acts `auto`, is written in its machine-readable form
- **THEN** `staging` is written with `agents` `{ "policy": "auto", "approvers": [] }`, and no `access`

#### Scenario: An installation with no rules

- **WHEN** an installations answer whose installations carry no `agents` is read
- **THEN** it does not read, naming `agents`

### Requirement: The build restores an output from its rendered entry

The build SHALL answer restore, given an output, its build task and a
cache entry that a projection rendered on the host, with the entry's build
identity, a pass, and where the output's files are, written from that entry
alone, or absent naming the output where no entry of that build identity
holds its files. Restore SHALL run no build tool and make
nothing (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`).

#### Scenario: An output restored

- **WHEN** restore is asked for `site` with the entry that a projection rendered on the host
- **THEN** the answer is that build identity, a pass and where `site`'s files are, and no build tool ran

#### Scenario: No entry of the build identity

- **WHEN** restore is asked for `site` with an entry of a build identity that no entry on the host holds
- **THEN** the answer is absent naming `site`

### Requirement: The build restores the bytes of the entry it is given

Where the host holds the build identity's entry at other bytes than the
entry that restore is given, the build SHALL refuse the restore, naming both
digests, and SHALL write nothing
(`each-file-is-built-once-and-taken-everywhere-by-its-digest`).

#### Scenario: An entry held at other bytes

- **WHEN** restore is asked with an entry, and the host holds other bytes for its build identity
- **THEN** it is refused naming the entry's digest and that of the bytes held, and no file is written

### Requirement: The channels answer carries the channel patterns apart

The same channels answer SHALL carry, apart from the channels in force
and the held givens, each channel pattern the policy declares, once
each, ordered by name and then component, each with its component and
the branches whose merges move it, written as `patterns`; an empty list
where it declares none (`each-bolt-moves-an-alpha-channel-of-its-own`).

#### Scenario: A pattern written and read back

- **WHEN** the channels answer carries `beta` and `stable` in force and the pattern `alpha/*` naming `bolt/*`
- **THEN** its machine-readable form writes `patterns` holding `alpha/*` with `bolt/*`, and reads back the same answer

#### Scenario: An answer with no `patterns`

- **WHEN** a channels answer's machine-readable form holds `in_force` and `held` and no `patterns`
- **THEN** it does not read, naming `patterns`

### Requirement: A target answers the credentials its installation names

A target SHALL answer, for an installation, the SecretSpec name of
each credential that its settings name, once each, in order by name,
read from its own settings alone and opening no credential; none for a
target that takes none; and unreadable naming the key, as desired is,
where it cannot read its settings (`timber-keeps-no-credential`).

#### Scenario: The GitHub release target's credential

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `credential = "GH_RELEASE"` and `files = []`
- **THEN** it answers `GH_RELEASE`, and no store is read

#### Scenario: An adapter's credentials

- **WHEN** a target over a definition that takes credentials is asked those of an installation naming `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION", AWS_SHARED_CREDENTIALS_FILE = "AWS_STAGING" }`
- **THEN** it answers `AWS_STAGING` and `CF_PRODUCTION`, in that order

#### Scenario: A cache on Attic

- **WHEN** the Nix cache target is asked the credentials of an installation whose table names `attic = "fleet:site"`, `build = "packages"` and `list = "site"`, and no `credentials`
- **THEN** it answers none

#### Scenario: A key the target does not read

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `token = "ghp_abc"` beside `credential` and `files`
- **THEN** it answers unreadable naming `token`, and its words hold no `ghp_abc`

#### Scenario: A cache on Cachix

- **WHEN** the Nix cache target is asked the credentials of an installation whose table names `cachix = "boomdrive"`, `build = "packages"`, `list = "set-x86_64-linux"` and `credentials = { CACHIX_AUTH_TOKEN = "CACHIX_BOOMDRIVE" }`
- **THEN** it answers `CACHIX_BOOMDRIVE`, and no store is read

### Requirement: The policy's installations carry each one's setup

The policy's installations answer SHALL carry, for each installation,
the names of its setup in the order the policy writes them, each as
written, or none where the installation names none
(`an-installation-applied-in-ci-names-its-setup`). The policy SHALL
carry the setup and act on none of it: no apply, publish, check or move
reads or installs an installation's setup.

#### Scenario: An installation applied in CI with its setup

- **WHEN** the policy at a revision declares `staging` of `control-plane`, following `beta`, applied by the CI service `github-actions`, with the setup `mise` and then `proto`
- **THEN** installations answers `staging` of `control-plane`, applied by the CI service `github-actions`, with the setup `mise` and then `proto`

#### Scenario: An installation that names no setup

- **WHEN** the policy at a revision declares `prod`, which names no setup
- **THEN** installations answers `prod` naming no setup

### Requirement: An installation's setup, written and read back

The installations answer's machine-readable form SHALL write an
installation's setup under `setup`, as a list of its names in the order
of their install, and SHALL write no `setup` for an installation that
names none. It SHALL read an installation written with no `setup` as
naming none (57).

#### Scenario: Written and read back

- **WHEN** an installations answer holding `staging`, with the setup `proto`, is written in its machine-readable form and read back
- **THEN** `staging` is written with `setup` `["proto"]`, and reads back the same

#### Scenario: An installation with no setup

- **WHEN** an installations answer whose installations carry no `setup` is read
- **THEN** each installation reads as naming no setup, and writes back with no `setup`

### Requirement: The policy answers the commit of timber's action it names

The policy SHALL answer, for a landed revision, the commit of
`boomdrivedev/timber-action` that its policy names for
`.github/workflows/timber.yml` while timber's release is stuck, and none,
never absent, where it names none or the revision holds no policy
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).

#### Scenario: A commit named

- **WHEN** the policy at the head names timber's action's commit `ac1f56638787cfcb935fb41984584ae95ca201f5`
- **THEN** the answer is that commit

#### Scenario: No commit named

- **WHEN** the policy at the head names no commit of timber's action
- **THEN** the answer is none

### Requirement: The landing answers each branch's newest landing

The landing SHALL answer newest with each branch that it lands on and
that the repository holds, once each, ordered by name, each with the
newest revision that landed answers landed there, and SHALL say how it
was read as landed does (77, 61,
`prune-removes-each-cache-entry-once-its-keeping-time-has-passed`). A
branch with no such revision, or one the repository no longer holds,
SHALL not be answered.

#### Scenario: Two landings on one branch

- **WHEN** the landing lands one revision on `main` and then another, and newest is asked
- **THEN** it answers `main` at the second revision, read from the landing itself

#### Scenario: Two branches

- **WHEN** the landing has landed on `main` and on `bolt/x`, and newest is asked
- **THEN** it answers `bolt/x` and then `main`, each at its newest revision

#### Scenario: A deleted branch

- **WHEN** the landing has landed on `bolt/x`, the repository then deletes `bolt/x`, and newest is asked
- **THEN** `bolt/x` is not answered

#### Scenario: No landing yet

- **WHEN** the landing has landed nothing, and newest is asked
- **THEN** it answers no branch, which is neither absent nor unreadable

### Requirement: The landing answers the newest landing that the host read

The landing SHALL answer last-read of a branch with the newest landing that the
host read from the remote, by the landing's own copy or git's own, whichever
holds the other, asking the remote nothing. It SHALL say when timber read it,
or, where git's copy alone holds it, when its commit is from. It SHALL be
absent where neither copy holds the branch, and refused where neither holds the
other. Where the remote does not answer, landed SHALL answer yes for a revision
that git's copy holds.

#### Scenario: One landing in both copies

- **WHEN** timber's copy and git's name one landing, and last-read is asked
- **THEN** it answers that landing, at the time that timber read it

#### Scenario: A commit of the clone's own

- **WHEN** the clone's own branch holds a commit that neither copy holds, and last-read is asked
- **THEN** it answers the newest landing of the copies, and not that commit

### Requirement: The cache is kept only by landings read from their source

The landing MAY answer newest and verdicts-of from its copy as last
fetched, saying so. What names the cache entries to keep or carry SHALL
take neither answer so read, and SHALL answer unreadable with the
remote's words and when the copy was fetched (77,
`each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store`).
With no remote bound, the repository itself is the source.

#### Scenario: Newest answered from the copy

- **WHEN** newest is answered from the copy, and the entries that the newest landings name are asked for
- **THEN** the answer is unreadable with the remote's words and the time of the copy, and no verdicts are asked

#### Scenario: Verdicts answered from the copy

- **WHEN** newest is answered from the remote, and the verdicts of one of its revisions from the copy
- **THEN** the answer is unreadable, naming that revision, with the remote's words and the time of the copy

### Requirement: The landing answers the repository's default branch

The landing SHALL answer the default branch as the remote names it, `main` where
it names none, and where it does not answer, the one that it named last, by
timber's copy, else git's. With no remote bound it SHALL be the repository's
`main`, else the one branch held, never the one checked out. It SHALL be
unreadable where the remote and both copies say nothing, and where such a
repository holds several (`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A repository with a bolt

- **WHEN** the landing lands a revision on `main` and one on `bolt/x`, and the default branch is asked
- **THEN** it answers `main`

#### Scenario: A remote that went away

- **WHEN** a bare clone, where git keeps no copy of the remote's branches, asked the default branch, and asks again with the remote away
- **THEN** it answers the same branch, and an apply, a move and a promotion go on by the landing as last read

#### Scenario: No remote and no main

- **WHEN** a repository with no remote holds `trunk` and `bolt/x`, `bolt/x` checked out
- **THEN** the default branch is unreadable, naming both

### Requirement: The landing answers the results recorded at a revision

The landing SHALL answer checks-at with every signed result recorded at a
revision itself, each naming its check, its build identity, its outcome
and its signer, with its signed envelope as recorded and where the
landing found it, and SHALL say how it read them, as verdicts-of does
(12, 78). A result that the merge that landed the revision made at another
combination SHALL not be among them, and checks-at SHALL change no answer
of verdicts-of.

#### Scenario: No result at the revision

- **WHEN** checks-at is asked of a revision at which nothing is recorded
- **THEN** it answers an empty set, which is not absent and not unreadable

#### Scenario: A merge's verdict and a later result

- **WHEN** the merge that landed a revision recorded a pass of `lint` at another combination, and a pass of `cli:test-tools` was then recorded at the revision
- **THEN** verdicts-of answers the pass of `lint` alone, and checks-at the pass of `cli:test-tools` alone

### Requirement: Check is a kind a channel requires and no claim is of

The kinds SHALL hold `check`, the kind of a required claim that a signed
result at a version's revision meets. No predicate type SHALL read as a
claim of it, and timber SHALL sign none
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

#### Scenario: A predicate read

- **WHEN** each predicate type that the public catalogue names is read into its kind
- **THEN** none answers `check`

### Requirement: A refusal for checks names each one not met

The refusal of a version that does not meet every required check SHALL
name the channel, its component, the version, its revision and each check
not met, in the policy's order, with the signers that count for it and
whether it is missing or failed, a failed one naming who failed it and a
missing one an expired signer that passed it, where there is one. Its
machine-readable form SHALL read back the same (57, 58).

#### Scenario: A refusal read back

- **WHEN** a refusal naming `cli:test-e2e` missing and `cli:test-perf` failed by `forge` is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming both checks in that order

### Requirement: A wait for checks names each one not met

Where the version a channel waits for does not meet every required check,
the wait SHALL name each check not met as a refusal for checks names it,
beside the first requirement wanted. A wait for anything else SHALL be
written as before (57).

#### Scenario: A wait read back

- **WHEN** an answer that `stable` waits for `1.4.3` naming `cli:test-tools` missing and `cli:test-e2e` missing is written in its machine-readable form and read back
- **THEN** it is the same answer, naming both checks

#### Scenario: A soak's wait

- **WHEN** an answer that `stable` waits on a soak alone is written in its machine-readable form
- **THEN** it names no check

### Requirement: The policy answers where a repository's keys are

The policy SHALL answer, for a landed revision, the address where the
repository's keys are and the names of what opens it, and none, never
absent, where it names none or the revision holds no policy
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: An address named

- **WHEN** the policy at the head names the store `awssm://eu-west-1` and no sign-in
- **THEN** the answer is that address and no name

#### Scenario: None named

- **WHEN** the policy at the head names no store
- **THEN** the answer is none

### Requirement: A host or a job answers the address kept for an installation

The binding SHALL answer the address that `timber init` kept for an
installation where this apply runs, none where none is kept, and unreadable
in the source's words where it cannot be read. It SHALL read no key and no
sign-in for the answer.

#### Scenario: An address kept

- **WHEN** the setup kept `awssm://eu-west-1` for `site/live`, and an apply asks for it
- **THEN** the answer is `awssm://eu-west-1`

#### Scenario: None kept

- **WHEN** no setup ran for `site/live` where the apply runs
- **THEN** the answer is none

### Requirement: A host or a job says whether it is a job

The binding SHALL answer the variable that shows that this runs in a CI job, and
none on a computer: one that a CI service sets in each job, one by which a job
proves who it is, or one that holds a sign-in of the policy's store, which a
computer keeps in no variable. An empty one, `false` and `0` SHALL show none.

#### Scenario: A job

- **WHEN** `GITHUB_ACTIONS` is `true`, `CODEBUILD_BUILD_ID` holds an id, or `TIMBER_SIGN_IN_ACCESS_TOKEN` is set and the policy names `access_token`
- **THEN** the answer is that variable

#### Scenario: A person's computer

- **WHEN** `AWS_PROFILE` and `GITHUB_TOKEN` alone are set
- **THEN** the answer is none

### Requirement: Landed names the revision whose gate judged the landing

With a yes, landed SHALL also answer the judging revision: the revision
that the landed commit names as the one whose gate judged its landing,
on its first-parent line, or none where it names none. A no SHALL name
none (77, `the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`). The
answer's JSON SHALL carry the revision as `judging`, and SHALL leave the
key out where it names none, so an answer without it reads back as one
that names none.

#### Scenario: A landing that names its judging revision

- **WHEN** landed answers yes for a revision whose landing commit names `4f2a9c1` as its judging revision, and the answer is read back from its JSON
- **THEN** it reads back landed, naming `4f2a9c1` as its judging revision

#### Scenario: An answer that names none

- **WHEN** an answer of landed whose JSON holds no `judging` key is read
- **THEN** it reads as one that names no judging revision

### Requirement: The declarations name the policy file a revision lacks

The policy seam's declarations SHALL say, for a revision that holds no
policy file, which file the revision lacks, as the policy profile names
it, beside the one component that such a revision declares; and SHALL
name no file for a revision that holds one
(`the-policy-seam-answers-the-repositorys-declarations`). The answer's
JSON SHALL leave the key out where it names none.

#### Scenario: A revision with no policy file

- **WHEN** the policy file profile is asked the declarations of a revision whose tree holds no `.config/timber.toml`
- **THEN** it answers the one component `repository`, saying the revision lacks `.config/timber.toml`

#### Scenario: A revision with a policy file

- **WHEN** the policy file profile is asked the declarations of a revision whose tree holds `.config/timber.toml`
- **THEN** its answer names no file the revision lacks

### Requirement: A policy's landing is a kind of claim

`policy_landing` SHALL be a kind of claim, written under timber's
predicate type for it. Its subject SHALL be the digest of the policy
file, or of no bytes where the revision holds no file. It SHALL name the
landed revision and no build. Its body SHALL name each root file by name,
path and digest, in order by name, and the digest of the envelope of the
record before it, or none for the repository's first
(`a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it`).

#### Scenario: A record written and read back

- **WHEN** a `policy_landing` claim about a policy file's digest at revision `4f2a9c1`, naming the root `acme` with its path and digest and a predecessor, is written in its machine-readable form and read back
- **THEN** it is the same claim, its predicate type timber's for `policy_landing`

#### Scenario: The first record

- **WHEN** a `policy_landing` claim names no predecessor
- **THEN** its body holds no predecessor, and it reads back naming none

#### Scenario: Read as no member's signature

- **WHEN** a `policy_landing` claim is read as a `policy_change`, or a `policy_change` as a `policy_landing`
- **THEN** it is none

### Requirement: The policy answers what it declares for timber's workflow

The policy SHALL answer, for the checkout and at no revision, what it
declares for `.github/workflows/timber.yml`: what starts a publish, its channel
patterns, installations and tools told of each deploy, the commit of
`boomdrivedev/timber-action` it names while timber's release is stuck, and its
`[secrets]`, or none of each. The answer SHALL carry no signer, claim or gate
(`the-policy-is-read-from-a-landed-revision`,
`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`).

#### Scenario: A commit named

- **WHEN** the checkout's policy names timber's action's commit `ac1f56638787cfcb935fb41984584ae95ca201f5`
- **THEN** the answer carries that commit

#### Scenario: What starts a publish

- **WHEN** the checkout's policy names `[publish] runs = { schedule = "launchd" }`
- **THEN** the answer carries the scheduler `launchd` as what starts a publish

#### Scenario: No commit named

- **WHEN** the checkout's policy names no commit of timber's action
- **THEN** the answer carries none

#### Scenario: A checkout with no policy

- **WHEN** the checkout holds no policy, and the workflow's policy is asked
- **THEN** the answer carries no pattern, no installation, no tool, no commit and no store, and is not absent

### Requirement: A signer's listing carries the installations its reports count for

A signer as a policy names it SHALL carry the installations its reports
count for, each as the policy writes it, or none where the policy names
none, which is every installation
(`a-report-signer-that-names-installations-counts-only-for-them`). A
listing with none SHALL name no `installations`.

#### Scenario: Written and read back

- **WHEN** a listing that names `control-plane.staging` is written as JSON and read back
- **THEN** it is the same listing, naming `control-plane.staging`

#### Scenario: A listing with no list

- **WHEN** a listing that names no installations is written as JSON
- **THEN** it holds no `installations` member, and reads back the same listing

### Requirement: A target is handed the credentials it answered

current, apply and report SHALL each be handed the credentials that the
target answered for the installation, by name, and SHALL reach a
credential in no other way. A target SHALL hand each to its tool's runs
of that operation alone, and SHALL keep none after it. desired and
`credentials` SHALL be handed none (`timber-keeps-no-credential`).

#### Scenario: A credential handed to an apply

- **WHEN** the core asks an apply of an installation whose target answered `CF_PRODUCTION`
- **THEN** the target is handed the value of `CF_PRODUCTION` and no other credential, and its debug form holds no value

### Requirement: A target answers which of its settings name outputs

A target SHALL answer, for an installation, each setting it reads whose
value names an output or a list of outputs: its key, whether the table
must give it, and the outputs named, its default's where the table gives
none, in order by key. It SHALL read its own settings alone, run nothing
and open no credential, answer none where no setting names an output, and
answer unreadable naming the key, as desired does, where it cannot read
its settings.

#### Scenario: The files of a GitHub release

- **WHEN** the GitHub release target is asked of an installation whose table names `files = ["app-arm64.tar.gz", "app-x64.tar.gz"]`
- **THEN** it answers `files`, not required, with both outputs, and `gh` is not run

#### Scenario: Dash0's dashboards

- **WHEN** the Dash0 target is asked of an installation whose table names `dashboards = ["overview"]`
- **THEN** it answers `dashboards`, required, with `overview`

#### Scenario: The Nix cache's list

- **WHEN** the Nix cache target is asked of an installation whose table names `list = "set-x86_64-linux"`
- **THEN** it answers `list`, required, with `set-x86_64-linux`

#### Scenario: A clan machine's closure

- **WHEN** the clan target is asked of an installation whose table names `machine = "srv"` and `closure = "srv-closure"`
- **THEN** it answers `closure`, required, with `srv-closure`

#### Scenario: An archive left to its default

- **WHEN** the `cloudflare_workers` target is asked of an installation of `site` whose table names no `archive`
- **THEN** it answers `archive`, not required, with `site.tar.gz`

#### Scenario: An adapter of no output

- **WHEN** the `alchemy` target is asked of an installation
- **THEN** it answers no setting

### Requirement: A target makes its runs in the checkout it is given

A target that runs a program in a checkout, and the maker of targets from the
repository's definitions, SHALL make each run in the checkout last given in place
of the one that it was bound in, and in the bound one again once none is given.

#### Scenario: A worktree and back

- **WHEN** timber's `alchemy`, bound in a checkout, is given a worktree, applies, is given none, and applies
- **THEN** the first deploy runs in the worktree and the second in the bound checkout

### Requirement: A target is told that an apply starts and that it ended

The core SHALL tell a target that an apply starts, with the version that it
judged and the credentials it read, before it asks what runs, and SHALL end the
apply with what the target answers where that stops it. It SHALL tell the target
that the apply ended after every step that ends one, once the report is read
where there is one. What a target made for the apply SHALL go away then.

#### Scenario: An apply that stops

- **WHEN** a target's apply answers unreadable
- **THEN** the target is told that the apply ended, and the apply answers those words

### Requirement: A target says the place where it puts an installation

A target SHALL say the place that an installation's version goes to for the
channel that it is of, as its settings fill to it, the same words for the same
place; the setting that says it, and whether that can hold the channel; and why
its system takes no such place. It SHALL say none where no version overwrites
another's, and for a host's or a repository's definition, whose runs timber
cannot judge. It SHALL read its settings alone and run nothing.

#### Scenario: Two channels that meet

- **WHEN** timber's `cloudflare_workers`, `github_release`, `clan`, `dash0` or `jira_version` is asked for two channels
- **THEN** it says for both the same Worker, release marked latest or tag of the major version, machine, dataset, or project

#### Scenario: A stage

- **WHEN** timber's `alchemy` is asked for `alpha/x` with `stage = "preview-{{channel_slug}}"`, and with `stage = "preview-{{channel}}"`
- **THEN** it says the stage `preview-alpha-x` and the setting `stage`, and then that Alchemy takes no `/` in a stage

#### Scenario: Two stacks of one program

- **WHEN** `alchemy` is asked with one `stage`, `folder` and `program` and two values of `stack`
- **THEN** the two places are one, since the deploy never reads `stack`

#### Scenario: Two channels that never meet

- **WHEN** timber's `nix_cache` is asked, whose cache holds each path by its hash
- **THEN** it says none

#### Scenario: A definition of the repository's

- **WHEN** the repository defines `[adapters.cloudflare_workers]` with one name in its apply
- **THEN** it says none

### Requirement: The policy answers the signers it names

The policy SHALL answer, for a revision, each signer its policy names,
with its verifier and what it may claim, once each, in the order the
policy names them, as every other answer of that revision carries the
signer. A revision that holds no policy, or whose policy names no
signer, SHALL answer an empty list, never absent
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: The signers at two revisions

- **WHEN** one revision's policy names `laptop` and `main`, and a later one's names `main` alone under another key
- **THEN** the first answers `laptop` and `main`, and the later answers `main` with its new key

#### Scenario: A revision with no policy

- **WHEN** the signers are asked at a revision that holds no policy
- **THEN** the answer is an empty list

### Requirement: The policy answers for an older revision

The policy SHALL give every answer that it gives of a revision also as one
of an older revision, which leaves out each key that the policy does not
know. Asked in the plain way, it SHALL answer unreadable where the revision
holds such a key. For a revision that holds none, the two ways SHALL give
the same answers.

#### Scenario: A revision with an unknown key

- **WHEN** a revision's policy holds an unknown key, and the channels are asked in each way
- **THEN** the plain answer is unreadable, and the answer as of an older revision lists the channels

#### Scenario: A revision with none

- **WHEN** a revision's policy holds no unknown key
- **THEN** each answer is the same in both ways

### Requirement: The policy answers the keys that it leaves out

The policy SHALL answer, for a revision, each unknown key that its policy
holds: the revision, its table, the key, and the closest known key where
one is close. A key at the top level SHALL name no table. Where the
revision holds none, or no policy, the answer SHALL be an empty list, never
absent.

#### Scenario: One key left out

- **WHEN** the unknown keys are asked of a revision whose policy holds one
- **THEN** the answer is that one key with the revision, its table and its closest key

#### Scenario: No policy

- **WHEN** the unknown keys are asked of a revision that holds no policy
- **THEN** the answer is an empty list

### Requirement: Each kind of claim reads under the type that stays

A claim SHALL read as a provenance under
`https://slsa.dev/provenance/v1`, a rebuild under
`https://slsa.dev/verification_summary/v1`, a test under
`https://in-toto.io/attestation/test-result/v0.1`, a link under
`https://in-toto.io/attestation/link/v0.3`, and a promotion, a report, a
layout policy, a policy change, a policy landing and a fetch each under
`https://timber.dev/claim/<kind>/v1`. A statement of any other type SHALL
read as no claim of timber's.

#### Scenario: A catalogued kind and one of timber's own

- **WHEN** a statement under `https://slsa.dev/provenance/v1` and one under `https://timber.dev/claim/promotion/v1` are read
- **THEN** the first is a provenance and the second a promotion

#### Scenario: A type that timber never signs

- **WHEN** a statement names `https://timber.dev/claim/provenance/v1` or `https://timber.dev/claim/verdict/v1`
- **THEN** it reads as no claim of timber's

### Requirement: A kind of timber's own holds its facts in the predicate

A claim of a kind of timber's own SHALL hold each of its facts as a member
of the statement's `predicate`: its `repository`, its `revision` where it
speaks of a commit, and what the kind decides.

#### Scenario: A report's statement

- **WHEN** a report of `live` of `site` is signed
- **THEN** its predicate has the members `repository`, `revision`, `installation`, `component`, `channel`, `version`, `index`, `runs`, `converged_at` and `at`

### Requirement: A catalogued claim names its revision as its catalogue does

A claim of a catalogued type SHALL read the revision from the `gitCommit`
of the entry `source`, or of the one entry that holds a `gitCommit`: a
provenance's resolved dependencies, a link's materials and a test's
configuration. A rebuild SHALL read it from the member
`https://timber.dev/rebuild/v1`. A claim that names none this way SHALL
read as naming no revision, and count for no version (13).

#### Scenario: Another builder's provenance

- **WHEN** a provenance's only dependency with a `gitCommit` has no name
- **THEN** that commit is the revision it names

#### Scenario: Two commits and no source

- **WHEN** a provenance names two dependencies with a `gitCommit`, and neither is `source`
- **THEN** it reads as naming no revision

### Requirement: A provenance reads from SLSA's layout

A provenance in SLSA's layout SHALL read the output from the external
parameters, the ecosystem, name and version from the internal ones, and
the build identity from the invocation's id. Each byproduct SHALL read as
a verdict it carries: its check, build identity, result, signer, revision
and place found, and its envelope byte for byte (12, 13).

#### Scenario: An output's provenance

- **WHEN** a provenance of the build type `https://timber.dev/build/output/v1` for the output `web:package`, with a passing and a failing verdict among its byproducts, is read
- **THEN** it answers that output, its build identity and both verdicts, each envelope at the digest its byproduct names

#### Scenario: A provenance that names no output

- **WHEN** another builder's provenance names no output
- **THEN** it reads as a provenance claim of its revision that names no output

### Requirement: A provenance is told by its build type

A provenance SHALL be told as an output's or as the notes' by the
`buildType` of its `buildDefinition`, whatever other member it holds. A
provenance under `https://slsa.dev/provenance/v1` that names no build type
SHALL read as naming no revision, and count for no version (13).

#### Scenario: A member added at the top

- **WHEN** a member `output` or `notes` is added at the top of a provenance's predicate, an output's of timber's or another builder's
- **THEN** it reads as it did without the member

#### Scenario: No build type

- **WHEN** a provenance under `https://slsa.dev/provenance/v1` names a commit and no `buildType`
- **THEN** it reads as naming no revision

### Requirement: A link reads from in-toto's layout

A link in in-toto's layout SHALL read as a publish's link where its step
is `publish`: the revision from the material `source`, and each other
material as the digest of a verdict's envelope, in the order given, with
no build identity (`a-publishs-link-is-in-totos-link`).

#### Scenario: A link with two verdicts

- **WHEN** a link of the step `publish` with the materials `source`, `verdict-1` and `verdict-2` is read
- **THEN** it answers the revision and both digests in that order

#### Scenario: A link of another step

- **WHEN** a link names the step `build`
- **THEN** it reads as no publish's link

### Requirement: A rebuild matched only as its verification summary says

A rebuild SHALL read as one that matched only where its
`verificationResult` is `PASSED` and its `policy.uri` is
`https://timber.dev/rebuild/v1`.

#### Scenario: A rebuild that matched

- **WHEN** a rebuild that matched is signed and read back
- **THEN** it names its artifact, revision and build identity, and matched

#### Scenario: A summary of another policy

- **WHEN** a verification summary says `PASSED` of the policy `https://example.com/policy`
- **THEN** it is no rebuild that matched

### Requirement: A time in a claim is RFC 3339 text

A promotion's and a report's `at` and a fetch's `fetched_at` SHALL read
from RFC 3339 text, in any zone
(`a-recorded-time-is-rfc-3339-in-a-field-named-at`). A body whose time is
any other value SHALL read as no body of its kind.

#### Scenario: One moment in two zones

- **WHEN** one promotion's `at` is `2025-12-24T01:58:00Z` and another's `2025-12-24T03:58:00+02:00`
- **THEN** both read as the same moment

#### Scenario: A value that is no time

- **WHEN** a promotion's `at` is `yesterday`, or the number 1766541480
- **THEN** it reads as no promotion

### Requirement: A reader passes over a member it does not know

A reader of a signed body SHALL read it as though a member that it does
not know were not there, for every kind
(`a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know`). A
body that lacks a member its kind needs SHALL still read as no body of
that kind.

#### Scenario: A member added later

- **WHEN** a body of each kind holds one more member, `added_later`
- **THEN** it reads as the same body without it

#### Scenario: A member missing

- **WHEN** a fetch's body names no `checksum`
- **THEN** it reads as no fetch

### Requirement: The store holds a copied manifest under the digest it has

put-copy SHALL hold a manifest read from another store under the digest
that store holds it by, in a form the store writes or reads whose bytes
have that digest, and answer it as put-artifact does. Where no such form
has it, put-copy SHALL refuse naming both digests, with nothing written.

#### Scenario: A manifest of the present form

- **WHEN** a manifest that put-artifact held in one store is read and put as a copy in another of the same profile, at its digest
- **THEN** the answer is that digest, not held already, and a second put-copy answers it held already

#### Scenario: A digest that is no form's

- **WHEN** a manifest is put as a copy at the digest of other bytes
- **THEN** it is refused naming that digest and the one the store would write, and a read of either is absent

### Requirement: The landing answers the results that a landing names

The landing SHALL answer, for a landed revision, the signed results that its
landing commit names, each a check, a system and the SHA-256 of the result's
bytes, an empty set where the commit says that there is none; or that a
later landing of its push names them, with that one where the repository
holds it; or that no landing of the branch up to it says anything of
results; or that it says nothing of them and an earlier one does, naming
that one.

#### Scenario: Two checks named

- **WHEN** a landing names a result of `app:build` and one of `site:release`
- **THEN** the answer holds both, in the landing's order, each with its system and its digest

#### Scenario: No result named

- **WHEN** neither a landing nor any before it says anything of results
- **THEN** the answer is that none does, neither absent nor unreadable

### Requirement: Results in no form of the landing's are an answer

Where what a landing commit says of its results is in no form of the
landing's, the landing SHALL answer that, with why, never that the commit
names none. That answer SHALL be apart from an unreadable one, which says
that the landing itself could not be read.

#### Scenario: A line that names no hash

- **WHEN** a landing commit's one line names `app:build` and no hash
- **THEN** the answer is that its results are unreadable, naming the commit and the line

### Requirement: The landing is asked about some checks or every one

An asker MAY name the checks that it asks a landing's results of. The
landing SHALL then answer the results of those checks alone, and, where its
commit names results and none of theirs, SHALL say so, apart from a commit
that says that there is none.

#### Scenario: One check of two

- **WHEN** a landing names a result of `app:build` and one of `site:release`, and is asked of `app:build`
- **THEN** the answer holds the result of `app:build` alone

#### Scenario: No check of those named

- **WHEN** the same landing is asked of `docs:build`
- **THEN** the answer is that it names results and none of `docs:build`

### Requirement: The landing reads a signed result

The landing SHALL read the bytes of a signed result into its envelope, the
system it ran on, and each check that ran in it, with its build identity,
its outcome and the digest of each file it made. It SHALL verify no
signature and name no signer. Bytes in no form of the landing's SHALL be
unreadable, with why.

#### Scenario: A result read

- **WHEN** the bytes of a run in which `app:build` passed and made one file are read
- **THEN** the answer holds that check with its build identity, its pass and the file's digest, and the envelope whole

#### Scenario: Other bytes

- **WHEN** the bytes `not a result` are read
- **THEN** the answer is unreadable

### Requirement: The landing gives the command that makes a result again

The landing SHALL give, for a branch, a landed revision and a check, the
whole command that makes the check's files and signed result again, so a
refusal names a command that runs as written, and the core names no
landing's program.

#### Scenario: The command

- **WHEN** the command is asked for a check of a landed revision
- **THEN** it names the revision and the check

### Requirement: A signed result's store name is spelled once

A signed result's store name SHALL be `cache/runs/sha256-` and the 64 hex
digits of its bytes' SHA-256, made by the seams' one function, which the
core and every store profile call.

#### Scenario: The name of a result

- **WHEN** the seams spell the name of the result whose bytes' digest is `sha256:` and 64 times `a`
- **THEN** it is `cache/runs/sha256-` and 64 times `a`

### Requirement: A cache entry named again where it is gets a new moment

A name under `cache/` that is made at the digest it is at already, with
that digest expected, SHALL stay there and take the moment of that make as
its push moment. No other name of the store SHALL change.

#### Scenario: The same digest again

- **WHEN** a cache entry is made at a digest, and later made at it again from it
- **THEN** the listing answers the entry at that digest with the later moment

### Requirement: A lost result is a refusal of its own

The refusal for a signed result that the store lacks, or for a file that
the result names for its check, SHALL name the check, the result's digest,
the file's where it is the file that is gone, and the command that makes
both again. It SHALL round-trip through the machine-readable form (57,
58).

#### Scenario: The refusal round-trips

- **WHEN** the refusal of a lost result and the refusal of a lost file are each written as JSON and read back
- **THEN** each reads as the same refusal

#### Scenario: The words

- **WHEN** the refusal is said as text
- **THEN** it names the check, the digest and the whole command, and says that this commit stays without a release, and that the next landing carries it where it comes within 7 days of that command's run

### Requirement: A landing that says nothing of its results is a refusal of its own

The refusal for a landing that says nothing of signed results, where an
earlier landing of the branch does, SHALL name both revisions, and SHALL
round-trip through the machine-readable form (57, 58).

#### Scenario: The refusal round-trips

- **WHEN** the refusal naming a landing and the earlier one is written as JSON and read back
- **THEN** it reads as the same refusal

### Requirement: An entry before the last of its push is a refusal of its own

The refusal for a landing whose results a later landing of the same push
names SHALL name the landing, and the later one where it is known, and SHALL
round-trip through the machine-readable form (57, 58).

#### Scenario: The refusal round-trips

- **WHEN** the refusal is written as JSON and read back, with the later landing and without it
- **THEN** each reads as the same refusal

#### Scenario: The words

- **WHEN** the refusal is said as text
- **THEN** it says that a later landing of the same push holds the work, and names that landing or says that this clone does not have it

### Requirement: The landing asks for checks at a landed revision

The landing SHALL take an ask for one or more named checks at a revision
of a branch, and SHALL answer, without waiting for them, where each
stands, once each and in the order asked: running, waiting, passed or
failed, with why where it gave one, and which landing answered. The answer
SHALL be no verdict, and SHALL change no answer of checks-at.

#### Scenario: Two checks asked for

- **WHEN** `shop:load-test` and `shop:accessibility` are asked for, the first starts and no machine may run the second
- **THEN** the answer gives `shop:load-test` running and `shop:accessibility` waiting with why, in that order

#### Scenario: An answer is no result

- **WHEN** the landing answers a check passed, and no signed result of it is recorded at the revision
- **THEN** checks-at answers no result of it

### Requirement: An ask that is not taken names its checks

An ask that the landing does not take SHALL be refused naming the
revision, each check asked for and one of four reasons: the landing runs
no check when asked, it signs no result, timber runs in a CI job, or the
landing refused, with its words verbatim. No check SHALL then have been
asked for. An ask that could not be read SHALL be unreadable, never
refused (58, 59).

#### Scenario: Each reason read back

- **WHEN** a refusal of each of the four reasons is written as JSON and read back
- **THEN** it is the refusal written, with its revision, its checks and its reason

#### Scenario: The landing's own refusal

- **WHEN** the landing refuses with the words `no task of 4f1c9ae has shop:scan`
- **THEN** the refusal names `shop:scan` and carries those words

### Requirement: The policy answers the tools told of each deploy

The policy SHALL answer, for a revision, each integration that is on and is
told of deploys: its name, its adapter, the name of its credential where it
has one, the repository's own definition of the tell where there is one, and
the installations it is told of, each by component and name. The answer
SHALL be ordered by the integration's name
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: Two tools

- **WHEN** the policy at a revision turns on `tracker` for `site/production` and `github` for each installation
- **THEN** the answer is `github` with each installation that is no release, and then `tracker` with `site/production`

#### Scenario: No tool

- **WHEN** the policy at a revision names no `deployments`
- **THEN** the answer is an empty list

### Requirement: The policy answers what is written

The policy SHALL answer, for a landed revision, its text as written, none
where the revision holds none, and the tables that it writes of one
installation and of the channel that the installation follows, each whole
under its full name. Both SHALL be for a person to read, and no check SHALL
judge by them.

#### Scenario: One installation's tables

- **WHEN** the policy at a revision writes `[installations.web.live]`, which follows `beta`, `[channels.web.beta]` and another installation
- **THEN** the tables of `live` are those two and no other

#### Scenario: A channel that timber gives

- **WHEN** `live` of `web` follows `beta`, and the policy writes no table for `beta`
- **THEN** the tables of `live` are `[installations.web.live]` alone

### Requirement: The binding tells a tool of a deploy

The binding SHALL hold one maker of tellings, which the core hands a tool, a
deploy and the reading of the tool's key, and which tells that tool one state
at a time. The maker SHALL ask for the key only for a tool that it tells.
The deploy SHALL name the installation, its channel, its address where it
has one, and the verified version. The core SHALL tell a tool in no other
way, and SHALL hand the same maker what a tool never took
(`each-seam-is-reached-through-one-interface`).

#### Scenario: A tool handed a deploy

- **WHEN** an apply deploys to an installation that two tools are told of
- **THEN** each tool's telling is handed the same deploy and its own key alone

#### Scenario: A tool that the maker tells nothing of a deploy

- **WHEN** the maker tells a tool nothing of the deploy, whatever its key
- **THEN** the maker answers why, and the tool's key is not read

### Requirement: A tool that is told carries its settings

The policy's answer of a tool that is told of deploys SHALL carry the settings
that its tell takes, as the revision's file writes them, and no other key of
the integration's table
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: Jira's site

- **WHEN** `[integrations.jira]` at a revision names `site` and `deployments = true`
- **THEN** the answer for that revision holds `jira` with `site`, whatever a later revision names

#### Scenario: A tool with no settings

- **WHEN** the policy turns on `github` for deploys
- **THEN** its answer holds no settings, and is written as it was before

### Requirement: A deploy carries its move's number

The deploy that the core hands a tool SHALL carry the number of its move in
the channel's chain, the first being 1. A later move SHALL have a greater
number, and an apply of the same move again the same one.

#### Scenario: Two moves

- **WHEN** a channel's chain holds three moves, and an apply deploys the third twice
- **THEN** each tool is handed the number 3 both times

### Requirement: A target's report may hold a note

A target's report MAY hold a note, a line in timber's words that says what the
target did not do. The core SHALL answer it with the report and SHALL decide
nothing by it. The report claim SHALL not hold it.

#### Scenario: A note

- **WHEN** a target reports the version applied with a note
- **THEN** the apply's answer holds the note, the report claim is signed as with none, and no claim holds the note

#### Scenario: No note

- **WHEN** a target reports with no note
- **THEN** the apply's answer is written as it was before

### Requirement: The state inactive carries the version before

The state `inactive` that the core hands a tool SHALL hold the version that
the deploy replaced: its version, its index, its tag, and its issues or the
answer given in their place. What a tool was not told SHALL say whether it is
the deploy, one state, or which version the deploy replaced.

#### Scenario: A version replaced

- **WHEN** an apply of `1.2.0` tells a tool `inactive` for `1.1.0`
- **THEN** the state holds `1.1.0` with its index, its tag and its issues, and the deploy handed with it stays that of `1.2.0`

### Requirement: A target says whether what runs an installation gives its credentials

Asked of what runs an installation, a CI service, a kind, a schedule or a preview, a
target SHALL answer whether that gives the installation's credentials itself.
Where it does, the credentials are no keys of the installation's place. A
target SHALL answer it from its own code alone, run nothing and open no
credential. The seam SHALL name no service and no target
(`the-core-names-no-outside-system@1db04bfcca10`).

#### Scenario: A target whose credentials are always keys

- **WHEN** a target that no run gives a credential to is asked of a CI service, of a kind and of a schedule
- **THEN** it answers no to each

#### Scenario: A target that one CI service gives its credentials

- **WHEN** a target that one CI service gives its credentials to is asked of that service, of another CI service, and of a kind and a schedule of the same name
- **THEN** it answers yes to that service, and no to each other

### Requirement: A target gives the settings that it is handed

Asked of the settings that a table holds and of what runs the installation,
a target SHALL give the settings that it is to be handed: the table's own,
and what the target fills in where the table leaves it out. It SHALL change
nothing that is written, and answer from its own code alone.

#### Scenario: A setting that the target fills in

- **WHEN** a target fills in `credential` where the CI service `builds` runs an installation, and a table that names none is run by `builds`, by a kind, and by nothing
- **THEN** the first is given with `credential`, and the others as written

#### Scenario: A setting that the table names

- **WHEN** the same target is asked of a table that names `credential = "OWN"`, which `builds` runs
- **THEN** it is given as written

### Requirement: The core hands a target the settings that the target gives

The core SHALL ask a target for the settings to hand it before it asks that
target anything else, once in a reading, and hand the answer to that target
alone, unread. What is signed, recorded or shown SHALL stay as written
(`the-core-names-no-outside-system@1db04bfcca10`).

#### Scenario: A credential that the target filled in

- **WHEN** a target fills in `credential` with `RUN_TOKEN`, which what runs the installation gives, and an apply converges
- **THEN** the target was asked for its settings once, it is handed `RUN_TOKEN`, and neither the answer nor the report names `RUN_TOKEN`

### Requirement: A told tool says what credential the run of a deploy gives it

Asked of a tool that is told of deploys and of what runs one, the binding
SHALL answer the name of the credential that the run gives to tell that
tool, and none where it gives none. It SHALL answer from the tool's own
profile, with nothing opened, alike for `timber check`, `timber init
actions`, `timber init` and `timber apply`. A tool whose adapter nothing
defines SHALL be refused as the policy that names it is, never answered none
(`each-seam-is-reached-through-one-interface@6415200913b4`).

#### Scenario: GitHub told in a job and on a host

- **WHEN** timber's own `github` is asked of a deploy that `github-actions` runs, and of one that a kind runs
- **THEN** the first answer is `TIMBER_GITHUB_TOKEN`, and the second is none

#### Scenario: A repository's own definition

- **WHEN** a repository defines `github` itself, and it is asked of a deploy that `github-actions` runs
- **THEN** the answer is none, and its key is the one that its table names

#### Scenario: A tool that nothing defines

- **WHEN** a tool is asked whose adapter `tracker` neither the policy nor timber defines
- **THEN** it is unreadable naming the integration, `tracker` and the adapters that timber gives

### Requirement: The binding gives the core the words about its CI service

The binding SHALL give the core a CI service's name and what a refusal says
of it: where a person runs the setup, that it keeps no address, and what two
installations of one joined name would share on it. The seams' code SHALL
hold no such words, and the GitHub profile SHALL hold GitHub's
(`the-core-names-no-outside-system@1db04bfcca10`,
`each-tool-takes-github-where-it-already-makes-a-choice@052924dfe31f`).

#### Scenario: Another service's words

- **WHEN** the core is given the words of the CI service `builds`, and refuses a key with no store and an address that is not kept, each of an installation that `builds` runs, and two installations of one joined name
- **THEN** each refusal says the words given, and none says `GitHub`

#### Scenario: A host's binding

- **WHEN** a host binds its seams for an apply or for `timber init`
- **THEN** the words bound are the GitHub profile's

### Requirement: A CI service's words are said of what it runs alone

Of the setup and the kept address, the core SHALL say the words given only
where the service they are for runs the installation. For any other CI
service it SHALL say what it says of a host, which names no service.

#### Scenario: A service with no words

- **WHEN** the core is given the words of the CI service `builds`, and refuses a key of an installation that the CI service `other` runs, with no store and then with no kept address
- **THEN** each refusal says the words of a host, and none names `builds`

### Requirement: The core's code names no GitHub

The core's code SHALL name no GitHub, in code or in a comment
(`the-core-names-no-outside-system@1db04bfcca10`). The name of a rule that a
comment cites is the rule's and not the core's, and SHALL not count.

#### Scenario: The files are searched

- **WHEN** the core's sources `place.rs`, `setup.rs`, `apply.rs`, `lib.rs` and `output_settings.rs` are searched for `github`, in any case, the whole names of the two rules they cite left out
- **THEN** it appears nowhere

### Requirement: verify is asked of a claim of timber's or of a merge queue's result

The core SHALL say with each verify whether the envelope is told as a
claim of timber's or as a merge queue's result, by where it holds the
envelope and never by what the envelope says of itself. A verdict told for
its check, from a landing or carried in a provenance, SHALL be told as a
result, and every other envelope as a claim.

#### Scenario: A landing's result

- **WHEN** a result that the landing answered is told for its check
- **THEN** the signer seam is asked of a merge queue's result

#### Scenario: A provenance and what it carries

- **WHEN** a version's provenance and the verdict it carries are told
- **THEN** the signer seam is asked of a claim for the provenance and of a result for the verdict

#### Scenario: A move carried as a verdict

- **WHEN** a provenance carries, as a verdict of `test`, a promotion that a key listed for verdicts of `test` signed in timber's name
- **THEN** it is asked as a result, and does not count

### Requirement: A signer may give the listing that would name a maker

The signer SHALL answer, for an envelope and what it is told as, the text
by which a policy would list the maker of a good signature on it, or none
where the profile gives no such text. The answer SHALL count for nothing: it
is given to a person in a refusal alone.

#### Scenario: A pool's workflow

- **WHEN** the listing is asked of the workflow identity's profile for a record that a workflow on a branch signed
- **THEN** it is the workflow's identity, as a policy's `workflow` line lists it

#### Scenario: A signature that is not good

- **WHEN** the record's payload was changed after it was signed
- **THEN** the answer is none

### Requirement: A signer may give the fingerprint of a listing

The signer SHALL answer, for the text of a listing, the fingerprint by which
a person compares its key on the computer that holds it, or none where the
profile gives none. The answer SHALL count for nothing.

#### Scenario: A profile that gives no fingerprint

- **WHEN** the fingerprint is asked of the workflow identity's profile
- **THEN** the answer is none

### Requirement: A verdict carries the replays that answer with it

A verdict that the landing answers for a pass of another commit SHALL carry
each replay by which it is the revision's: the signer it was recorded under,
its envelope as made and where it was found. A verdict of the revision's own
SHALL carry none. The landing SHALL not judge who signed a replay.

#### Scenario: A pass of the revision's own

- **WHEN** a verdict is of a check that ran for the revision
- **THEN** it carries no replay, and is written with no word of one

### Requirement: The trust domain's ledger is a seam of its own

Beside Part B's eight, the trust domain's ledger SHALL be one interface,
holding `entries` and `append` and no other operation, by which the core
reaches the ledger of its host's trust domain. A profile SHALL implement
it and nothing of the core (core.2)
(`each-account-has-one-ledger-of-its-keys-and-its-stores-heads`,
`ledger`).

#### Scenario: The ledger's operations

- **WHEN** a reader lists the operations of the trust domain ledger's interface
- **THEN** it has entries and append, and no other, and its code imports nothing of any profile

### Requirement: The seams define the types of the trust domain's ledger

The seams SHALL define the values that cross the trust domain's ledger:
an entry, with its number, its leaf and its event; a key event; a
principal; a domain's digest; a public key in OpenSSH's form; and an
armored `sshsig`. Each SHALL be readable by a program and read back as
the same value (57, `principal`, `trust-domain`).

#### Scenario: An entry written and read back

- **WHEN** an entry that registers the owner's second key, with its two signatures and the head its signer read, is written in its machine-readable form and read back
- **THEN** it is the same entry, its key line and each signature byte for byte

### Requirement: The trust domain ledger's contract

The ledger SHALL answer entries with every entry it holds, in order from
the first, each with its number and its leaf, and an empty list, never
absent, where it holds none; and append, given the head that its caller
read, or none, and an entry, with the entry held at the next number, or
refused naming the head where the ledger's head is another
(`each-principals-key-events-form-their-own-chain`).

#### Scenario: An append after a head that moved

- **WHEN** append is given a head that is not the ledger's head
- **THEN** it is refused naming the ledger's head, and the entries are unchanged

#### Scenario: An empty ledger

- **WHEN** entries is asked of a ledger that holds none
- **THEN** it answers an empty list, and not absent

### Requirement: The policy answers the trust domains it pins

The policy SHALL answer domains, given a landed revision, with each root
whose table pins a trust domain, its name and the domain's digest, in
order by name, and an empty list, never absent, where it pins none
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: One domain pinned

- **WHEN** domains is asked at a revision whose policy pins `sha256:9be0…` under the root `local` and names a trusted root's file under `acme`
- **THEN** it answers `local` with `sha256:9be0…`, and nothing of `acme`

### Requirement: The seams define a signer of every machine

A signer as a policy names it MAY carry the machines it names: the root
and the pinned domain's digest, and for a listing the core makes of one
machine's key, the machine's name, its id and the key's public half in
OpenSSH's form. Each SHALL be readable by a program and read back as the
same value, and a listing that carries none SHALL write none, keeping
the bytes it had (57,
`a-policy-signer-names-every-machine-of-its-domain-for-reports`).

#### Scenario: A signer of every machine read back

- **WHEN** a policy for a layout carrying a signer of every machine of the root `local`, and a listing of the machine `mac-1`'s key, are written in their machine-readable form and read back
- **THEN** each is the same value, the root, the digest, the machine's name, its id and its key among them

#### Scenario: A key's listing keeps its bytes

- **WHEN** a signer listed by a host key is written in its machine-readable form
- **THEN** it writes no machines, and its bytes are those it had before

### Requirement: The binding holds the host's trust domain's ledger

The core's one binding SHALL hold the host's copy of its trust domain's
ledger, reached through the trust domain ledger's interface alone. The
host SHALL bind the store `ledger_local` of timber's data folder,
opened at its first read and never at the binding, so a command that
reads no machine's key opens no ledger (core.2,
`the-host-binds-its-seams-in-one-file`).

#### Scenario: A binding that opens no ledger

- **WHEN** the host's binding for status is made on a host whose `ledger_local` another process holds
- **THEN** the binding is made at once, and `ledger_local` is not opened

#### Scenario: A binding of a state folder with no ledger

- **WHEN** the host's binding for apply is made on a host whose data folder holds no `ledger/host/`
- **THEN** the binding is made, and the data folder still holds no `ledger/host/`

### Requirement: The keys of the host's ledgers are a seam of their own

Beside the trust domain's ledger, the keys SHALL be one interface that
reads and never writes, by which the core learns who holds a key and how
an act stands in a pinned domain, whichever ledger of the host holds that
domain. It SHALL hold `unheld`, `holder` and `standing` and no other
operation, and SHALL name no event of any ledger (core.2).

#### Scenario: The keys' operations

- **WHEN** a reader lists the operations of the keys' interface
- **THEN** it has unheld, holder and standing, and no other, and its code imports nothing of any profile

### Requirement: unheld answers whether the host holds a domain's ledger

unheld SHALL answer, given a domain's digest, none where a ledger of the
host's begins with it, and why the host holds no copy of it otherwise. It
SHALL be unreadable where the host cannot tell.

#### Scenario: A CI job

- **WHEN** unheld is asked in a CI job for the domain of an account
- **THEN** it answers that a CI job holds no copy of an account's ledger

#### Scenario: A domain held

- **WHEN** unheld is asked for the domain of the host's own ledger
- **THEN** it answers none

### Requirement: holder answers who holds a key

holder SHALL answer, given a domain's digest and a public key, the
principal's id that the key was registered for, whether that principal is
an owner, a member, a machine or a host, the entry that registered it and the entry that revoked it, where one did; or that the domain never
held it. A domain that the host holds no ledger of SHALL be unreadable,
naming the domain, and never answered as holding no key.

#### Scenario: A key revoked

- **WHEN** holder is asked for a key registered for the member `sha256:7c2f…` at entry 12 and revoked at entry 35
- **THEN** it answers that principal, that it is a member, 12 and 35

#### Scenario: A machine's key

- **WHEN** holder is asked for a key that an owner registered for the machine `desk`
- **THEN** it answers that machine's id, and that it is a machine

#### Scenario: A key never held

- **WHEN** holder is asked for a key that no entry registered
- **THEN** it answers that the domain never held it, and not absent

#### Scenario: A domain with no ledger here

- **WHEN** holder is asked in a domain that no ledger of the host begins with
- **THEN** it is unreadable naming the domain

### Requirement: standing answers how an act stands

standing SHALL answer, given a domain, a key, a principal, an act's place
and what tells the store's own heads, one of four: for good, with the entry of the head that holds the
act; waiting; revoked, with the revocation's entry; or never held. Given
no place, it SHALL answer by the last head alone, waiting where the key
stands. A head that is not of the store's own tree SHALL hold no act. Each
answer SHALL be readable by a program and read back as the
same value (57).

#### Scenario: An act no head holds

- **WHEN** standing is asked for an act numbered 41 while the newest head of its store in the ledger is at size 40, and its key stands
- **THEN** it answers waiting

#### Scenario: Each answer read back

- **WHEN** each of the four answers is written in its machine-readable form and read back
- **THEN** it is the same answer, with its entry where it names one

### Requirement: The drive store answers where it holds an act

The drive store SHALL answer, given the digest of an envelope, the place
of the event that holds it: its store, its drive, its host and its number
in the store's log; that it holds the envelope with no place yet, while
its event waits for the store's object; or absent. Where it holds the
envelope twice, it SHALL answer the first.

#### Scenario: A move that synced

- **WHEN** the place is asked of a promotion held as event 41 of a store whose object took it
- **THEN** the answer is the store, its drive, the host and 41

#### Scenario: A move that waits

- **WHEN** the place is asked of a promotion whose event the store's object has not taken
- **THEN** the answer is that it is held with no place yet

#### Scenario: An envelope it lacks

- **WHEN** the place is asked of a digest no event of the store holds
- **THEN** the answer is absent

### Requirement: The refusals of an act that does not count for good

A refusal SHALL name, for a person's act that counts for nothing, the
signer, the key's fingerprint and the revocation's entry, or that the
ledger never held the key; and for one that waits, the signer, the act's
digest and the store whose head it waits for (58).

#### Scenario: Each refusal read back

- **WHEN** each of the three refusals is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

### Requirement: A signer says whether a listing names a key

The signer seam SHALL answer, for a signer as a policy lists it, whether the
listing names a key, whose signatures are made in no run. The host key and the
key service SHALL answer yes for a listing of their own form, and every other
profile no. A profile that does not say SHALL be read as no, so a workflow's
signature that names no run is never taken for a key's.

#### Scenario: Each form of listing

- **WHEN** each bound profile is asked of a host key's line, a key service's key ARN, a workflow's identity and a person under a root
- **THEN** the first two are told as keys and the last two are not

#### Scenario: A profile that does not say

- **WHEN** a signer profile gives no answer of its own
- **THEN** no listing is told as a key through it

### Requirement: A provenance and a policy's move state their executor in one form

The body of timber's own form of a provenance, and that of a `ci` promotion,
SHALL state its executor as
`"executor": { "name": <signer>, "confined": <true or false> }`, one type for
both. A provenance in SLSA's layout SHALL hold the same two members as
`timber_executor` in `runDetails.builder`, the form that SLSA asks of an
extension field (`timbers-claims-move-to-the-catalogued-kinds`). A person's
move SHALL state none.

#### Scenario: Both read back

- **WHEN** a provenance and a `ci` promotion that state the executor `studio`, not confined, are each written and read back
- **THEN** each states the same executor, and that it was not confined

#### Scenario: SLSA's layout

- **WHEN** a provenance in SLSA's layout holds `timber_executor` in `runDetails.builder`
- **THEN** it reads as the same statement

#### Scenario: The member under another name or in another place

- **WHEN** a provenance in SLSA's layout holds `executor` in its builder, or among its internal parameters, and no `timber_executor`
- **THEN** it reads as one that states no executor

#### Scenario: A person's move

- **WHEN** `timber promote` answers the statement that a member signs
- **THEN** its body holds no executor

### Requirement: A body that states no executor reads as an open one's

A provenance or a promotion that states no executor SHALL read as made by an
executor that was not confined, naming none, and SHALL be written again with
no word of one
(`a-channels-policy-says-which-executors-it-trusts`).

#### Scenario: A body with no executor

- **WHEN** a provenance and a `ci` promotion that state no executor are read and written again
- **THEN** each reads as an open executor's, and gives the same form

### Requirement: The drive store answers its root at a size

The drive store SHALL answer roots, given sizes, with the root of its own
tree at each, in the order given, and none for a size of 0 or past the
events that its log holds.

#### Scenario: A size that the log reached

- **WHEN** roots is asked for 2 and 9 of a store that holds 3 events
- **THEN** it answers the root of the tree over the first 2, and none for 9

### Requirement: A signer answers the public half of a key that a listing names

A signer's profile SHALL answer public_half, given a listing, with the
public half of the key that the listing names, in OpenSSH's form, where the
profile reads a listing by a key service's key; and none for any other
listing. A half that the service does not give SHALL be unreadable, naming
the key.

#### Scenario: A KMS key listed by its ARN

- **WHEN** public_half is asked for a listing of a KMS key
- **THEN** it answers its `ecdsa-sha2-nistp256` line

#### Scenario: A listing of another form

- **WHEN** public_half is asked of the KMS profile for a listing by an `ssh` line
- **THEN** it answers none

### Requirement: The drive store answers its tree

The drive store SHALL answer tree with its store's name, its drive, the
number of events in its log and the root of the tree over their leaves
in the family's one form, read from the store as its source holds it,
and absent where its log holds no event
(`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`).

#### Scenario: A store of two events

- **WHEN** tree is asked of the store of `local` after a publish and a refusal were recorded in it
- **THEN** it answers the store `timber`, the drive `local`, the size 2 and the root over the two events' leaves

#### Scenario: An empty store

- **WHEN** tree is asked of a store whose log holds no event
- **THEN** it answers absent, naming the store

### Requirement: The signer answers the key it signs a note with

A signer SHALL answer note key, given an identity, with the public half
in OpenSSH's form of the key that signs a note as that identity, read
at the moment of use, reading no secret into its answer and making no
key, and absent naming the identity where no such key is at hand.

#### Scenario: A host key's note key

- **WHEN** the host key bound as `delta` is asked its note key as `delta`
- **THEN** it answers the `ssh-ed25519` public half of its key file, and signs nothing

### Requirement: The signer signs a note

A signer SHALL sign a note, given an identity and a note's text, by
answering the text as a C2SP signed note with one Ed25519 signature
under the key name that is the text's first line; a signer whose key is
no Ed25519 key SHALL refuse, naming the key's kind, and sign nothing.

#### Scenario: A note signed

- **WHEN** the host key bound as `delta` signs the text of a checkpoint whose origin is `boomdrive.dev/timber/d1`
- **THEN** the answer is that text and one signature line under `boomdrive.dev/timber/d1` that verifies under the key's public half

#### Scenario: A key service's key

- **WHEN** the key service signer is asked to sign a note
- **THEN** it refuses naming the key as `ecdsa-sha2-nistp256`, and reaches no key service

### Requirement: A store's head is an event of the trust domain's ledger

The seams SHALL define a store's head as an event of the trust domain's
ledger, beside the key events: its store, its drive, its host, its size,
its root, its checkpoint as written and the moment it was written,
readable by a program and read back as the same value (57,
`each-account-has-one-ledger-of-its-keys-and-its-stores-heads`).

#### Scenario: A head read back

- **WHEN** an entry holding the head of `timber_local` at size 12, with its checkpoint, is written in its machine-readable form and read back
- **THEN** it is the same entry, its checkpoint byte for byte

### Requirement: The store answers the bytes that it holds under a digest

bytes-of SHALL answer the exact bytes that the store holds under a digest, of a
manifest as of a blob, and absent where it holds none. Bytes that do not have
that digest SHALL be refused naming both digests
(`bytes-are-written-only-under-their-own-digest@8a7268fddf53`).

#### Scenario: An index's bytes

- **WHEN** an index is put with put-artifact, and bytes-of is asked for the digest that it answered
- **THEN** the bytes answered have that digest

#### Scenario: An index that timber would write in another form

- **WHEN** a store holds an index with an annotation that timber does not write
- **THEN** bytes-of answers the bytes with that annotation, and they have the digest asked

#### Scenario: A digest that is not held

- **WHEN** bytes-of is asked for a digest that was never put
- **THEN** the answer is absent, neither refused nor unreadable

### Requirement: An envelope is read in DSSE's own form alone

timber SHALL read one form wherever it reads an envelope, a key's and a
workflow's alike
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@f1f4d796bb82`),
and SHALL pass over a member that it does not know.
`material` SHALL hold two members of Sigstore's bundle, `mediaType`, which is
`application/vnd.dev.sigstore.bundle.v0.3+json`, and `verificationMaterial`.

#### Scenario: Sigstore's bundle again

- **WHEN** a workflow signs a claim, and the envelope is put beside the two members of its `material` as `dsseEnvelope`
- **THEN** a public library of Sigstore's reads the three as a bundle

#### Scenario: An envelope in another form

- **WHEN** an envelope whose payload is a list of numbers and whose type is `payload_type` is read
- **THEN** it is no envelope, and the answer says which member it lacks

### Requirement: An envelope is written in DSSE's own form

timber SHALL write each envelope as DSSE's JSON: `payload` in base64,
`payloadType`, and `signatures`, each with its `sig` in base64 and its
`keyid` where it has one. `signer`, and `material` where the signature
carries any, SHALL stand beside them. What the signature covers SHALL be
DSSE's pre-authentication encoding of the type and the payload.

#### Scenario: Another library opens a claim

- **WHEN** a public library of DSSE reads the bytes of a claim that a host's key signed, as a store holds them
- **THEN** it answers the claim's payload, its type and the key's fingerprint, and the key's signature verifies over the encoding that the library makes

### Requirement: An envelope keeps the bytes it was written in

An envelope's digest SHALL be of its own bytes, as they were written. timber SHALL hold, copy, carry, export and answer those
bytes, and SHALL never write an envelope again to compute its digest. A
claim that names another by its envelope SHALL name it by that digest.

#### Scenario: A chain's moves by their bytes

- **WHEN** a channel is moved twice
- **THEN** the second move names the first by the digest of its bytes, and the first keeps them

#### Scenario: Bytes that timber would write otherwise

- **WHEN** an envelope whose JSON has spaces, or a member that timber does not know, is read and written out
- **THEN** its bytes and its digest are those that were read

### Requirement: Each kind of claim is signed under the type that stays

timber SHALL sign each claim, and write each statement that a member
signs, under the type of its kind that stays: the catalogue's for a
provenance, a rebuild, a test and a link, and
`https://timber.dev/claim/<kind>/v1` for every other kind
(`every-record-a-signer-signs-is-a-kind-from-in-totos-catalogue`).

#### Scenario: A catalogued kind and one of timber's own

- **WHEN** a provenance and a promotion are signed
- **THEN** their statements name `https://slsa.dev/provenance/v1` and `https://timber.dev/claim/promotion/v1`

### Requirement: A time in a claim is written as text in UTC

Each time in a claim that timber signs SHALL be RFC 3339 text in UTC,
ending in `Z`: a promotion's and a report's `at`, a report's
`converged_at`, a fetch's `fetched_at` and a rebuild's `timeVerified`
(`a-recorded-time-is-rfc-3339-in-a-field-named-at`).

#### Scenario: A time written

- **WHEN** a promotion made at the second 1766541480 is signed
- **THEN** its body's `at` is `2025-12-24T01:58:00Z`

### Requirement: A rebuild is written as a verification summary

A rebuild SHALL be written as SLSA's verification summary:
`verificationResult` `PASSED` where the digests matched and `FAILED`
where not, `policy.uri` `https://timber.dev/rebuild/v1`, the digest of
the provenance rebuilt among its `inputAttestations`, and the revision
and the build identity in a member named
`https://timber.dev/rebuild/v1`.

#### Scenario: A rebuild written and read back

- **WHEN** a rebuild that matched is written and read back
- **THEN** it names its artifact, revision and build identity, and it matched

### Requirement: The binding answers the repository's address

The binding the core is handed SHALL answer the address of the repository of
its checkout, or that it has none, read once from the landing's remote as
the drive store's repository is. A configuration that can't be read SHALL be
unreadable, and never no address.

#### Scenario: A detached checkout

- **WHEN** a job's checkout is at a commit with no branch, and its one remote is `https://github.com/acme/shop.git`
- **THEN** the binding answers `https://github.com/acme/shop`

#### Scenario: Two remotes

- **WHEN** a checkout has the remotes `origin` and `fork`, and `[landing]` names `fork`
- **THEN** the binding answers the address of `fork`

### Requirement: The drive store answers the addresses that its claims name

The drive store SHALL answer, for a repository, each address that a link or
a move which it holds names, with the root that holds it, in the order that
it recorded them in.

#### Scenario: A repository renamed

- **WHEN** the store holds a publish whose link names `https://github.com/acme/shop`, then one whose link names `https://github.com/acme/store`
- **THEN** it answers both addresses, each with its root, in that order

#### Scenario: Another repository of the drive

- **WHEN** it is asked for `acme/site`, and the drive holds records of `acme/shop` too
- **THEN** it answers from the records of `acme/site` alone

### Requirement: A keeping time is written as a number of seconds

The keeping time's machine-readable form SHALL be `seconds`, a whole
number, beside `given`, and SHALL read back as it was written
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: Thirty days given

- **WHEN** a keeping time of thirty days, given, is written in its machine-readable form and read back
- **THEN** its form is `{ "seconds": 2592000, "given": true }`, and it is the same keeping time

### Requirement: A signed result is listed under its own name

The listing of the cache entries SHALL answer each signed result of the
repository beside the bound build profile's entries, as `runs/sha256-` and
the 64 hex digits of its bytes' digest, with that digest and its push
moment. The removal SHALL take it by that name as it takes any entry.

#### Scenario: A result beside an entry

- **WHEN** a store holds one build's entry and one signed result, and its cache entries are listed
- **THEN** the listing has both, the result as `runs/sha256-` and its digest's hex digits, each with its moment

#### Scenario: A result removed

- **WHEN** the result is removed as it was listed
- **THEN** its name resolves to nothing, and the build's entry still resolves

### Requirement: An entry pushed again is a refusal of its own

The refusal of a removal whose entry has another push moment than the one
given SHALL name the moment that the entry has, or that it has none, and
SHALL round-trip through the machine-readable form (57, 58).

#### Scenario: The refusal round-trips

- **WHEN** the refusal with a moment and the one with none are each written as JSON and read back
- **THEN** each reads as the same refusal

### Requirement: The landing answers the recent landings that name results

The landing SHALL answer, for a branch and a moment, each landing commit
dated after it that a branch or a tag of the repository's remote reaches and
that names signed results, once each, the newest first, with its revision, its
date, its results and whether the branch landed it; an empty set where there
is none. It SHALL answer nothing as last fetched: where the remote does not
answer, the answer is unreadable in the remote's words (59, 77).

#### Scenario: Two landings, one after the moment

- **WHEN** one landing that names a result is dated before the moment, and another after it
- **THEN** the answer holds the second alone, with its date and its results

#### Scenario: A landing that names none

- **WHEN** a landing after the moment says that it has no result, and another says nothing of results
- **THEN** neither is answered

#### Scenario: A remote that does not answer

- **WHEN** the remote stopped answering after the landing last read it
- **THEN** the answer is unreadable in the remote's words

### Requirement: What cannot be read of a recent landing is answered with it

A recent landing SHALL carry each of its lines that is to name a signed result
and cannot be read, as written, and whether the line has a form that the
landing does not know or is plainly broken. One that has such a line and names
no result SHALL be answered too. One whose date cannot be read SHALL be
answered with none, after every other. What a revision's landing says, where a
line of it cannot be read, SHALL carry the results that its other lines name.

#### Scenario: A line beside a result

- **WHEN** a landing after the moment has a line that cannot be read and one that names a result
- **THEN** it is answered with both

#### Scenario: A landing with no date

- **WHEN** one landing that names a result has a date after the moment, and another has none that can be read
- **THEN** both are answered, the second last and with no date

### Requirement: A clone that is not whole answers no recent landings

Asked for the recent landings, the landing SHALL refuse where the clone does
not hold the whole history of every branch and tag of its remote, saying
what it lacks. No other question of the landing SHALL be refused for it.

#### Scenario: Another question in such a clone

- **WHEN** the landing is asked in a shallow clone whether its branch landed the head, and then for the recent landings
- **THEN** the first is answered as ever, and the second is refused

### Requirement: The policy answers what starts a publish

The policy SHALL answer, for a landed revision, what starts the repository's
publish as the policy writes it, a CI service, a kind or a scheduler with its
name, and the project and the region of a build in AWS where it names them; or
none of each, never absent. It SHALL carry them and act on neither
(`a-publish-names-what-runs-it-as-an-apply-does`).

#### Scenario: A build in AWS

- **WHEN** the policy at a revision names the CI service `codebuild` for its publish, with the project `acme-pool-release` in `us-west-2`
- **THEN** the policy answers that binding, that project and that region

#### Scenario: Nothing named

- **WHEN** the revision's policy names nothing that starts a publish, or the revision holds no policy
- **THEN** the policy answers none, and is not absent

#### Scenario: Written and read back

- **WHEN** the answer is written in its machine-readable form and read back
- **THEN** it is the same answer, the binding written as one key, as the policy file writes `runs`

### Requirement: A target says whether it keeps its version's moves

A target SHALL answer keeps-moves, given an installation, with whether it keeps the
version's moves beside what the installation runs, from the installation's settings
alone and with nothing run; no, where it says nothing of its own. keep-moves, given
the installation, the verified version that runs and the credentials, SHALL bring
them up to date and SHALL put no version live.

#### Scenario: A target that keeps none

- **WHEN** keeps-moves is asked of a target that says nothing of its own
- **THEN** it answers no

### Requirement: The drive store records each start and run of an apply

The drive store SHALL record a start, a run's begin, its end, a lapse and an ask,
each answering where it stands: held in the store's order, or waiting for the
cloud. A report and a refusal SHALL each be recorded with the end of the run that
made it. Where the store can't take one, it SHALL answer unreadable with the
store's words.

#### Scenario: A begin that waits

- **WHEN** a begin is recorded while the store's sync is not connected
- **THEN** the drive store answers that it waits for the cloud, and not that it is held

### Requirement: The drive store answers one installation's events in order

The drive store SHALL answer each event that the rule of when reads of one
installation of a component, or of every one, in the store's one order, with the
repository that it is bound to, the names that it had before and how the events
were read. The policies and the moves that the rule reads SHALL be among them, and
so SHALL the events under each earlier name that the drive store was handed.

#### Scenario: Two installations of one name

- **WHEN** starts of `live` of `site` and of `live` of `web` are held, and the events of `live` of `site` are asked
- **THEN** the answer holds none of `web`'s

#### Scenario: A renamed repository

- **WHEN** a begin of `live` was recorded under `acme/old` and one under `acme/app`, and the drive store of `acme/app` was handed the name `acme/old`
- **THEN** the answer holds both begins in the store's order and names `acme/old`

#### Scenario: Events as last read

- **WHEN** the store's sync is not connected
- **THEN** the events are answered as last read, with the sync's words

### Requirement: The drive store answers each event as the store holds it

The drive store SHALL answer each event by its name and its fields as the store
holds them, so the core hands it to the rule unchanged. It SHALL leave out no event
whose name this timber doesn't know, and SHALL say of it whether its schema lets a
reader pass over it (`each-event-is-critical-unless-its-schema-marks-it-skippable`).

#### Scenario: An event of a later timber

- **WHEN** the store holds an event whose name this timber doesn't know
- **THEN** the answer holds it at its place in the order, and says whether it may be passed over
