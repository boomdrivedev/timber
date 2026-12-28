# Design

## Context

See proposal.md for why. What shapes the approach:

- timber reads each claim in two forms and signs one. The form of before is
  `https://agentplot.github.io/timber/claim/<kind>/v1`, a predicate of
  `{revision, build, body}` for every kind. The form that stays takes SLSA's
  and in-toto's types for a build record, a link, a test and a rebuild, and
  `https://timber.dev/claim/<kind>/v1` for the rest
  (`crates/timber-seams/src/catalogue.rs`). Signing the second form is the
  change `timber-signs-each-claim-under-a-type-that-stays`, on another bolt.
- Every claim that counts is told in one function,
  `timber_verify::told::tell_run`: the policy's move, a person's move, an
  apply, a follower, a layout, reports, soaks, counted policies and verify.
- A move and a report name their component in their bodies already. A build
  record, a link and a layout policy name none.
- Today the repository is known as owner and name, `RepositoryName`, with no
  host. The drive store's events and `refs/timber/root` hold it so.
- The drive store holds moves, reports, links and signed policies. Build
  records, notes' records and layout policies are held beside their digest
  in the registry alone.

## Goals / Non-Goals

**Goals:**

- One place decides whether a claim is for the repository and the component
  read for, so no reader can leave it out.
- Either signing form can carry the names, so this change and the signing
  form can land in either order.
- No new event and no new version of the store's schema.

**Non-Goals:**

- Telling apart two repositories of one owner and name on two hosts that
  share a drive. The store's events already hold them as one.
- Resolving the host aliases of a computer's SSH configuration.

## Decisions

### The names of timber's own kinds are in the predicate, under `/v2`

The predicate of a kind of timber's own becomes
`{repository, revision, build, body}`. `repository` is the address, or null
for none. The component stays where a body has it, in a move and a report,
and the layout policy's body gains `component`. So each fact has one place.

`a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know@a6f95c918d8f`
asks for a new version of the type, since the names change what counts. The
type is `https://timber.dev/claim/<kind>/v2`. Both `/v1` types stay readable
as types without the names. timber signs its own kinds under `/v2` from this
change on, whichever form the catalogued kinds are signed in.

`Claim` gains `repository`, of three values: not said, none, or an address.
A `/v2` statement whose member is missing reads as no claim, so "not said"
can only come from a type without the names.

Alternative: the member added under `/v1`. An older timber would pass over
it and count a move that a newer one refuses.

### A catalogued kind takes the catalogue's places, and its presence tells

For a build record and the notes' record, the address goes to
`buildDefinition.resolvedDependencies[name=source].uri`, as
`git+<address>@refs/heads/<branch>`, and the component to
`buildDefinition.externalParameters.component`. For a link, they go to
`materials[name=source]`, as `uri` and `annotations.component`. "No address"
is `annotations.repository: null` on that `source`, since a descriptor with no
`uri` alone could be another builder's or an older timber's.

In the form of before, the same paths stand in the body, beside its own
members. That body already names its policy in
`buildDefinition.resolvedDependencies`, and it has no `buildType`, which is
what tells SLSA's layout. A link's body of before takes the whole in-toto
predicate beside its `landing`, since its reader tells the layout by
`materials`. So one reader serves both, and the signing change adds only
these members to its constructors.

This departs from the claim that asks for a new version of the type. SLSA's
and in-toto's types are theirs to version, and the accepted claim shows the
address under SLSA's own type. The departure is safe: an older timber counts
exactly what it counts today, and no claim counts because of the member.

Alternative: a type of timber's own for a build record with names. It breaks
`timber-signs-under-the-public-catalogue-of-claim-kinds@5acc700ad2ba`.

### The address is a value of the binding

`timber_seams::Address` holds the normal form that the spec gives, with one
parser from a git remote. The parser is `visibility.rs`'s `web`, moved to
the seams, with the end `.git` dropped. `visibility` then calls it and keeps
its own question.

`Seams` gains the address, read once from the landing's remote, as
`repository_named` reads the drive store's repository. The branch's own
remote, which the index's `repository` is read from, is not used: a job's
checkout is often detached and has none, and its versions would then have no
address and move no channel.

A remote at a local path gives no address. The drive store already answers
nothing for one, so no channel of such a repository moves today, and its path
would put a person's folder names into a signed public record. A helper's
remote, `ext::…`, gives none either.

### One question to the store: what it took before the names

`DriveStore::taken(repository)` answers `Taken`:

- `addresses`: each address that a held link or move names, with its root;
- `unnamed`: for each kind, the envelopes' digests before the first of that
  kind that names a repository or says none;
- `versions`: the indexes of the publishes, and of the moves' targets, that
  were taken so.

One pure function in `timber-seams` makes it from the records in their
order, and the drive's profile and the fake both call it. It needs no new
column: the store holds each envelope whole. The read is asked only when a
claim names no repository or another address than the present one, and once
for a command.

