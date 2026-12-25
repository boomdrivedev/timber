# Design

## Context

See proposal.md for why and for each name. Read at `84d49ec5f`, which was
`origin/main` on 2026-12-25.

`crates/timber-verify/src/index.rs` holds every name in the struct `Names`,
in two sets, `Names::BEFORE` and `Names::TIMBER`. The layout profile and the
registry profile both write through
`crates/timber-command/src/profiles/store/oci.rs`, so one artifact has one
digest in each. Both read each manifest by the set of its own type, and both
copy a manifest at the digest that it has, with `put_copy`. The build
identity, the tags and the names in the store hold none of these types.

Two facts shape the design:

- **A name is part of the digest.** The same artifact written under the
  new names has another digest.
- **A timber older than `v0.36.0` does not know the new types.** It reads them
  as another tool's bytes. That settles the order of the rollout below.

### Who writes and who reads today

| Repository | Writes | Reads |
|---|---|---|
| timber, every command on a computer | reports, moves, rebuilds and kept public packages; cache entries with `timber push`; versions with `timber publish` | versions, attestations, cache entries |
| timber-action `v1`, which pins timber `v0.24.6` (`action/release.json:2`) and takes no timber of `0.25.0` or later | versions and attestations; its `push` action writes cache entries | the same |
| boomdrive-cloud, the registry Worker | nothing of its own | two annotations of either set, for a public file's address |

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

- Every write uses the set `Names::TIMBER`.
- What is pushed stays as it is: no digest, tag or byte changes.

**Non-Goals:**

- A setting that chooses the names, or a timber that writes both.
- A second version of any form. A type with another version is read as
  another tool's, as each unknown type is.

## Decisions

### 1. Each write names the set `Names::TIMBER`

The writers are five: `put_artifact` and `attach` in the layout, and
`put_artifact`, `attach` and the cache manifest in the registry. Each gives
`Names::TIMBER`. `Names::ALL` lists that set first, as the one that timber
writes, and `oci::write_at` tries it first, so a refusal of `put_copy` names
the digest under it as the one that timber would write.

### 2. `+json` stands on the media types of JSON blobs alone

An artifact's config and an envelope are JSON blobs, so their media types
end in `+json`. The index's, the artifact's and the cache manifest's are
artifact types: they say what a manifest stands for, and its own media type,
OCI's, already says that it is JSON. The envelope's one name serves as both,
as before. No type takes a parameter
(`no-media-type-the-registry-profile-writes-carries-a-parameter`).

### 3. One envelope is held once

An envelope has its own digest, but its referrer has another under each set
of names. `attach` asks for the referrer under the names that it writes and
then for the one of before, by digest, and answers held already for either.

An index of before takes a new attestation under the new names, as any
subject does. The referrers of one subject can be of both sets.

### 4. The proof that what was pushed before reads as made

`crates/timber-command/tests/pushed_before/` holds the bytes that the timber
of `84d49ec5f` writes for one version with a report on its index, and for one
cache entry: one file for a layout and one for a registry. They were written
before the code changed, and they never change. Each file holds every blob as
text, so no formatter of the tree touches a byte that a digest is of. The
tests load them and ask the store what a computer asks: the version by its
name, its artifact and bytes, the report, and the cache entry with its moment.

`PUT_BEFORE` in `oci.rs`, and the digest in
`an_index_naming_neither_keeps_the_digest_it_had_before_indexes_named_them`
in `layout/mod.rs`, stay and are asked of the set of before.
`oci/published_reader.rs` never changes in what it copies: the reader of
`v0.28.0` reads the set of before alone.

### 5. The cloud reads what this build writes

`workers/registry/test/version-files.vector.ts` of boomdrive-cloud holds one
version in each set as fixed text. A person or an agent runs that
repository's reader over an index and an artifact's manifest that this build
wrote, in a temporary folder. No task of moon can run it, since its code is
another repository's.

### 6. Two checks are run by hand

The merge gate runs neither of these. Both were run on 2026-12-25:

- **Two real registries**, zot and the reference distribution, at
  `c43872cf6`: `moon run command:test-files -- --features tools --test
  end_to_end registry_store::` passed 8 of 8 tests.
  `named_as_timber_writes_in_a_real_registry` among them holds what the
  store pushes to each to the new types.
- **The cloud's reader**, of boomdrive-cloud's main at `14df96a7d`, over what
  this build wrote before its code was committed. `fileEntryOf` found the
  file in the index and `oneLayerOf` its one layer, whose bytes were the
  file's. Each type, field and annotation was the same as the lasting form's
  in `version-files.vector.ts`. That reader opens no cache entry: the
  entry's bytes were read back from the layout, and its manifest in the
  stub registry had the type `application/vnd.timber.cache.v1`.

