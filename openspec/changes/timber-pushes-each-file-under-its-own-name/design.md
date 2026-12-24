# Design

## Context

See proposal.md for why and for each name. Read at `5ed68543a`, which was
`origin/main` on 2026-12-24.

`crates/timber/src/profiles/store/oci.rs:31-89` holds every name as a
constant. The layout profile and the registry profile both write through
it, so one artifact has one digest in each. The build identity, the tags
and the names in the store hold none of these types.

Two facts shape the design:

- **A name is part of the digest.** The same artifact written under the
  new names has another digest. A copy reads a manifest and writes it
  again (`crates/timber-core/src/copy.rs:88-131`), and `same` refuses
  another digest. So with new names alone, no version published so far
  could be copied to another registry, layout or root. `carry.rs:297` is the
  one caller in a command: the first publish after a repository moves to
  another owner or name copies each version.
- **An older timber does not know the new types.** It reads them as another
  tool's bytes. That settles the order of the rollout below.

### Who writes and who reads today

| Repository | Writes | Reads |
|---|---|---|
| timber, every command on a computer | reports, moves, rebuilds and kept public packages; cache entries with `timber push`; versions with `timber publish` | versions, attestations, cache entries |
| timber-action `v1`, which pins timber `v0.24.6` (`action/release.json:2`) | versions and attestations; its `push` action writes cache entries | the same |
| boomdrive-cloud, the registry Worker | nothing of its own | two annotations, for a public file's address |

The other repositories name none of these types. This was searched at each
`origin/main` on this computer, with `vnd.agentplot`,
`io.github.agentplot`, `vnd.timber` and `dev.timber.`:

- **sluice** has no code that reads or writes a cache entry. Its pool runs
  timber's own push, `boomdrivedev/timber-action/push@v1`
  (`.github/workflows/sluice.yml:50`). boom, boomdrive, flume, headwater,
  millpond, timber and weir run the same step.
- **headwater** asks timber's `versions` question and reads file addresses
  of the registry. It opens no manifest.
- **boomdrive** pins timber for each computer (`flake.nix:299`, and the
  node `timber` of `flake.lock`), at `v0.24.4`. Its own
  `io.github.agentplot.boomdrive` and `io.github.agentplot.sluice` are
  names of macOS services, not of a registry.
- **timber's Nix module, its Claude Code plugin and its site's page of an
  export** name none. `site/src/content/docs/guides/integrations/stores.mdx`
  explains three of the annotations, at lines 60, 65 and 178.
- **staging-app and staging-lib**, the test repositories, name none.
- **strategy** has a sketch of code with a type
  `application/vnd.timber.index.v1+json`
  (`commercial/timber-switchboard-coupling.md:647`). Nothing runs it.

## Goals / Non-Goals

**Goals:**

- Each name stands in one place of the code, beside its name of before.
- What is pushed stays as it is: no digest, tag or byte changes.

**Non-Goals:**

- A setting that chooses the names, or a timber that writes both.
- A second version of any form. A type with another version is read as
  another tool's, as each unknown type is.

## Decisions

### 1. Two sets of names, and a manifest is read by its own

`oci.rs` holds a struct `Names`, one field for each name, and two constants
of it: the new set, which every write uses, and the set of before. The set
of a manifest is that of its own type: the artifact type of an index or an
artifact, the type of a referrer, the media type of a layout's attestation
entry. An artifact's config must have the media type of the same set. The
annotations are then looked up in that set alone, and a refusal names the
annotation of that set.

- Not taken: each annotation looked up under one name and then the other.
  An index with some of each would read, though no timber wrote it.
- Not taken: only the new names. The rule
  `timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`
  has timber read what it pushed.
  `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`
  is about the versions of an event or a format; the accepted
  `the-tool-is-named-timber-and-its-family-boomdrive` settles this case by
  name.

### 2. `+json` stands on the media types of JSON blobs alone

