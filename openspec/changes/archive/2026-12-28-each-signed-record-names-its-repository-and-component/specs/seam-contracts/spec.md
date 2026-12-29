# Spec Delta

## MODIFIED Requirements

### Requirement: Each kind of claim reads under the type that stays

A claim SHALL read as a provenance under
`https://slsa.dev/provenance/v1`, a rebuild under
`https://slsa.dev/verification_summary/v1`, a test under
`https://in-toto.io/attestation/test-result/v0.1`, a link under
`https://in-toto.io/attestation/link/v0.3`, and every other kind but
acceptance under `https://timber.dev/claim/<kind>/v1`, or `/v2` with its
repository named
(`every-claim-takes-the-catalogued-kind-for-what-it-says`).

#### Scenario: A catalogued kind and one of timber's own

- **WHEN** a statement under `https://slsa.dev/provenance/v1` and one under `https://timber.dev/claim/promotion/v1` are read
- **THEN** the first is a provenance and the second a promotion

#### Scenario: A type that timber never signs

- **WHEN** a statement names `https://timber.dev/claim/provenance/v1` or `https://timber.dev/claim/acceptance/v1`
- **THEN** it reads as no claim of timber's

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
- **THEN** it is a claim of the kind `fetch` about that artifact, of the type `https://timber.dev/claim/fetch/v2`, naming no revision and no build identity, and its body is as made

### Requirement: The promotion claim's body

A promotion claim's body SHALL be one type defined with the drive store,
readable by a program and read back the same (57): the channel, the
component, the version and index it moves to and from or none, the
predecessor's digest or none, who asked but for a person's move, whose
member its signature names, the asker's kind, the policy's revision and
the claims that satisfied it, and when, in RFC 3339 text in UTC
(33, 39, 105).

#### Scenario: A promotion's body read back

- **WHEN** a promotion claim is made with a body and its envelope is read back
- **THEN** the body read is the body made, value for value, and an acceptance claim's envelope reads as no promotion

#### Scenario: A person's move names no asker

- **WHEN** a promotion's body names the asker's kind `person` and no one who asked, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming no one who asked

#### Scenario: A body that names who asked, written before

- **WHEN** a promotion's body made before this change names `desk` as who asked and the asker's kind `person`
- **THEN** it reads naming `desk`, and written again it still names `desk`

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

### Requirement: A signature carries the material its profile verifies it by

A signature SHALL carry, beside its signer, its key id and its bytes,
the material its signer profile verifies it by where the policy's
listing alone does not hold it: for a workflow identity's signature,
its certificate and the log's entry, in the form Sigstore's bundle
writes them. The core SHALL read none of it. A signature that carries
none SHALL be written with no word of it (10, 142).

#### Scenario: A workflow identity's signature read back

- **WHEN** an envelope whose signature carries a certificate and a log entry is written in its machine-readable form and read back
- **THEN** it is the same envelope, its signature carrying the same certificate and log entry

#### Scenario: A host key's signature written as before

- **WHEN** an envelope whose signature carries no material is written in its machine-readable form
- **THEN** its signature has no member `material`

## ADDED Requirements

### Requirement: An envelope is written in DSSE's own form

timber SHALL write each envelope as DSSE's JSON: `payload` in base64,
`payloadType`, and `signatures`, each with its `sig` in base64 and its
`keyid` where it has one. `signer`, and `material` where the signature
carries any, SHALL stand beside them. What the signature covers SHALL be
DSSE's pre-authentication encoding of the type and the payload, in either
form. timber SHALL read the form of before too, wherever it reads an
envelope, and SHALL pass over a member that it does not know.

#### Scenario: Another library opens a claim

- **WHEN** a public library of DSSE reads the bytes of a claim that a host's key signed, as a store holds them
- **THEN** it answers the claim's payload, its type and the key's fingerprint, and the key's signature verifies over the encoding that the library makes

#### Scenario: An envelope of before

- **WHEN** an envelope whose payload is a list of numbers and whose type is `payload_type` is read
- **THEN** it holds the same claim and signature as its like in DSSE's form

### Requirement: An envelope keeps the bytes it was written in

An envelope's digest SHALL be of its own bytes, in the form it was
written in. timber SHALL hold, copy, carry, export and answer those
bytes, and SHALL never write an envelope again to compute its digest. A
claim that names another by its envelope SHALL name it by that digest.

#### Scenario: A chain of both forms

- **WHEN** a channel moved twice by a timber of before is moved twice more by this one
- **THEN** its chain counts as four moves, the first new one names the last old one by the digest of its bytes, and the old ones keep theirs

#### Scenario: Bytes that timber would write otherwise

- **WHEN** an envelope whose JSON has spaces, or a member that timber does not know, is read and written out
- **THEN** its bytes and its digest are those that were read

### Requirement: Each kind of claim is signed under the type that stays

timber SHALL sign each claim, and write each statement that a member
signs, under the type of its kind that stays: the catalogue's for a
provenance, a rebuild, a test and a link, and
`https://timber.dev/claim/<kind>/v2` for every other kind. It SHALL sign
no claim under its type of before
(`every-claim-takes-the-catalogued-kind-for-what-it-says`).

#### Scenario: A catalogued kind and one of timber's own

- **WHEN** a provenance and a promotion are signed
- **THEN** their statements name `https://slsa.dev/provenance/v1` and `https://timber.dev/claim/promotion/v2`

#### Scenario: A chain signed before goes on

- **WHEN** a channel whose chain holds a promotion signed before is moved
- **THEN** the new promotion names `https://timber.dev/claim/promotion/v2` and that one's digest as its predecessor, and both moves count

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

### Requirement: The drive store answers what it took before the names

The drive store SHALL answer, for a repository, each address that a link or
a move which it holds names, with the root that holds it; for each kind that
it holds, the claims that it took before the first of that kind that names
its repository or says that it has none; and the versions whose publish, or
a move to which, it took so. The order SHALL be the one that it recorded
them in.

#### Scenario: A store with claims of both sorts

- **WHEN** the store took two publishes whose links name no repository, then one that names `https://github.com/acme/shop`, then one that names none
- **THEN** it answers that address and the first two versions, and not the last

#### Scenario: A store with none that names one

- **WHEN** no move that the store holds names a repository
- **THEN** it answers every move that it holds, and no address

#### Scenario: Another repository of the drive

- **WHEN** it is asked for `acme/site`, and the drive holds records of `acme/shop` too
- **THEN** it answers from the records of `acme/site` alone
