# export-verification Specification

## Purpose
`timber verify` checks a drive's export by itself, under a trusted root
that it is given and with no call to any service: each store's chain of
events, the cloud's signed tree heads with their proofs, and the
signature on each of timber's steps (142; weir 115).

## Requirements

### Requirement: An export holds one document for each store

A drive's export SHALL be a folder of JSON documents, one for each store
of the drive. Each document SHALL name its format, the store's id and its
object's class, and hold the store's events in their order, its signed
heads, and the proofs that tie them. `verify` SHALL read each `.json`
document of the folder, and nothing else of it.

#### Scenario: Two stores

- **WHEN** an export holds `timber_d1.json` and `flume_d1.json`, each a document of its store
- **THEN** `verify` answers for the two stores, `timber_d1` and `flume_d1`, and for no other

#### Scenario: A folder with no document

- **WHEN** `verify` is given a folder that holds no `.json` document
- **THEN** it answers absent, naming the folder, and checks nothing

#### Scenario: A document that does not read

- **WHEN** a document of the export is not JSON, or lacks its format, the store's id, its class, its events or its heads
- **THEN** `verify` answers that document unreadable, naming its file, and answers each other store

### Requirement: A document's members are named

A store's document SHALL be one JSON object with the members `format`,
the form it is in; `store`, the store's id; `class`, its object's class;
`events`, its run of events in their order; `heads`, the text of each
signed head; and, where it holds them, `before`, the subtrees before its
first event; `consistency`, each consistency proof with its two sizes;
and `included`, each event held alone with its size and inclusion proof.

#### Scenario: A whole log

- **WHEN** a document holds `format`, `store`, `class`, `events` from event 1 and `heads`, and no other member
- **THEN** `verify` reads it, and needs no `before`, `consistency` or `included`

#### Scenario: A member of no form

- **WHEN** a document of the format that `verify` reads holds a member that the form does not name
- **THEN** `verify` answers that document unreadable, naming the member

### Requirement: A document gives each of its parts once

Where an object of a document of the format that `verify` reads gives one
member twice, at any depth, `verify` SHALL answer the document unreadable,
naming that member, and SHALL read neither of the two.

#### Scenario: Two runs of events

- **WHEN** a document holds `events` twice
- **THEN** `verify` answers that document unreadable, naming `events`

#### Scenario: One argument of an event twice

- **WHEN** the `args` of an event hold one name twice
- **THEN** `verify` answers that document unreadable, naming it

#### Scenario: Two formats

- **WHEN** a document holds `format` twice
- **THEN** `verify` answers that document unreadable, naming `format`

### Requirement: An event is held in the form of its store's log

Each event of a document SHALL hold its `number`, its `parent`, its
`name`, its `args` as the log holds them or null, its `client` and its
`session`, as LiveStore's log records them. `verify` SHALL read the
event's leaf from these alone, and from no time or other field.

#### Scenario: A field more

- **WHEN** an event of a document also holds the time its object stored it
- **THEN** its leaf is the leaf of the same event with no time

### Requirement: Each store's chain holds without a gap

`verify` SHALL hold a store's chain only where its first event is
numbered one more than the events that its `before` covers, or 1 where
it has none, each later event is numbered one more than the one before
it, and each event's `parent` is the number before its own. Otherwise
the chain SHALL fail, naming the first event that breaks it.

#### Scenario: Five events in order

- **WHEN** a document holds the events numbered 1 to 5, each naming the number before it as its parent, and the first naming 0
- **THEN** the store's chain holds

#### Scenario: A missing event

- **WHEN** a document holds the events numbered 1, 2, 4 and 5
- **THEN** the chain fails, naming event 4 as the one that follows event 2

#### Scenario: A wrong parent

- **WHEN** event 3 of a document names 1 as its parent
- **THEN** the chain fails, naming event 3 and its parent

### Requirement: An event's leaf is the family's one form

`verify` SHALL compute each event's leaf as
`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`
fixes it: the SHA-256 of the byte 0 and the RFC 8785 JSON of the hash
of its arguments, its client, its name, its number, its parent and its
session. The tree over the leaves SHALL be RFC 9162's.

#### Scenario: The claim's example

- **WHEN** the event `v1.Example`, number 1, parent 0, client `c1`, session `s1`, with the arguments `{"b":2,"a":"x"}`, is read
- **THEN** its leaf is `16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138`

#### Scenario: No arguments

- **WHEN** an event's `args` is null
- **THEN** its leaf's `args` is `74234e98afe7498fb5daf1f36ac2d78acc339464f950703b8c019892f982b90b`, the SHA-256 of `null`