An artifact's config and an envelope are JSON blobs, so their media types
end in `+json`. The index's, the artifact's and the cache manifest's are
artifact types: they say what a manifest stands for, and its own media type,
OCI's, already says that it is JSON. The envelope's one name serves as both,
as today. No type takes a parameter
(`no-media-type-the-registry-profile-writes-carries-a-parameter`).

The ecosystem stands inside the artifact type, before `.v1`. timber never
reads the ecosystem from the type, so an ecosystem that holds a dot does no
harm.

### 3. Copying writes the form whose digest is asked

The store seam gains `put_copy(manifest, digest)`. The layout and the
registry write the manifest under each set of names in turn, in memory,
and hold the one whose digest is the one asked. Where neither has it, the
answer is refused with `Why::OtherBytes`, naming both digests, before
anything is written. `copy.rs` uses it for each artifact and the index.
The carry of a repository to another owner or name goes through it. The
registry's own copies between its repositories (`hold`, `carry`) take the
bytes as they are, and need nothing.

It is a method that each store must have, with no default. A store that
wraps another and forgets to pass it on would write the new form and fail
only on a version of before. The compiler finds each one.

- Not taken: the names kept in `IndexMeta` and `ArtifactMeta`. The config's
  bytes are `ArtifactMeta`'s JSON, and a repeat publish compares two of
  them, so a field there would reach far beyond the store.
- Not taken: a store that hands out raw manifests. The seam's `read`
  answers bytes or a manifest, and each caller would have to choose.

### 4. How each read finds both

- **The versions of a name** are tags in a registry and names in a layout.
  Neither holds a type, so the list holds both as it is.
- **A read by digest** asks whether the type is timber's, in three places:
  `registry/mod.rs:1477` and `:1550`, and `layout/index.rs:57`. One function,
  `is_timbers`, answers yes for both sets.
- **The repositories that hold an index** come from its annotations
  (`holders_of_index`), read by the index's own set.
- **Attestations in a registry**: today the request names the type,
  `referrers/<digest>?artifactType=…` (`registry/mod.rs:1669`), and a
  registry may answer that type alone. Boomdrive Cloud's does
  (`workers/registry/src/drive-registry.ts:678-680`). The request names no
  type now, and timber picks its own from the answer, as it already does.
  That is one request for both sets. A tag's list holds every type already.
- **Attestations in a layout** are entries with a subject annotation, read
  by the set of the entry's media type.
- **Cache entries** go through `oci::cached`, which resolve, the listing
  and the removal share. It knows both types. The moment is under OCI's own
  annotation, which does not change.
- **The index of the version before** is an annotation that `oci::named`
  reads by the manifest's set.

### 5. One envelope is held once

An envelope has its own digest, but its referrer has another under each set
of names. So before attach pushes, it asks for the new referrer and then
for that of before, by digest. Where either is held it answers held
already, and lists that one in the referrers tag where a registry needs it.
This costs one `HEAD` for each new attestation and repository. claims-of
gives each envelope once, by the digest of its layer, for the case where an
older and a newer timber both push one.

### 6. The proof that the form of before is right

Two tests hold digests that a published timber wrote: `PUT_BEFORE` in
`oci.rs`, and the one in
`an_index_naming_neither_keeps_the_digest_it_had_before_indexes_named_them`
in `layout/mod.rs`. Both stay, asked of the set of before. Each also gets
the digest of the new form. `oci/published_reader.rs` never changes in what
it copies; its test writes under the set of before, which is what the reader
of `v0.28.0` meets.

## Migration Plan

### The order

1. **The cloud reads both, in production.** Nothing depends on step 2.
2. **timber's version with this change is published.** timber's own workflow
   runs `timber-action@v1`, which holds the older timber, so this version's
   index has the names of before and every computer can install it.
3. **Each computer takes that version**, in one Boomdrive set. This comes
   before step 4 without exception. Every computer is checked with
   `timber --version`.
4. **timber-action pins that version, and `v1` moves to it.** From then on
   CI pushes the new names. It is the last step.

Registries need no step.

