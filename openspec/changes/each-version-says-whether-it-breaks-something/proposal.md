# Proposal

## Why

While a component's major version is 0, a breaking change bumps its minor
version, as a feature does, so the number alone does not say that a
version breaks something. timber knows it when it chooses the number, and
throws it away. The accepted decision
`a-version-that-timber-calls-breaking-is-offered-as-a-major-one@e65fc1c1e75a`
has timber write it into the version's index and answer it for each
version, so that a tool that moves pins can treat such a version as a
major one.

## What Changes

- **The index says it.** A publish writes into each new version's index
  whether one of the version's commits holds a breaking change, yes or no,
  by the one reading of the commits that also chooses the number. It
  stands under the publish's signature, as the rest of the index does.
- **The answer gives it.** timber's answer to the `versions` question
  gives the word for each version: yes, no, or that the index says
  nothing. An index published before this says nothing, and timber never
  gives that as a no. Where the index cannot be read, the answer says so,
  and never calls it "says nothing".
- **Nothing old breaks.** An index that says nothing keeps its bytes and
  its digest. A published timber reads an index with the new word as one
  without it. The `versions` answer only gains a field, in protocol 8.

Out of scope:

- **What caused a version** in the same answer: its causes, its mark, the
  index before it and the store it is in. It waits on
  `timber-answers-what-caused-each-version`, for which this change leaves
  room and of which it builds nothing.
- **What a version that breaks something does to a pin.** headwater reads
  the word, by its `headwater-takes-a-breaking-version-as-a-major-one`.
- **The line that says what broke.** It is in the version's notes, which
  the answer gives already.
- **A word for a version published before this.** No index is written
  again.
- **`timber status`, `timber publish` and the console.** They show what
  they show today.
- **A break that no commit names.** No reading of the commits finds it.

## Capabilities

### New Capabilities

- `versions-question`: gains whether each version breaks something. The
  spec is on its way to main with `bolt/timber-says-what-caused-each-version`
  and is not in this tree yet, so here it counts as new. The delta adds
  requirements alone, which archive into the spec that the bolt brings.

### Modified Capabilities

- `publishing`: a new version's index says whether the version breaks
  something, and a repeat publish leaves it as it is.
- `layout-store`: an index holds that word in its bytes, and a word that a
  reader does not know refuses nothing.
- `store-copy`: a copied index keeps the word and its digest.

## Impact

- `crates/timber-core`: `version.rs`, `publish.rs` and `versions.rs`.
- `crates/timber-seams`: `artifact.rs`, the index's metadata.
- `crates/timber`: `profiles/store/oci.rs`, `commands/serve/versions.rs`
  and `commands/serve/drive_store.rs`.
- The site's pages `stores`, `surfaces` and `how-it-works`.
- **The build waits** until this branch holds the `versions` question, of
  `bolt/timber-says-what-caused-each-version`, read at `43a02c014`.
  Nothing is needed from another repository.
- No new event, no change to an event, to the drive's store or to its
  schema, no new dependency, and no change of the protocol's number.
