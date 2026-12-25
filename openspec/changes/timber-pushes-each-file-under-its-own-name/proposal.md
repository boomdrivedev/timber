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

## Why

Each type and annotation that timber writes today carries the name of
another organization, `application/vnd.agentplot.timber.…` and
`io.github.agentplot.timber.…`, and two of the types name no version. The
accepted decision
`the-tool-is-named-timber-and-its-family-boomdrive@60db57e938cf` gives each
its lasting form. What is pushed can never change, so the names change
before anybody outside our tools pushes or reads them. Every timber from
`v0.36.0` reads both sets of names, so the writing can move now.

## What Changes

- **timber writes the new names alone**: in each manifest, index,
  attestation, cache manifest and layout entry that it makes.
- **What was pushed before still reads as made**, and its bytes, digests and
  tags stay
  (`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it@fa16ad0b5081`).
  Tests hold it over the bytes that a timber of before this change wrote.
- **The site's page of stores** has a table of each name.
- **BREAKING** for a timber older than `v0.36.0`: it reads nothing that is
  pushed under the new names. The design gives the order in which each tool
  moves.

Out of scope:

- The types of timber's signed claims, `https://agentplot.github.io/timber/claim/…`:
  the change `timber-signs-each-claim-under-a-type-that-stays` moves them.
- Pushing anything again that a registry holds.
- The files of other repositories. The design names each with its lines.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layout-store`: the names that a manifest, an index and a layout's entry carry.
- `registry-store`: the name that a cache manifest carries.
- `version-causes`: the names of the annotations of a version's causes.

## Impact

- `crates/timber-command/src/profiles/store/` (`oci.rs`, the layout, the
  registry), `crates/timber-verify/src/index.rs`, their tests, and
  `site/src/content/docs/guides/integrations/stores.mdx`.
- boomdrive-cloud's registry Worker reads two of the annotations, and reads
  both names since `e188a0697`. That version must be in production first.
- timber-action's version 2 pins the first timber that writes the new names
  in CI. Its `v1` takes no timber of `0.25.0` or later, and stays as it is.
- Each repository's `timber.yml`, and the push step of its `sluice.yml`, name
  `@v2` last: after every computer of the drive runs `v0.36.0` or later and
  the cloud that reads both names is in production.