### What stops where the order is not kept

- **An older timber and a new version**: it answers that the digest holds
  no index, and applies, follows and installs nothing. It heals when that
  computer takes the version.
- **An older timber and a new cache entry**: this one does harm. The older
  timber takes the cache manifest for the bytes, and `timber sync` writes
  that JSON into moon's outputs as the archive of the build
  (`projection/moon_cache/mod.rs`, `fill`). moon then holds a broken
  archive until a person deletes the file. This is why step 4 waits for
  every computer.
- **An older timber and a new attestation**: it does not see it, so a check
  that needs it refuses.
- **The registry Worker and a new version**: the address of a public file
  answers 404.

### While the computers move, in step 3

An updated computer writes the new names at once. Its reports and moves
reach the others through the drive's store, not the registry, so nothing
waits. Until the last computer is done, no person runs `timber push`,
`timber publish`, `timber rebuild`, or an install that keeps a public
package for the first time, on an updated computer.

One landing cannot close this gap. Two would: a first version of timber
that reads both names and writes those of before, and a second that writes
the new. The planner can split the change there: every task but the writing
side of 1.1 and 2.2 goes into the first. The recommendation is one landing,
since a person starts each of those four acts and there are few computers.

### Going back

After step 4, a computer or an action that goes back to an older timber
cannot read what was pushed since. So step 4 goes back only to a timber
with this change.

### Each other repository's own file

None is changed here.

- **boomdrive-cloud**, step 1:
  - `workers/registry/src/version-files.ts:24` and `:27`: the two
    annotations become `dev.timber.ecosystem` and `dev.timber.name`, each
    with its name of before beside it. `:82-85`, the filter in
    `fileEntryOf`, matches an entry by one set or the other.
  - `openspec/specs/public-files/spec.md:48`: the same two names.
  - `workers/registry/test/versions.ts:21`, `:23`, `:24`, `:75`, `:76` and
    `:81`: the forms its tests push, one of each set.
  - Its `artifact_type` column and the referrers filter take any type, and
    no count and no cleaning asks for one of timber's.
- **boomdrive**, step 3: `flake.nix:299` and the node `timber` of
  `flake.lock` name the new version.
- **timber-action**, step 4: `action/release.json:2-6`, the tag and the
  three digests. The workflows of the other repositories name `@v1` and do
  not change.

## What a builder checks again

The code can move before the build. Check each of these at the head that
the build starts from, and correct this design where one differs:

- the constants, and that no name was added since:
  `grep -rnE 'vnd\.agentplot|io\.github\.agentplot' crates site openspec/specs`;
- the three uses of `is_timbers`, the referrers request and `oci::cached`'s
  callers (decision 4);
- that `copy.rs` still reads and writes a manifest again (decision 3), and
  who else calls `put_artifact` with a manifest that it read;
- that a repeat publish keeps the held index and puts no artifact again
  (`publish.rs`, `again`), so a version of before stays at its digest;
- that `status` and a move read reports and chains from the drive's store
  (`apply.rs`, `promotion.rs`, `kept`);
- timber-action's pinned version, and boomdrive's;
- whether `timber-signs-each-claim-under-a-type-that-stays` landed: the
  annotation `in-toto.io/predicate-type` holds the claim's type, which this
  change leaves alone;
- that the new version of
  `the-registry-profile-takes-one-repository-and-a-cache-manifest`,
  `1555793adfd0`, is accepted. Until then the accepted `03e73882194c` spells
  the two old types, and the later accepted
  `the-tool-is-named-timber-and-its-family-boomdrive@60db57e938cf` gives the
  new ones.

The harm to moon's cache was read in the code and not run.

## Risks / Trade-offs

- [A registry answers the referrers of every tool] → timber reads each page
  and keeps its own. A subject has few referrers.
- [An index with an annotation that timber does not read cannot be copied]
  → as today. The refusal now comes before anything of that index is
  written.
- [The names of before stay in the code] → in one constant, for as long as a
  registry holds a version pushed under them.