#### Scenario: Arguments in another order

- **WHEN** two events differ only in the order of the keys of their arguments
- **THEN** their leaves are equal

### Requirement: A head is a checkpoint of its own store

Each head of a document SHALL be a C2SP checkpoint as a C2SP signed
note, whose origin is `boomdrive.dev/<class>/<store id>` of that
document. A head of another origin, or text that is no signed
checkpoint, SHALL fail, naming the head.

#### Scenario: Another store's head

- **WHEN** the document of `timber_d1` holds a head whose origin is `boomdrive.dev/FlumeStore/flume_d1`
- **THEN** that head fails, naming its origin, and the store does not hold

#### Scenario: No checkpoint

- **WHEN** a head's text has no size line
- **THEN** that head fails as no checkpoint

### Requirement: A head is signed by a key that the trusted root gives

`verify` SHALL count a head as signed only where its note carries an
Ed25519 signature, under the key name of its origin, that verifies by
one of the head keys that the trusted root gives. A head that no given
key signed SHALL fail, naming its size.

#### Scenario: A head of a given key

- **WHEN** a head is signed by the Ed25519 key whose public key the trusted root's `[heads]` gives, under its origin's key name
- **THEN** the head is signed

#### Scenario: A head of another key

- **WHEN** a head is signed by a key that the trusted root does not give
- **THEN** the head fails, naming its size and that no given key signed it

#### Scenario: The cloud's verifier key

- **WHEN** the trusted root gives the public key of the cloud's committed vector for its local stage, and `verify` makes that key's verifier for `boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7`
- **THEN** the verifier key is `boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7+e9bb61a6+AX8jjWR1nVV/kJTZiZ+he/POZnBVf/C63yeHFy4zT9Pi`

#### Scenario: The signed note's reference

- **WHEN** the signed note of the example in golang.org/x/mod/sumdb/note's documentation is read with that example's verifier key
- **THEN** its signature verifies

### Requirement: A head's root is the tree's root at its size

Where the events that a document holds give a head's size, from the size
that its `before` covers to its last event, `verify` SHALL hold the head
only where its root equals the root of the tree at that size. Otherwise
the head SHALL fail, naming its size and both roots.

#### Scenario: A head over the held events

- **WHEN** a document holds events 1 to 5 and a signed head at size 3 whose root is the tree's root over the first three leaves
- **THEN** the head holds

#### Scenario: An altered event

- **WHEN** the arguments of event 2 are changed after the head at size 3 was signed
- **THEN** the head at size 3 fails, naming its root and the root that the events give

### Requirement: The events before the first are given by their subtrees

Where a document's events begin after event 1, its `before` SHALL hold
the root of each perfect subtree of the events before the first, the
largest first, as RFC 9162 splits them. Their root SHALL be the root of
a head at that size that is signed, or the chain SHALL fail.

#### Scenario: Events from a snapshot

- **WHEN** a document holds events 5 to 8, a `before` of the root of the tree over events 1 to 4, and a signed head at size 4 with that root
- **THEN** the chain holds, and a head at size 8 holds where its root is the tree's over all eight

#### Scenario: Subtrees that no head gives

- **WHEN** the root of a document's `before` is the root of no signed head of that size
- **THEN** the chain fails, naming its first event

### Requirement: A head beyond the events is held by a consistency proof

A head whose size the held events do not give SHALL hold only where the
document carries an RFC 9162 consistency proof between it and a head
that holds, and the proof checks. A head with no such proof SHALL be
answered unproved, and one whose proof does not check SHALL fail.

#### Scenario: An earlier head

- **WHEN** a document holds events 5 to 8 from a head at size 4 and a signed head at size 2, with the consistency proof from size 2 to size 4
- **THEN** the head at size 2 holds

#### Scenario: No proof

- **WHEN** the head at size 2 comes with no consistency proof
- **THEN** it is answered unproved, naming its size

#### Scenario: A proof that does not check

- **WHEN** the consistency proof from size 2 to size 4 has one hash changed
- **THEN** the head at size 2 fails, naming the proof

### Requirement: An event held alone is held by an inclusion proof

Each event that a document holds alone, outside its run of events, SHALL
carry an RFC 9162 inclusion proof at the size of a head that holds.
`verify` SHALL hold it only where the proof ties its leaf to that head's
root, and otherwise SHALL fail it, naming its number.

#### Scenario: A step from before the snapshot

