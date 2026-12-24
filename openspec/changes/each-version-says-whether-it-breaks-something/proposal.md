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

None.

### Modified Capabilities

- `versions-question`: each version of an answer says whether it breaks
  something, as its index does, and the index of each version is named
  among what an answer comes from.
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
- The site's pages `stores`, `surfaces`, `how-it-works` and the one on a
  move to another owner or name.
- Nothing is needed from another repository.
- No new event, no change to an event, to the drive's store or to its
  schema, no new dependency, and no change of the protocol's number.
