# Proposal

## Why

timber is about to sign its claims under types that stay, and to push its
files under its own name. A timber that does not know those forms reads them
as nothing of timber's, so the first computer to write them would stop every
other one. A timber that reads both forms and still writes the form of before
can go to each computer in any order
(`verify-answers-a-claim-signed-under-timbers-old-type@281c2c88971a`,
`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it@fa16ad0b5081`).

## Names

"The form of before" is what timber writes today. "The form that stays" is
the one below. This change reads it, and signs and writes none of it.

What a claim is signed under:

- `https://slsa.dev/provenance/v1`: a provenance, where an artifact came from.
- `https://slsa.dev/verification_summary/v1`: a rebuild, whether a second
  build gave the same digest.
- `https://in-toto.io/attestation/test-result/v0.1`: a test.
- `https://in-toto.io/attestation/link/v0.3`: a publish's link to its landing.
- `https://timber.dev/claim/<kind>/v1`: each kind of timber's own, such as a
  promotion or a report.

What a claim holds:

- `https://timber.dev/publish/v1`: the builder that a provenance names.
- `https://timber.dev/build/output/v1`: the build type of an output's provenance.
- `https://timber.dev/build/notes/v1`: the build type of the notes' provenance.
- `https://timber.dev/rebuild/v1`: what a rebuild was checked against, and the
  member that holds its revision and build.
- `source`: the entry that names the commit that a claim was made for.
- `publish`: the step that a link names.

What a file in a registry or an OCI layout is named by:

- `application/vnd.timber.index.v1`: a version's index.
- `application/vnd.timber.artifact.<ecosystem>.v1`: one artifact of a version.
- `application/vnd.timber.meta.v1+json`: an artifact's config.
- `application/vnd.timber.envelope.v1+json`: a signed claim.
- `application/vnd.timber.cache.v1`: the manifest that names a cache entry's bytes.
- `dev.timber.component`, `dev.timber.ecosystem`, `dev.timber.name`,
  `dev.timber.repository`, `dev.timber.mark`, `dev.timber.previous`,
  `dev.timber.causes`, `dev.timber.private`, `dev.timber.breaking`,
  `dev.timber.subject` and `dev.timber.store-name`: the annotations, each with
  the meaning of its namesake of before.

`put-copy` is a new operation of the store. It holds a copied manifest under
the digest that it already has.

## What Changes

- Each signed claim reads in either form, as the same kind with the same
  facts, and counts alike in every check.
- A time in a claim reads as RFC 3339 text or as whole seconds.
- A reader passes over a member of a signed body that it does not know
  (`a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know@a6f95c918d8f`).
- Each index, artifact, attestation and cache entry reads by either set of
  names, in a registry, in an OCI layout and in the check of a followed channel.
- A copy to another registry or layout keeps the digest of each index and
  each artifact, in either set of names. An attestation is held once,
  whichever name it was pushed under.
- What timber signs and what it pushes stay as they are, byte for byte.

Nothing here is breaking.

Out of scope:

- Signing the form that stays, with the site's page of each type. It waits on
  `timber-signs-each-claim-under-a-type-that-stays`.
- Pushing under the names that stay, with the site's table of them. It waits
  on `timber-pushes-each-file-under-its-own-name`.
- Reading a signed run of sluice as a test. It waits on
  `timber-counts-a-run-signed-as-a-test-result`.
- Boomdrive Cloud's readers, which that repository changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `seam-contracts`: the types that each kind reads under, the layouts of the
  catalogued kinds, a time, a member that a reader does not know, and the
  store's operation put-copy.
- `attestation-verification`: a claim counts alike in either form.
- `move-checks`: how a check tells rendered notes from a built artifact, and
  when a rebuild matched, in either form.
- `publishing`: a repeat publish takes a link and a layout policy of either
  form as made.
- `followed-moves`: a followed channel's records and indexes read in either form.
- `layout-store`: a layout reads both sets of names.
- `registry-store`: a registry's referrers, cache entries and versions are
  found under both sets of names.
- `version-causes`: an index's causes read under both sets of names.
- `store-copy`: a copy keeps the digest of what it copies.

## Impact

- Code: `timber-seams`, `timber-verify` with its WebAssembly module,
  `timber-core`, `timber-fakes`, `timber-conformance` and `timber`.
- `timber-seams` gains the workspace's `jiff`, which `timber-core` and
  `timber-verify` use already.
- A store profile outside this repository has one more operation to implement.
- No policy file, event, JSON answer or site page changes.