- **WHEN** a document holds event 2 alone with its inclusion proof at size 4, and a head at size 4 that holds
- **THEN** event 2 is held

#### Scenario: A proof at a size with no head

- **WHEN** event 2's proof is at size 6, and no head at size 6 holds
- **THEN** event 2 fails, naming its number and the size

### Requirement: A step's digests are those of what it names

For each `v1.Promoted` and `v1.Reported` event of timber's store, and
each `v1.Published` event that holds a link, `verify` SHALL check that
the digest that the event names is its envelope's digest, that the
envelope holds a claim of timber's form of the event's kind, a
promotion, a report or a link, and that the claim's subject is the
index that the event names. A step where any differs SHALL fail, naming
its event.

#### Scenario: A promotion as signed

- **WHEN** a `v1.Promoted` event holds an envelope, its digest, and the index that its claim is about
- **THEN** the step's digests hold

#### Scenario: A changed envelope

- **WHEN** a `v1.Reported` event's digest is not the digest of the envelope that it holds
- **THEN** the step fails, naming its event and both digests

#### Scenario: A claim of another kind

- **WHEN** a `v1.Reported` event holds the envelope of a promotion, under that envelope's digest
- **THEN** the step fails, naming the claim's kind and its event's

### Requirement: Each event of timber's store is read by the name the store writes it under

`verify` SHALL read each event of timber's store, of its run and held
alone, by the name that the store's own definition gives it, the one
the store writes it under. An event whose name is none of the store's
events that `verify` reads SHALL fail as a step, naming its event and
its name, and SHALL never be passed over. An event of the store that
carries no claim, a policy declared, an act refused, an apply's start, a
channel closed or a signed policy offered, SHALL be no step.

#### Scenario: A signed policy under a name the store writes none under

- **WHEN** timber's store holds an event `v2.PolicySigned`, which the store's schema does not hold
- **THEN** the step fails, naming its event and its name, and the store does not hold

#### Scenario: A carried run

- **WHEN** timber's store holds a `v1.RunCarried` event, whose signature is sluice's and which `verify` does not read
- **THEN** the step fails, naming its event and its name

#### Scenario: An event that carries no claim

- **WHEN** timber's store holds a `v1.ApplyStarted`, `v1.ApplyJobStarted`, `v1.ApplyFinished`, `v1.ApplyTimedOut` or `v1.ApplyRetryRequested` event
- **THEN** it is no step, and the store holds where every other check holds

### Requirement: A promotion's predecessor is held before it

Where a `v1.Promoted` event names a predecessor, `verify` SHALL hold the
link only where a `v1.Promoted` event before it, of the same repository,
component and channel, has that digest. Where the document's events
begin after event 1 and none before it has the digest, the link SHALL be
told as before the held events. Otherwise the step SHALL fail.

#### Scenario: A move after a move

- **WHEN** event 7 promotes `stable` from the promotion of event 4, whose digest it names, on the same repository and component
- **THEN** event 7's link to its predecessor holds

#### Scenario: A predecessor the log does not hold

- **WHEN** a document holds events from 1, and event 7 names a predecessor that no promotion before it has
- **THEN** the step fails, naming event 7 and the digest

#### Scenario: A predecessor before a snapshot

- **WHEN** a document holds events from 5, and event 7 names a predecessor that no promotion from event 5 to event 6 has
- **THEN** event 7's link is told as before the held events, and the step does not fail for it

### Requirement: A step's signature is told by the signer that made it

For each step of timber's store, `verify` SHALL answer which signer that
the trusted root gives made its envelope's signature, and as made and
expired where that signer's identity has expired (81). A step that no
given signer made, or whose signer may not make its claim's kind, SHALL
fail, naming the signers it was checked against.

#### Scenario: A promotion by a given signer

- **WHEN** a promotion's envelope is signed by the host key of the signer `ci`, which the trusted root gives with the kind `promotion`
- **THEN** the step is told as made by `ci`

#### Scenario: A signer that is not given

- **WHEN** a report's envelope is signed by a key of no signer that the trusted root gives
- **THEN** the step fails, naming the signers it was checked against

#### Scenario: A kind beyond the signer's

- **WHEN** a promotion is signed by a signer that the trusted root gives with the kind `report` alone
- **THEN** the step fails, naming the signer and the kind

### Requirement: The steps of another tool's store are told as not checked

`verify` SHALL check the signatures of timber's store alone. For each
other store, it SHALL answer the chain and the heads, and say that the
store's steps are not checked here, never that they hold.

#### Scenario: Boom's store