## Migration Plan

### The order

1. **The cloud reads both, in production.**
2. **Each computer of a drive runs a timber that reads both**, `v0.36.0` or
   later. This comes before step 5 without exception. Every computer is
   checked with `timber --version`.
3. **timber's version with this change is published.** timber's own workflow
   runs `timber-action@v1`, which holds the older timber, so this version's
   index has the names of before. Each computer takes it, in any order.
4. **timber-action's version 2 pins that version.** `v1` stays at its older
   timber, since it takes none of `0.25.0` or later. No workflow changes with
   this step.
5. **Each repository's workflows name `@v2`**: `timber.yml` in its one step,
   and `sluice.yml` in its push step. This comes after steps 1 and 2 without
   exception. From then on that repository's CI pushes the new names. It is
   the last step.

Registries need no step.

### What stops where the order is not kept

- **An older timber and a new version**: it answers that the digest holds
  no index, and applies, follows and installs nothing. It heals when that
  computer takes the version.
- **An older timber and a new cache entry**: this one does harm. The older
  timber takes the cache manifest for the bytes, and `timber sync` writes
  that JSON into moon's outputs as the archive of the build
  (`projection/moon_cache/mod.rs`, `fill`). moon then holds a broken
  archive until a person deletes the file. This is why step 5 waits for
  every computer.
- **An older timber and a new attestation**: it does not see it, so a check
  that needs it refuses.
- **The registry Worker and a new version**: the address of a public file
  answers 404.

### Going back

A computer or an action goes back only to a timber that reads both,
`v0.36.0` or later. An older one cannot read what was pushed since.

A publish that stopped after it named an artifact and before it named its
version is finished by a timber that writes the same names. Under the other
names its index has another digest, and the publish is refused, naming the
artifact's name and both digests. Nothing is lost by it:

- **The same version is refused each time** that a timber writing the other
  names is asked for it, and no name is made or moved.
- **Its landing's own run, run again, finishes it.** That run has the
  workflow of its own commit, so it runs the action's major that it ran
  before, whose timber writes the same names. Before the switch of step 5,
  the older timber finishes it so.
- **The component's next change is published after it.** That landing has a
  version and an artifact's name of its own, so it publishes under the new
  names: `lib-v0.2.1` after a stopped `lib-v0.2.0`. No person's act is needed
  (`a-stopped-publish-is-finished-by-its-own-run-or-passed-by-the-next-version`).
- **The other components publish all the while.** So no repository's
  publishes stay stopped.

### Each other repository's own file

None is changed here.

- **boomdrive-cloud**, step 1: its main reads both since `e188a0697`
  (`packages/store-tables/src/timber-names.ts`).
- **boomdrive**, steps 2 and 3: the input `timber` of `flake.nix` and the node `timber` of
  `flake.lock` name the new version.
- **timber-action**, step 4: `action/release.json:2-6`, the tag and the
  three digests, in its version 2.
- **Each repository with a workflow of timber's**, step 5: the line of
  `timber.yml` that names `boomdrivedev/timber-action@v1`, and the line of
  `sluice.yml` that names `boomdrivedev/timber-action/push@v1`, where it has
  one, name `@v2`.

## What a builder checks again

The code can move before the build. Each of these holds at `84d49ec5f`:

- every name stands in `crates/timber-verify/src/index.rs`, in two sets, and
  none was added since:
  `grep -rnE 'vnd\.agentplot|io\.github\.agentplot' crates site openspec/specs`
  finds, outside it, tests, the published reader's copy, the specs that this
  change modifies and the site's page;
- `is_timbers` has three uses, `registry/mod.rs:1477` and `:1554` and
  `layout/index.rs:64`, and it, the referrers request, which names no type,
  and `oci::cached` read both sets;
- `copy.rs:116` and `:125` alone put a manifest that was read from a store,
  through `put_copy`;
- a repeat publish keeps the held index and puts no artifact again
  (`publish.rs`, `again`), so a version of before stays at its digest;
- `status` and a move read reports and chains from the drive's store;
- timber-action's `v1` pins `v0.24.6`, and boomdrive's main pins `v0.24.4`;
- `timber-signs-each-claim-under-a-type-that-stays` has not landed: the
  annotation `in-toto.io/predicate-type` holds the claim's type, which this
  change leaves alone;
- the claim `the-registry-profile-takes-one-repository-and-a-cache-manifest`
  is accepted at `1555793adfd0`, with the new types.

The harm to moon's cache was read in the code and not run.

## Risks / Trade-offs

- [The names of before stay in the code] → in one constant, for as long as a
  registry holds a version pushed under them.