`repository` is an argument, since a layout asks for its publisher's records
and not its own. For the bound repository the answer goes across its roots.

An attached chain that the store does not hold yet is brought before the
first append (`timbers-gate-brings-a-channels-attached-chain-before-its-first-append`).
Its moves without the names are brought only while the store holds no move
that has them, so they are taken before the first.

Alternative: `DriveStore::place` for each envelope. It gives no number while
an event waits for its sync, and costs one call for each claim. Alternative:
a new event for each address. It needs a schema version for a fact that the
held claims already state.

### An earlier address is one that the store's own claims name

An address counts as the repository's earlier one where a held link or move
under one of its roots names it, and its last two parts are that root. The
second half keeps out a claim of another project that reached the store. The
first gives the host, which a root lacks. A move is read beside the links, so
a repository that moved a channel under this timber, and was renamed before
its next publish, keeps that move.

### The one place that tells a claim holds it to its names

`tell_run` takes one more argument, what the claims are read for:

```rust
pub struct ReadFor<'a> {
    pub repository: &'a dyn Repository, // the present address, and `Taken`, asked late
    pub component: Option<&'a ComponentName>, // none for a kind that names none
    pub version: Option<&'a Digest>,    // the index, for a claim the store doesn't hold
}
```

It answers `Told { counts: false, misnamed: Some(..) }` for a claim of
timber's that is for something else. `Misnamed` has four values: another
repository, another component, no address, and not named. `Why` gains one
variant that carries it with the claim's digest and kind, and `WhyWanting`
and `Unbuilt` carry the same value, so each refusal uses one set of words. As
the argument is not optional, a new caller can't forget it. A merge queue's
result is told by `result_by`, which takes no such argument. A build record
of another builder's, one of a build type that is not timber's, is held to
no name.

The check that no channel takes a version with no address is in
`check::head`, where an artifact's build records are told already. It runs
for a person's move too, whether or not the policy requires a build record.

Alternative: a filter in each caller. There are more than a dozen, and a follower must
judge as the publisher does
(`a-follower-counts-a-followed-move-only-where-the-publishers-check-would@5d82a9cac562`).

### Each reader's own value of what it reads for

| reader | repository | taken before the names |
|---|---|---|
| moves, applies, reports, soaks, counted policies, verify | the binding's address | `DriveStore::taken` of the bound repository |
| layout | the owner and name that the index gives, and one address for all claims | `DriveStore::taken` of that repository |
| follower | `https://github.com/<owner>/<repo>` of the reader's anchor, by the workflow profile | the chain's own order |
| export | the owner and name of the step's event | the export's own order |

A follower asks nothing new of its reader, so `Records` keeps its form. It
refuses an earlier address, and an old version that no old move reached, for
want of a signed head. That is stricter than the publisher and never looser.

### A person's statement holds the names

`timber promote` and `timber policy` give the statement whole, so a member
signs `/v2` with the address that timber read. A signed act without the names
is refused at its record, even while the store holds none that has them: it
is not taken yet, so it can't have been taken before.

### A fetch says none

A kept public package belongs to no repository, and every repository of the
registry reads it. Naming the checkout that asked first would tell the others
who uses what, and a check would then have to pass over the name.

### Reading and signing are in one change

A release that only reads the names, ahead of one that signs them, would let
hosts be brought up one by one. It would also leave a time in which nothing
is named, and the brief asks for both. An older timber fails closed on a
`/v2` move: it finds no move of the digest, and says that the chain can't be
read. The migration plan orders the hosts instead.

## Risks / Trade-offs

- [An older timber on one host can't read a chain once a newer one moved it]
  → It refuses and moves nothing. Every host takes the release first, and the
  guide says so.
- [Boomdrive Cloud reads `/v1` moves, reports and signed policies] → Its
  change lands before the release. The proposal names it for the planner.
- [A version published before, whose publish no store of the drive holds, is
  refused] → The claim asks for it. The refusal says to publish it again,
  which signs new records beside the old ones.
- [Someone who holds a listed key can still attach a build record without
  names to an old version's own artifact] → It can only be about that
  artifact's digest, so it shows nothing of another project's.
- [A clone whose remote uses an SSH host alias signs the alias as the host]
  → Its claims count for no other clone, and each refusal names both
  addresses. The guide says to write the forge's own host in the remote.
- [The signing change edits the same constructors] → The names are one
  function for each kind, called from either constructor. Whichever change
  lands second keeps the paths and moves the call.
- [Reading every held claim costs time] → It is asked late, once for a
  command, and a drive's store is on the host.

## Migration Plan

1. Boomdrive Cloud reads `/v2`.
2. The release is installed on every host of the drive, and the commit of
   timber's action that each workflow pins moves to it.
3. The first publish and the first move sign the names. From then on a claim
   without them, not held already, counts for nothing.

There is no way back to an older timber after step 3, since it reads no `/v2`
move. A fault is mended by a newer release.