- **WHEN** an export holds the document of `boom_d1`, whose events carry SSH signatures
- **THEN** `verify` answers its chain and its heads, and says that its steps are not checked here

### Requirement: The trusted root names the head keys and the signers

The trusted root SHALL be a TOML file: `[heads]` with `keys`, each the
Ed25519 public key of a stage that signs tree heads, in base64;
`[signers.<id>]` tables in the form of the policy file's; and
`[sigstore]` in the form of the bindings file's. A file that does not
read, a table besides these, a key that is not 32 bytes, or a signer
that no signer profile reads SHALL be unreadable, naming it, and
nothing SHALL be checked.

#### Scenario: A short key

- **WHEN** the trusted root's `[heads]` gives a key of 31 bytes
- **THEN** `verify` answers unreadable, naming the file and the key, and checks nothing

#### Scenario: No head key

- **WHEN** the trusted root gives no `[heads]` key
- **THEN** every head of the export fails as signed by no given key

#### Scenario: A table of no form

- **WHEN** the trusted root holds a table `[policy]`
- **THEN** `verify` answers unreadable, naming the file and `[policy]`, and checks nothing

#### Scenario: A signer that no profile reads

- **WHEN** the trusted root gives a signer whose listing no signer profile reads
- **THEN** `verify` answers unreadable, naming the listing and its signer, and checks nothing

### Requirement: The check of an export calls no service

`verify` of an export SHALL read only the export's folder and the
trusted root. It SHALL open no store, landing, policy, bindings file,
signer service or network connection, and write nothing.

#### Scenario: A host with nothing bound

- **WHEN** `verify` checks an export on a host with no bindings file, no drive's store and no network
- **THEN** it answers each store of the export, as on a host that has each of them

### Requirement: The export holds only where each check holds

`verify` SHALL answer each store with its chain, each head, each event
held alone and each step, each one holding, unproved or failing with
why. The export SHALL hold only where every check of every store holds,
and no head is unproved.

#### Scenario: Every check holds

- **WHEN** each store's chain, each head and each step of an export hold
- **THEN** the export holds

#### Scenario: One head fails

- **WHEN** one head of one store fails and every other check holds
- **THEN** the export does not hold, and the answer names that store and that head

### Requirement: A signed policy's step holds the digests it names

For each `v1.PolicySigned` event of timber's store, `verify` SHALL check
that the digest the event names is its envelope's digest. It SHALL check
that the envelope holds a claim of timber's form of the kind
`policy_change`, and that the claim's subject is the policy digest the
event names. A step where any of these differs SHALL fail, naming its
event. Its signature SHALL be told as each step's is.

#### Scenario: A signed policy as signed

- **WHEN** a `v1.PolicySigned` event holds an envelope, its digest, and the policy digest that its claim is about
- **THEN** the step's digests hold, and its signature is told by the signers that the trusted root gives

#### Scenario: A signed policy over another policy

- **WHEN** a `v1.PolicySigned` event names a policy digest that is not its claim's subject
- **THEN** the step fails, naming its event and both digests

#### Scenario: A move held as a signed policy

- **WHEN** a `v1.PolicySigned` event holds the envelope of a promotion, under that envelope's digest
- **THEN** the step fails, naming the claim's kind and its event's

### Requirement: A policy's landing holds the digests it names

For each `v1.PolicyLanded` event of timber's store, `verify` SHALL hold the
event's digests as it holds a signed policy's, its claim of the kind
`policy_landing`, and SHALL tell its signature as each step's is
(`a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it`).

#### Scenario: A policy's landing as signed

- **WHEN** a `v1.PolicyLanded` event holds an envelope, its digest, and the policy digest that its claim is about
- **THEN** the step's digests hold, and its signature is told by the signers that the trusted root gives

### Requirement: A trusted root's signer may name installations

A `[signers.<id>]` table of an export's trusted root MAY name
`installations`, read as the policy file's is and never as the signer's
verifier. It SHALL narrow no step of the export, and a list that is empty,
that is on a signer that may not report, or that names any installation
SHALL be read, since a trusted root declares none. An `installations` that
is no list of text SHALL be unreadable naming the table and the key.

#### Scenario: A signers table copied from the policy

- **WHEN** the trusted root gives a signer with `kinds = ["report"]` and `installations = ["control-plane.staging"]`, and the export holds a report of `production` which that signer made
- **THEN** the trusted root is read, and the report's step is judged as with no list

#### Scenario: A list of another form

