# Proposal

## New names

What timber writes in a registry or an OCI layout. `<ecosystem>` is `npm`, `oci`, `file` and so on.

- `application/vnd.timber.index.v1`: the artifact type of a version's index, the list of its artifacts.
- `application/vnd.timber.artifact.<ecosystem>.v1`: the artifact type of one artifact of a version.
- `application/vnd.timber.meta.v1+json`: the media type of an artifact's config, its ecosystem, name and version as JSON.
- `application/vnd.timber.envelope.v1+json`: the type of an attestation, a signed envelope as JSON.
- `application/vnd.timber.cache.v1`: the artifact type of the manifest that names a cache entry's bytes.
- `dev.timber.component`: the annotation that names an index's component.
- `dev.timber.ecosystem`: the annotation that names an artifact's ecosystem in its index.
- `dev.timber.name`: the annotation that names an artifact in its ecosystem.
- `dev.timber.repository`: the annotation that names the repository that published an index, `owner/name`.
- `dev.timber.mark`: the annotation that holds a component's mark, by which a later version finds what caused it.
- `dev.timber.previous`: the annotation that holds the digest of the index of the version before.
- `dev.timber.causes`: the annotation that lists the versions that caused this one.
- `dev.timber.private`: the annotation that lists which marks are a private repository's.
- `dev.timber.breaking`: the annotation that says whether a version breaks something.
- `dev.timber.subject`: the annotation that names, in a layout's `index.json`, the digest an attestation is about.
- `dev.timber.store-name`: the annotation that names what a cache manifest was made for.
- `put-copy`: the store's operation that holds a copied manifest under the digest that it already has.

## Why

Each type and annotation that timber writes today carries the name of
another organization, `application/vnd.agentplot.timber.…` and
`io.github.agentplot.timber.…`, and two of the types name no version. The
accepted decision
`the-tool-is-named-timber-and-its-family-boomdrive@60db57e938cf` gives each
its lasting form. What is pushed can never change, so the names change
before anybody outside our tools pushes or reads them.

## What Changes

- **timber writes the new names alone**: in each manifest, index,
  attestation, cache manifest and layout entry that it makes.
- **What it pushed before still reads as made**
  (`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it@fa16ad0b5081`):
  versions, artifacts, attestations and cache entries, by the names of
  before. Their bytes, digests and tags stay.
- **A copy keeps the digest.** A version pushed under the names of before
  copies to another registry, layout or root in its own bytes, as when a
  repository moves to another owner or name.
- **An attestation is held once**, whichever name it was pushed under.
- **BREAKING** for an older timber: it reads nothing that is pushed under
  the new names. The design gives the order in which each tool moves.

Out of scope:

- The types of timber's signed claims, `https://agentplot.github.io/timber/claim/…`:
  the change `timber-signs-each-claim-under-a-type-that-stays` moves them.
- Pushing anything again that a registry holds.
- The files of other repositories. The design names each with its lines.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layout-store`: the names that a manifest, an index and a layout's entry carry, and the reading of those of before.
- `registry-store`: the names of referrers and cache manifests, and how each listing finds both.
- `version-causes`: the names of the annotations of a version's causes.
- `store-copy`: a copy keeps the names, and so the digest, of what it copies.
- `seam-contracts`: the store's operations gain put-copy.

## Impact

- `crates/timber/src/profiles/store/` (`oci.rs`, the layout, the registry),
  `crates/timber-seams/src/store.rs`, `crates/timber-core/src/copy.rs`,
  their tests, and `site/src/content/docs/guides/integrations/stores.mdx`.
- boomdrive-cloud's registry Worker reads two of the annotations and must
  read both names in production first.
- timber-action's pinned timber is the first writer in CI, and moves last.
- The accepted `the-registry-profile-takes-one-repository-and-a-cache-manifest@03e73882194c`
  spells two of the old types. A new version of it, with the names alone
  changed, waits in Boom.
