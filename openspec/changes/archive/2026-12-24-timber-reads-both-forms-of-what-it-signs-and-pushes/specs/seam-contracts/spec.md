# Spec Delta

## ADDED Requirements

### Requirement: Each kind of claim reads under the type that stays

A claim SHALL read as a provenance under
`https://slsa.dev/provenance/v1`, a rebuild under
`https://slsa.dev/verification_summary/v1`, a test under
`https://in-toto.io/attestation/test-result/v0.1`, a link under
`https://in-toto.io/attestation/link/v0.3`, and every other kind but
acceptance under `https://timber.dev/claim/<kind>/v1`
(`every-claim-takes-the-catalogued-kind-for-what-it-says`).

#### Scenario: A catalogued kind and one of timber's own

- **WHEN** a statement under `https://slsa.dev/provenance/v1` and one under `https://timber.dev/claim/promotion/v1` are read
- **THEN** the first is a provenance and the second a promotion

#### Scenario: A type that timber never signs

- **WHEN** a statement names `https://timber.dev/claim/provenance/v1` or `https://timber.dev/claim/acceptance/v1`
- **THEN** it reads as no claim of timber's

### Requirement: A claim in the form of before reads as the kind its type names

A claim under `https://agentplot.github.io/timber/claim/<kind>/v1` SHALL
read as a claim of that kind, for every kind, with the revision, the
build identity and the facts it was signed with
(`verify-answers-a-claim-signed-under-timbers-old-type`).

#### Scenario: Each kind signed before

- **WHEN** an envelope of each kind, as timber signed it before, is read
- **THEN** each answers its kind, its revision, its build identity and the facts of its body

#### Scenario: A chain of both forms

- **WHEN** a promotion under `https://timber.dev/claim/promotion/v1` names as its predecessor the digest of a promotion signed before
- **THEN** the chain reads whole, and its head is the newer one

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

### Requirement: A provenance's build type tells SLSA's layout

A provenance SHALL read in SLSA's layout where its `buildDefinition`
names a `buildType`, and in the form of before otherwise, whatever other
member it holds. A provenance under `https://slsa.dev/provenance/v1` that
names no build type SHALL read as naming no revision, and count for no
version (13).

#### Scenario: A member of the form of before added

- **WHEN** a member `output` or `notes` is added at the top of a provenance in SLSA's layout, an output's of timber's or another builder's
- **THEN** it reads as it did without the member

#### Scenario: A policy named in the form of before

- **WHEN** a provenance in the form of before names its policy in `buildDefinition.resolvedDependencies`
- **THEN** it reads in the form of before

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

A rebuild in SLSA's layout SHALL read as one that matched only where its
`verificationResult` is `PASSED` and its `policy.uri` is
`https://timber.dev/rebuild/v1`. A rebuild in the form of before SHALL
read as one that matched where it says so.

#### Scenario: A rebuild that matched, in each form

- **WHEN** a rebuild that matched is read in SLSA's layout and in the form of before
- **THEN** each names its artifact, revision and build identity, and matched

#### Scenario: A summary of another policy

- **WHEN** a verification summary says `PASSED` of the policy `https://example.com/policy`
- **THEN** it is no rebuild that matched

### Requirement: A time in a claim reads as text or as seconds

A promotion's and a report's `at` and a fetch's `fetched_at` SHALL read
as the same moment from RFC 3339 text, in any zone, and from whole seconds
since the Unix epoch
(`a-recorded-time-is-rfc-3339-in-a-field-named-at`). A body whose time is
neither SHALL read as no body of its kind.

#### Scenario: One moment in both forms

- **WHEN** one promotion's `at` is `2025-12-24T01:58:00Z`, another's `2025-12-24T03:58:00+02:00` and a third's the number 1766541480
- **THEN** all three read as the same moment

#### Scenario: Text that is no time

- **WHEN** a promotion's `at` is `yesterday`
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
- **THEN** the store has put-bytes, put-artifact, put-copy, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report, left and restore; the landing has landed and verdicts-of; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept and declarations; a projection has pack, render, serve, pinned, requires, satisfying and fetch; a target has desired, current, apply and report; the drive store has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile

### Requirement: A test's body names its suite, its installation and its result

A test claim's body SHALL be one type defined with the claims, read back
the same: `result`, `PASSED`, `WARNED` or `FAILED` in in-toto's Test
Result words, `suite`, and `installation`, the last two none where it
names none. in-toto's own layout, which names both beside `source`, SHALL
read as that type. A test SHALL be passed only where its result is
`PASSED`, and a body of neither form SHALL read as no test's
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