- **WHEN** the trusted root gives a signer with `installations = "staging"`
- **THEN** `verify` answers unreadable, naming the file, the signer's table and `installations`, and checks nothing

### Requirement: A store's tree and heads are checked by weir's one crate

`verify` SHALL take each event's leaf, the tree's root at each size, each
store's chain, the reading of each signed head and each consistency and
inclusion proof from weir's crate of a store's tree, at the revision that
timber's workspace names. timber SHALL hold no copy of them, and SHALL
give the crate the domain of each head's origin, `boomdrive.dev`.

#### Scenario: The crate's own dependencies

- **WHEN** the dependency check of the crate `timber-verify` reads the crates that it takes itself, for the machine and for `wasm32-unknown-unknown`
- **THEN** it finds `weir-tree` among them, and none of `tlog_tiles`, `signed_note` and `serde_json_canonicalizer`, and it fails, naming the crate, where either differs

#### Scenario: The example exports

- **WHEN** the native build and the WebAssembly module replay each example export
- **THEN** each answer is the example's text, which was written before timber took weir's crate

### Requirement: A step's claim names the repository of its event

A step of timber's store whose claim names a repository SHALL hold only where
that address ends in the owner and name that its event gives, without case. A
step whose claim says that its repository has no address SHALL fail. The
failure SHALL name both.

#### Scenario: A move under another repository's event

- **WHEN** a promotion event of `acme/site` carries a move that names `https://github.com/acme/shop`
- **THEN** the step fails, naming `acme/site` and that address

#### Scenario: A repository that moved

- **WHEN** an export holds moves under `acme/shop` that name its address, and later ones under `acme/store` that name that one's
- **THEN** each step holds

### Requirement: A step without a repository fails

A step whose claim names no repository SHALL fail.

#### Scenario: A link that names none

- **WHEN** a publish of `acme/shop` carries a link that names no repository
- **THEN** its step fails, saying that it names no repository

### Requirement: A document's format is read before its other members

`verify` SHALL read a document's `format` before it judges any other
member, wherever in the document the member stands. It SHALL read a
document whose `format` is `boomdrive-export/1`, and no other. A document
of another format, or of none, SHALL be answered unreadable for its
format alone, naming its file, and each other store SHALL be answered.

#### Scenario: A format that verify reads

- **WHEN** a document's `format` is `boomdrive-export/1` and its other members are of that form
- **THEN** `verify` reads it and answers its store

#### Scenario: A later format with members of its own

- **WHEN** a document's `format` is `boomdrive-export/2`, and it holds a member that `boomdrive-export/1` does not name and lacks `heads`
- **THEN** its answer names `boomdrive-export/2`, and neither the member nor `heads`

#### Scenario: The format as the last member

- **WHEN** a document of `boomdrive-export/2` holds `format` after every other member
- **THEN** its answer is the one it has with `format` first

#### Scenario: A later format beside one that reads

- **WHEN** an export holds `timber_d1.json` of `boomdrive-export/2` and `boom_d1.json` of `boomdrive-export/1`
- **THEN** `verify` answers `timber_d1.json` unreadable and answers `boom_d1`, and the export does not hold

### Requirement: A later format is answered as needing a newer timber

Where a document's `format` is `boomdrive-export/` and a whole number
above the one that `verify` reads, the answer SHALL name that format and
the one that this timber reads, and SHALL say that a newer timber is
needed to read the export.

#### Scenario: The next format

- **WHEN** a document's `format` is `boomdrive-export/2`
- **THEN** the answer names `boomdrive-export/2` and `boomdrive-export/1`, and says to check the export with a newer timber

#### Scenario: A number of many digits

- **WHEN** a document's `format` is `boomdrive-export/100000000000000000000`
- **THEN** the answer names it whole, and says to check the export with a newer timber

### Requirement: A format of no export is answered with what to write

Where a document has no `format`, or one that is not `boomdrive-export/`
and a whole number above 0 with no leading zero, the answer SHALL say so,
naming the value where there is one, and SHALL give the member that a
document holds, `"format": "boomdrive-export/1"`. It SHALL NOT say that a
newer timber is needed.

#### Scenario: No format

- **WHEN** a document holds every member of its form but `format`
- **THEN** the answer says that the document names no format, and gives `"format": "boomdrive-export/1"`

#### Scenario: A format of something else

- **WHEN** a document's `format` is `acme/1`, `boomdrive-export/0`, `boomdrive-export/01` or the number 1
- **THEN** the answer names that value and gives `"format": "boomdrive-export/1"`, and does not name a newer timber
