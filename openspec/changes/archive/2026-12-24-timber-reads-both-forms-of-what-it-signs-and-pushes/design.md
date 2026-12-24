# Design

## Context

Two designs are written already, and this one takes the reading half of
each as it stands:

- **Claims**: `timber-signs-each-claim-under-a-type-that-stays` at `2db98219f`.
- **Files**: `timber-pushes-each-file-under-its-own-name` at `3402e2dfe`.

Read each with
`git show <commit>:openspec/changes/<change>/design.md`. Both were written at
`5ed68543a`. The facts below were read at `ed6eeff99`, which holds main's
`1c435fc63`.

| part | follows |
|---|---|
| the types that a kind reads under, and the link | claims, decision 1 |
| a catalogued kind's body, its revision and its build | claims, decision 2 |
| an output's provenance and its carried verdicts | claims, decision 3 |
| rendered notes told from a built artifact | claims, decision 4 |
| a link, a test and a rebuild | claims, decision 5 |
| a time as text or as seconds | claims, decision 6, its reading |
| a member that a reader does not know | claims, decision 7 |
| both forms in a drive's store and in an export | claims, decision 8 |
| who reads, and a repeat publish | claims, decision 9 |
| two sets of names, a manifest read by its own | files, decision 1 |
| the spelling of each name | files, decision 2 |
| a copy that keeps its digest | files, decision 3 |
| how each read finds both | files, decision 4 |
| one envelope held once | files, decision 5 |
| the digests that prove the form of before | files, decision 6 |

Where either says that timber signs or writes the new form, the split below
holds instead.

## Goals / Non-Goals

**Goals:**

- A timber that reads both forms, and whose every signed and pushed byte is
  what it was.
- Code that the writing halves only have to switch: each type, layout and name
  stands here already.

**Non-Goals:**

- A setting that picks a form.

## Decisions

### 1. Signing keeps the form of before

`Claim::payload`, `ClaimKind::predicate_type` and each `claim` function of a
body stay as they are. `catalogue.rs` holds the table of types, and the
constructor and reader of the link, the test and the rebuild; no act of timber
calls a constructor yet.

`Promotion.at`, `Reported.at` and `FetchBody.fetched_at` change only how they
are read. They are written as seconds, in claims and in JSON answers alike, so
no answer changes. `converged_at` is not touched: turning it to UTC is part of
signing.

`Provenance.outcome` stays. It reads as passed from SLSA's layout, which has no
place for it.

### 2. One function seals a claim in either form, for tests

Nothing signs the form that stays, so tests need a maker of it. It stands in
`timber-fakes`, which every crate above `timber-seams` tests with. It takes a
claim as timber makes it and a form, and answers its envelope; for a
provenance it writes SLSA's layout from the body of before. `timber-seams`
cannot use `timber-fakes`, so its own tests read JSON written out in full.

*Not taken:* a public function beside `Claim::payload`, which an act could call
by mistake.

### 3. The names stand in `timber-verify`

The reader of an index moved to `crates/timber-verify/src/index.rs` after the
files design was written, so that the check of a followed channel reads an
index as a store does. `Names` and its two sets, `Names::BEFORE` and
`Names::TIMBER`, stand there whole, and `oci.rs` takes them from there. One
struct keeps the names in one place. `index::read` chooses the set by the
index's artifact type, and refuses an index of any other type, naming it.

`oci::write`, `oci::referrer` and `oci::cache` take the set that they write.
Each caller but `put_copy` gives `Names::BEFORE`.

### 4. Attach and copy

`attach` writes the form of before. It first asks for the referrer of before
and then for the one of the set that stays, and answers held already for
either.

`put_copy` tries both sets, so it is the one place where timber writes a
manifest under the names that stay, and only in bytes that the source already
holds. What a copy keeps is the digest of the index, of each artifact, of their
bytes and of each envelope. The referrer that a registry wraps an envelope in
is written in the form of before: nothing names a referrer by its digest, and
every timber reads that one.

One function, `oci::write_at`, tries the sets for the layout and the registry
alike. It asks the size of each named digest once, so a second set costs no
second `HEAD`. A refusal names the digest under the names of before as the one
that timber would write.

A layout can hold one envelope under both sets, as two referrers. `claims_of`
answers it once there, as in a registry.

The conformance suite's store rig answers a second, empty store of the same
profile, `StoreRig::another`, so a scenario copies between two stores.

### 5. What the newer code adds to the claims design

- **A policy's landing.** `policy_landing` is a kind of timber's own since
  then. It reads under `https://timber.dev/claim/policy_landing/v1` and the
  type of before, and `PolicyLanding` is the sixth body that loses
  `deny_unknown_fields`.
- **A followed channel.** `crates/timber-verify/src/followed/` reads moves,
  policy records, provenances and indexes from bytes it is given. It reads all
  of them through the functions that this change alters, and gets a test over
  both forms.
- **Two layout policies on one index.** `render.rs:782` and `publish.rs:794`
  compare the raw bodies, so one with an added member would differ from its
  equal. Both compare what the bodies say.
