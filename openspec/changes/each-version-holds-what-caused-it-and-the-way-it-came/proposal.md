# Proposal

## Why

A new version of one component starts a bump of each repository that uses
it, and that bump can make a version too. Two repositories that use each
other then bump each other without end, and neither can see the circle
where it goes through a repository or a drive that it does not read.
`each-version-carries-the-path-of-what-caused-it@14fb1618885e` has each
version say what caused it and the way that cause came, so a reader stops
where a change began. Nothing in a version says so today.

## What Changes

- **A component has a mark.** At a component's first publish timber makes
  an opaque id for it and records it in the repository's shared history,
  beside the record of roots. Every later version carries the same mark.
- **A version's index names its causes.** Each cause is the version that
  brought something new, with the marks of the components it came
  through. The index also names the component's mark and the index of the
  version before it. All of it stands in the index's annotations, under
  the digest that the publish's link signs.
- **timber tells a bump from any other change.** It reads the commits on
  the component's paths since its last version. A commit that takes
  another component's versions carries that version's causes on, with the
  component's own mark added. Any other change makes the version a cause
  of its own. A merge that adds nothing of its own is no change.
- **A bump's commit says what it took.** timber defines two trailers:
  `Timber-Takes`, once for each version a pin was moved to, and
  `Timber-Tree`, the tree that the bump made. A commit whose tree is
  another one holds more than its bump. timber gives one function that
  writes them and one that reads them.
- **A pin that moved over several versions takes each one's causes.**
  timber walks from the version taken back to the one the pin left.
- **A private repository's mark stays out of public versions.** timber
  asks the repository's remote, with no credential, whether anyone may
  read it. A public version leaves each private mark out.
- **`timber publish` says what was new.** Its answer names each cause and
  each version taken that could not be read, with why.
- **The four cases that break this in silence each have a test:** a
  commit that changes more than the version it takes, a merge made by
  sluice, a merge the script makes after a conflict, and several versions
  taken in one step.

Out of scope, each waiting on another change:

- **headwater's part.** Writing the trailers in a bump's commit, starting
  no bump where every cause names the using component, and naming what was
  not taken. It waits on a version of timber that holds this change.
- **The causes in the answers of `timber status` and the serving
  process.** Those answers read the drive's store, whose publish record
  holds no cause. A reader takes the causes from the version's index
  until a change of the record's schema carries them. headwater's part
  names which of the two it reads.
- **The brake on bumps**, which is millpond's
  (`instant-updates-have-brakes-alerts-and-an-off-switch@c19b22806ce5`).
- **Causes for versions published before this change.** An index is never
  written again, so such a version has none and counts as new.

## Capabilities

### New Capabilities

- `version-causes`: a component's mark, what a version's index says of
  its causes, how a change is told to be a bump, how the causes of the
  versions taken are read and carried on, and which marks a public
  version leaves out.

### Modified Capabilities

- `version-stores`: a version that a bump took is read in the store its
  commit names, for the repository its commit names.
- `command-line`: `timber publish` prints what was new in each version.

## Impact

- `crates/timber-seams`: `artifact.rs` (the index's new fields), a new
  `cause.rs` (marks, causes and the trailers), a new `merge.rs` (git's
  merge of two parents), `store.rs` (an opener for a named repository).
- `crates/timber-core`: `history.rs` (the record of marks, a commit's own
  changes, the version line), a new `cause.rs`, `publish.rs`.
- `crates/timber-fakes`: the opener for a named repository, and a merge in
  process, which `crates/timber-conformance` holds to git's.
- `crates/timber`: `profiles/store/oci.rs`, `profiles/store/registry`,
  `profiles/store/recorded.rs`, `commands/publish.rs`, and a new reader of
  whether the remote is open to anyone.
- The digest of a new version's index covers the new annotations. An
  index put before this change reads and is copied byte for byte.
- The host's git runs `git merge-tree --write-tree`, as sluice's does.
- A publish makes one more request, to the remote's own address.
- Site: `how-it-works.mdx`.
