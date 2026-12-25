# Design

## Context

See proposal.md for why. What stands on main at `b40e25dcd`, which this
branch holds and which is `v0.28.0`:

- `change` in `crates/timber-core/src/version.rs` reads each commit as
  `Change::Breaking`, `Feature`, `Fix` or none, and `derive` chooses the
  number from it. The result, `Versioned`, keeps the commits as `since`
  and drops the reading. `publish.rs` makes the index from `IndexMeta`,
  with its causes, and `profiles/store/oci.rs` writes it as an OCI image
  index with annotations, for the layout and the registry alike.
- The `versions` question: `commands/serve/versions.rs` gathers an answer,
  `timber-core/src/versions.rs` shapes it (`entry`, `VersionHeld`), and
  `drive-store.sock` speaks protocol 8. Its answer holds nothing from an
  index.

Two other repositories were read, and nothing is needed from either:

- **headwater**, `98fb33ed`, the plan
  `headwater-takes-a-breaking-version-as-a-major-one`, is the first
  reader of the word. Its build reads the form of decision 4.
- **boomdrive-cloud**, `081059be98`: `workers/registry/src/version-files.ts`
  reads an index's annotations as a record of any names, so it passes over
  the new one.

## Goals / Non-Goals

**Goals:**

- One reading of the commits gives the number and the word.
- "Not said" and "could not be read" are never given as "no".
- The later unit adds what an index says of its causes from the same read.

**Non-Goals:**

- A second place that keeps the word: no record, no event, no file.
- A check of the publish's signature at each question. The index is read
  by the digest that the drive's store recorded, as each other reader of a
  version reads it.

## Decisions

### 1. `Versioned` says it

`Versioned` gains the method `breaking()`: whether any of `since` reads as
`Change::Breaking`. `since` is the list that chose the number: the commits
of the component's paths since its last release. `bump` asks the same
`change` below 1.0, and from 1.0.0 git-cliff's bump parses the same commits
by the same parser. A prerelease holds no commit that makes a release, so
it always says no.

A break stays with the version that brought it. The next release says no,
and a reader that skips versions looks at each version between, as the
claim has headwater do.

- Not taken: the word from the number. Below 1.0 it cannot tell a break
  from a feature, which is why the claim exists.

### 2. The index holds it as one annotation

`IndexMeta` gains `breaking: Option<bool>`, `None` where the index says
nothing, left out of its JSON then, with a builder and a reader of its
own. `oci.rs` writes `io.github.agentplot.timber.breaking` as `true` or
`false`. A publish always writes one of the two, so a missing annotation
means one thing: the index was published before this.

A value that is neither reads as `None`. Malformed causes make an index
unreadable, but an index is what a host installs by, and one
word on a break is no reason to refuse it. timber alone writes the
annotation, so only a later timber could write a third value.

- Not taken: only a yes, with nothing for a no. A reader could then not
  tell a no from an index published before this.
- Not taken: the word in the publish's record, `v1.Published`, which would
  answer with no registry read. Each reader of that event is generated to
  refuse a property it does not know, so a published timber on another
  host of the drive could not read the publish at all. It would also be a
  second place for one fact.

### 3. What an older timber does with the word

The newest published timber is `v0.28.0`, whose `oci.rs` and `artifact.rs`
are main's, unchanged. `read` takes the annotations into a map and looks
up the names that it knows, and no type on the way refuses an unknown
field. So it answers the
index as if the word were not there: it resolves, verifies, follows,
applies, and publishes the revision again to the same index.

There is one act where it does more than read. **A carry**, the first
publish after a repository moved to another owner or name, copies each
version's index by reading it and writing it again. An older timber drops
the word there, gets another digest, and refuses the copy naming both
(`copy.rs`, `same`). The versions stay whole at the root left, and the
same publish by a timber with this change finishes the carry. It takes a publisher
older than the versions it carries. The code of a published version
cannot be changed, and a timber before `v0.28.0` meets the same refusal
at an index with causes. The site says so where it tells of such a move.