- **Where the code is.** `Provenance`, `Reported` and the check stand in
  `timber-verify`, at `provenance.rs`, `reports.rs` and `check.rs`.
- **The policy that a provenance names.** `provenance.rs:103` reads each entry
  `policy` of SLSA's `resolvedDependencies` from a provenance's body, by its
  `sha256`. A provenance in SLSA's layout keeps its whole predicate as its
  body, so that reading finds the entries where it looks for them. An entry
  with no `gitCommit` never names the revision, so `policy` and `source` stand
  beside each other. A provenance of before may name its policy there too, so
  `buildDefinition` alone does not say that a body is SLSA's (decision 6).

### 6. What tells the two forms apart

A form is told by a type's value, or by a member that every body of the form
that stays has and no body of before ever had. It is never told by a member
that is absent, or by one that a signer may add: SLSA and in-toto let a signer
add any.

`Claim::from_envelope` reads the predicate type, so it knows the form of every
claim. A `Claim` does not keep the type, so the four catalogued kinds tell the
layout again from the body:

| kind | the body is the catalogue's where it has | a claim under the catalogue's type that leaves it out |
|---|---|---|
| provenance | `buildDefinition.buildType` | names no revision: `made_for` reads none without a build type, which SLSA requires |
| link | `materials` | names no revision, which only `materials` gives |
| test | `configuration` | names no revision, which only `configuration` gives |
| rebuild | `verificationResult`, or the member `https://timber.dev/rebuild/v1` | names no revision, which only that member gives |

A signer of a foreign claim cannot turn one into the form of before. An added
member is not looked at, and leaving out the one that decides also leaves the
claim with no revision, so it counts for no version. Each reader that counts a
claim first holds its revision to the version's.

The rest is told by a type's value alone, and no signer of a claim writes one:

| what | what decides |
|---|---|
| a kind of timber's own | the predicate type; one body, read alike in both forms |
| a time | whether the value is text or a number |
| an index | its `artifactType`, one of two exact values, which chooses the one set its annotations are read by |
| an artifact | its `artifactType`, and its config's media type has to be of the same set |
| an attestation in a registry | the referrer's `artifactType`, and its layer's media type has to be of the same set |
| a cache entry | its `artifactType` |
| an attestation in a layout | its entry's `mediaType`, which chooses the set its subject is read by |

In a layout's `index.json`, an entry with either set's subject annotation is an
attestation or nothing of timber's. The annotation's presence says that, and
not which form the entry is in. The layout's holder writes the entry; a
claim's signer has no part in it.

*Not taken:* the form kept on `Claim`. Every maker of a claim would have to
give it, for a fact that the body already states.

## What a builder checks again

These hold at `ed6eeff99`. Check each at the head that the build starts from,
and correct this design where one differs. Stop short where a difference
changes a decision.

- `Claim::from_envelope` is the one way in to a claim. No code but
  `verify/src/check.rs:1500` (a rebuild's `matched`), `render.rs:782` and `:790`
  and `publish.rs:794` (the layout policy) takes a claim's `body` apart outside
  the kind's own reader and the tests. A provenance has two readers,
  `Provenance::of` and `policies`, both in `provenance.rs`.
- `check.rs:1712` alone tells rendered from built, by a missing build.
- Six bodies in `claim.rs` refuse a member they do not know: `LinkBody`,
  `LinkLanding`, `FetchBody`, `TestResult`, `PolicyChange`, `PolicyLanding`.
  Those in `events/`, `root.rs`, `cause.rs`, `secrets.rs`, `export.rs`,
  `followed/mod.rs` and `policy/` are no signed claim's body, and keep the
  refusal.
- timber's names are constants in `verify/src/index.rs:21-56` and
  `store/oci.rs:33-59`, and nowhere else outside tests.
- `is_timbers` has three uses, `registry/mod.rs:1477` and `:1550` and
  `layout/index.rs:57`. The referrers request names a type at
  `registry/mod.rs:1670`.
- `copy.rs:116` and `:125` alone put a manifest that was read from a store.
- The JSON answers that print a claim's time are status's and a channel's
  promotion, the promotion that a person is asked to sign, and an
  installation's newest report. None prints a fetch.

## Risks / Trade-offs

- [Code that nothing of timber's calls yet, the constructors] → Tests hold each
  against the layout, and the signing change calls them.
- [A sealing function for tests that differs from what is signed later] → It
  uses the constructors for the link, the test and the rebuild, and the
  provenance is read against JSON written out in full.
- [A registry answers the referrers of every tool] → timber reads each page and
  keeps its own. A subject has few referrers.
- [One more `HEAD` for each new attestation and repository] → as the files
  design takes it.

## Migration Plan

Each computer and timber-action take this version in any order, since nothing
that it writes is new. Going back to an older timber is safe for as long as
nothing writes the forms that stay. The changes that write them wait until
every reader has this version, and each gives its own order.