The proof is a test of the reader itself. `oci/published_reader.rs`, a
module for tests alone, holds the index's half of `read` with the types
and functions that it uses, copied as the newest release tag before this
change has them, `v0.28.0`, and names the tag. The test gives it
what this change writes. A copy is needed because a test of today's
`read` says nothing about yesterday's, and running a published binary
needs the network.

### 4. The answer has the one answer form

`VersionHeld` gains `breaking: SeamResult<bool>`, written as `notes` and
`runs` are:

| the version's index | `breaking` |
|---|---|
| says yes | `{"answer":"ok","value":true}` |
| says no | `{"answer":"ok","value":false}` |
| says nothing | `{"answer":"absent","absent":{…}}` |
| could not be read | `{"answer":"unreadable","unreadable":{…}}` |

The fourth exists whatever the form is, since a registry can be down. A
bare `true`, `false` or nothing would have to hide it as "not said", and a
break would then go out by its number while a registry is down. What a
reader does with each: `absent` lets the number decide, and `unreadable`
counts the version as not read and asks again.

- Not taken: the whole entry unreadable where one index is. One old
  version in a store that is gone would hide every head.

### 5. The gatherer reads, and the shape stays pure

`entry` is made of what it is handed and reads nothing. It is handed one
more thing, a function from a component, a version and an index to
`SeamResult<Option<bool>>`. It asks it once the versions are sorted, the
newest of every component first, and turns `Ok(None)` into `absent` and
every answer that is not `Ok` into `unreadable`.

`commands/serve/versions.rs` hands that function. It finds the index's
store by `stored::of_index_among` over the component's records, which opens
the recorded store, or the bound one where no publish is recorded, and
reads the index by its digest. Where the checkout is not bound, it gives
that reason. Each recorded store is opened once in an answer.

**Room for the next unit:** what is kept of a read is the whole
`IndexMeta`, so the causes, the mark and the index before are there for
`timber-answers-what-caused-each-version` with no second read. None of
them is answered here.

### 6. An index is read once, and the reads have an end

A digest's content never changes, so `Leading` keeps each `IndexMeta` that
was read, under its drive, repository and digest, while the process runs.
A failed read is not kept. The drive and the repository are in the key so
that an answer for one drive never rests on what another drive's store let
the process read.

The first question after a start reads one small manifest for each
version. A question already waits up to 30 seconds for its event, and
headwater's plan waits 60 seconds for its line. So reads start for up to 20
seconds, over all the question's repositories, and the rest say to ask
again. The next question goes on from there. The read holds neither the
store's lock nor the lock of what is kept.

- Not taken: a file of what was read. It would be one more thing on disk to
  keep right, for a cost paid once in each run of the process.
- Not taken: no end. A repository with hundreds of versions and a slow
  registry would hold the line past what the asker waits.

### 7. Protocol 8 takes it

The number stays 8. In `protocol.rs`, a command speaks only
its own number, so a new one would part every command from a serving
process of the version before, for a field that no command reads. A
question's form is promised to stay from 8 on, and other tools ask any
process whose `hello` says 8 or later. The answer gains a field and
changes none. An asker finds the word by the field, and a process without
it has said nothing. A new number is for an ask or an answer that the
other side cannot read. The next one, 9, stays free for the change on
timber's program that stays up.

timber's own reader of the line is none: `Question` refuses unknown
fields, and it is what an asker writes, which this change leaves alone.

### 8. No claim is proposed

The accepted claim says what the index and the answer hold. The
annotation's name, the form, the time and what is kept are this change's
own.

## Risks / Trade-offs

- [The first question after a start makes one registry request for each
  version] → Once in a run of the process, the newest first, and with an
  end.
- [One request that hangs is not cut off, since the registry's client has
  no limit of its own today] → It holds that one question's connection,
  and no lock. The asker's own wait ends it on its side.
- [A break below 1.0 that no commit names says no] → The claim accepts it.
- [A carry by an older timber is refused] → Decision 3. The person runs
  the publish with the newer timber.

## Migration Plan

Nothing moves. Versions published from then on say it, and earlier ones
say nothing for good. Going back to the version before leaves indexes that
it reads as before.
