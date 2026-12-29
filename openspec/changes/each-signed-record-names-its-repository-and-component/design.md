# Design

## Context

See proposal.md for why. What shapes the approach:

- timber reads each claim in two forms and signs the older. The form of
  before is `https://agentplot.github.io/timber/claim/<kind>/v1`, a predicate
  of `{revision, build, body}` for every kind. The form that stays takes
  SLSA's and in-toto's types for a build record, a link, a test and a rebuild,
  and a type at `https://timber.dev/claim/` for the rest
  (`crates/timber-seams/src/catalogue.rs`). Nothing was ever signed in it.
- timber signs a build record, the notes' record, a link, a layout policy, a
  move, a report and a fetch, and writes the statement of a move and of a
  signed policy that a member signs. No act of its own signs a test, a
  rebuild, a verdict, a review, a carried claim or an acceptance.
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
- timber goes from the form of before straight to the lasting form, names
  among it, and signs no form between the two.
- A drive's timbers can be brought up one by one: each reads the lasting form
  before any signs it.
- No new event and no new version of the store's schema.
- The same commits apply on a timber with the account's ledger and on one
  without it, and build on both.

**Non-Goals:**

- Telling apart two repositories of one owner and name on two hosts that
  share a drive. The store's events already hold them as one.
- Resolving the host aliases of a computer's SSH configuration.

## Decisions

### The names of timber's own kinds are in the body, under `/v2`

A claim of timber's own kind keeps its predicate, `{revision, build, body}`,
and its body gains `repository`: the address, or null for none. The component
stays where a body has it, in a move and a report, and the layout policy's
body gains `component`. A move's statement reads, in part:

```json
{
  "predicateType": "https://timber.dev/claim/promotion/v2",
  "predicate": {
    "revision": "4e1f0a2c9d8b7a6f5e4d3c2b1a0f9e8d7c6b5a4f",
    "body": {
      "repository": "https://github.com/acme/shop",
      "component": "web",
      "channel": "beta"
    }
  }
}
```

`a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know@a6f95c918d8f`
asks for a new version of the type, since the names change what counts. Both
`/v1` types stay readable as types without the names. A claim under
`https://timber.dev/claim/<kind>/v1` is read as one of before is, and counts
only where the store took it before the names. timber signs none.

`Claim` keeps its fields. `Claim::naming(names, component)` puts the names
where the kind has them, and the type follows from the body: `/v2` where it
has the member `repository`. `Claim::names()` reads them back, as not said,
none, or an address. timber's core signs through one function, which names
the claim first, so no signing in it can leave the names out.

Alternative: the member added under `/v1`. An older timber would pass over
it and count a move that a newer one refuses. Alternative: a field of
`Claim`. More than a hundred places write one out, and those of a timber with
the ledger are not those of one without it, so no one commit fits both.

### A catalogued kind takes the catalogue's places, and its presence tells

For a build record and the notes' record, the address goes to
`buildDefinition.resolvedDependencies[name=source].uri`, as
`git+<address>@refs/heads/<branch>`, and the component to
`buildDefinition.externalParameters.component`. For a link, they go to
`materials[name=source]`, as `uri` and `annotations.component`. "No address"
is `annotations.repository: null` on that `source`, since a descriptor with no
`uri` alone could be another builder's or an older timber's.

One reader serves both layouts, by the same paths. A body of before has no
`buildType`, which is what tells SLSA's layout, and a link's of before has no
`materials`.

This departs from the claim that asks for a new version of the type. SLSA's
and in-toto's types are theirs to version, and the accepted claim shows the
address under SLSA's own type. The departure is safe: an older timber counts
exactly what it counts today, and no claim counts because of the member.

Alternative: a type of timber's own for a build record with names. It breaks
`timber-signs-under-the-public-catalogue-of-claim-kinds@5acc700ad2ba`.

### A catalogued claim's body is the catalogue's predicate, whole

| kind | signed under |
|---|---|
| build record, notes' record | `https://slsa.dev/provenance/v1` |
| link | `https://in-toto.io/attestation/link/v0.3` |
| test | `https://in-toto.io/attestation/test-result/v0.1` |
| rebuild | `https://slsa.dev/verification_summary/v1` |
| each other kind but an acceptance | `https://timber.dev/claim/<kind>/v2` |

This is `timbers-claims-move-to-the-catalogued-kinds@97eec1b4b961` and
`a-publishs-link-is-in-totos-link@bbfc70570af2`. The constructors `Link::claim`,
`TestResult::claim`, `Provenance::claim` and `Notes::claim` make the
catalogue's predicate as the claim's body, and `catalogue::rebuild` makes a
rebuild's. `Claim::payload` tells by the body, with the reader's own test: a
body in the catalogue's layout goes out whole under the catalogue's type, and
one of before under the type of before. So a claim that is read and made again
keeps its form, and a claim of before stays what it was.

An output's build record, whose places the reader already has:

```json
{
  "buildDefinition": {
    "buildType": "https://timber.dev/build/output/v1",
    "externalParameters": { "output": "web:package", "component": "web" },
    "internalParameters": { "ecosystem": "npm", "name": "@acme/web", "version": "1.4.0" },
    "resolvedDependencies": [
      {
        "name": "source",
        "uri": "git+https://github.com/acme/shop@refs/heads/main",
        "digest": { "gitCommit": "4e1f0a2c…" }
      },
      { "name": "policy", "digest": { "sha256": "…" } }
    ]
  },
  "runDetails": {
    "builder": { "id": "https://timber.dev/publish/v1", "timber_executor": { "name": "main" } },
    "metadata": { "invocationId": "<the build identity>" }
  }
}
```

- What made the output's file is `internalParameters.made_by`. Each carried
  verdict is an entry of `runDetails.byproducts`, its envelope whole as
  `content`; the member is left out where there is none.
- The notes' record has the build type `https://timber.dev/build/notes/v1`, the
  component as its external parameter, `version`, `last` and `commits` as its
  internal ones, and no `invocationId`.
- A build's outcome has no place in SLSA's layout. timber signs a build record
  only for a build that passed, so nothing is lost.
- The times of the build are left out, since timber does not observe them.
- A link's subject has the name `index`.

Alternative: a field of `Claim` that says the form. Each place that writes a
claim out would change.

### Each build record names the policy file that judged its version

`resolvedDependencies` gains the entry `policy`, with the digest of the policy
file at the judging revision, or at the version's own where the landing names
none. A check of a move already refuses a version whose record names another
file than the one that it reads
(`each-check-of-a-move-works-out-the-acceptance`), and no publish signs one
yet. A publish reads the digest once, from `Policy::signed_over`, before it
claims a name: the same answer that a check holds it to.

### A time is signed as text, and stays a number elsewhere

`Promotion::claim`, `Reported::claim` and `FetchBody::claim` write their moment
as RFC 3339 in UTC, `2025-12-24T01:58:00Z`
(`a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`). In memory and
in a JSON answer it stays a number of seconds: the claim binds the answers too,
and they are a form of their own, which this change leaves.

A report's `converged_at` is the target's own text. It is turned to UTC as the
report is made, with the fraction of a second that the target gave. Text that
is no RFC 3339 time gives a report that is unreadable, naming the installation,
the text and an example of the form, and none is signed.

### Each address that a claim holds leads to a page

`https://timber.dev/claim/…`, `/build/…`, `/publish/v1` and `/rebuild/v1` stand
in public records for years. The site gains the page `claims`, which says what
each type holds, and each of these addresses redirects to it.

### The binding's roots answer the address

`timber_seams::Address` holds the normal form that the spec gives, with one
parser from a git remote. The parser is `visibility.rs`'s `web`, moved to
the seams, with the end `.git` dropped. `visibility` then calls it and keeps
its own question.

`Roots`, which answers the repository that the binding's store is bound for,
gains `address()`. The host's answers it from the landing's remote, as
`repository_named` reads the drive store's repository. A binding that gives
no answer of its own is unreadable, and never one with no address. The
branch's own remote, which the index's `repository` is read from, is not
used: a job's checkout is often detached and has none, and its versions would
then have no address and move no channel.

A remote at a local path gives no address. The drive store already answers
nothing for one, so no channel of such a repository moves today, and its path
would put a person's folder names into a signed public record. A helper's
remote, `ext::…`, gives none either.

Alternative: a field of `Seams`. Each test that writes a binding out would
change, and those differ between the two bases.

### One question to the store: what it took before the names

`DriveStore::taken(repository)` answers `Taken`:

- `addresses`: each address that a held link or move names, with its root;
- `unnamed`: for each kind, the envelopes' digests before the first of that
  kind that names a repository or says none;
- `versions`: the indexes of the publishes, and of the moves' targets, that
  were taken so.

One pure function in `timber-seams` makes it from the records in their
order, and the drive's profile and the fake both call it. It needs no new
column: the store holds each envelope whole. The trait's own answer, for a
store that gives none, is unreadable, so a store that is not taught it
refuses to count and never counts wrongly. The read is asked only when a
claim names no repository or another address than the present one, and once
for a command.

`repository` is an argument, since a layout asks for its publisher's records
and not its own. For the bound repository the answer goes across its roots.

An attached chain that the store does not hold yet is brought before the
first append (`timbers-gate-brings-a-channels-attached-chain-before-its-first-append`).
Its moves without the names are brought only while the store holds no move
that has them, so they are taken before the first.

Alternative: the place that the ledger's rules ask of an envelope. It exists
only with the ledger, gives no number while an event waits for its sync, and
costs one call for each claim. Alternative: a new event for each address. It needs a schema version for a fact that the
held claims already state.

### An earlier address is one that the store's own claims name

An address counts as the repository's earlier one where a held link or move
under one of its roots names it, and its last two parts are that root. The
second half keeps out a claim of another project that reached the store. The
first gives the host, which a root lacks. A move is read beside the links, so
a repository that moved a channel under this timber, and was renamed before
its next publish, keeps that move.

### One function tells a claim for what it is read for

`timber_verify::names` holds the rule, with what a check reads for:

```rust
pub struct ReadFor<'a> {
    pub repository: &'a dyn Repository, // the present address, and `Taken`, asked late
    pub component: Option<&'a ComponentName>, // none for a kind that names none
    pub version: Option<&'a Digest>,    // the index, for a claim the store doesn't hold
}
```

`tell_for` tells a claim as `tell_run` does, by its signer, and then holds it
to that value. It answers it as not counted, with a `Misnamed` of four
values: another repository, another component, no address, and not named.
`Why` gains one variant that carries it with the claim's digest and kind, and
`WhyWanting` and `Unbuilt` carry the same value, so each refusal uses one set
of words.

`Checking`, which each check of a move and the follower hand to the one
judgment, gains the repository read for, so the judgment in `check.rs` calls
`tell_for` alone. `timber-core`'s own readers, reports, layouts, `verify` and
who built a version, call it too. A signed policy is held in `is_over`, and a
move read back from a chain where `Moves` tells it. A merge queue's result is
told by `result_by`, which asks no name, and a build record of another
builder's, one of a build type that is not timber's, is held to none.

`tell_run` keeps its form, for the ledger's own callers and for `tell_for`.
So a later reader could call it and miss the names. The conformance suite
gives each reader a claim of another project, and a new reader joins it.

The check that no channel takes a version with no address is in
`check::head`, where an artifact's build records are told already. It runs
for a person's move too, whether or not the policy requires a build record.

Alternative: one more argument of `tell_run`. No caller could forget it, but
the callers and the lines around them differ with and without the ledger, so
the same commits would not apply on both.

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

### An envelope is DSSE's own JSON, and keeps its bytes

An envelope is written so that any DSSE, in-toto or Sigstore library opens it:

```json
{
  "payload": "<the statement, in base64>",
  "payloadType": "application/vnd.in-toto+json",
  "signatures": [
    { "keyid": "SHA256:…", "sig": "<the signature, in base64>", "signer": "main" }
  ]
}
```

- `signer`, and `material` where there is some, are timber's own members, which
  a library passes over. The signature covers the type and the payload alone,
  so it is the same in either form.
- `keyid` is a computer's key's SHA256 fingerprint, as a person's already is,
  and a KMS key's ARN. A CI job's signature has none. It stays a hint: no check
  decides by it.
- `timber_seams::Envelope` holds its bytes beside what they say, with both
  private. It is read by `Envelope::read`, which tells the form by the name of
  the type's member, and its digest is of the bytes it holds. It has no
  `Serialize`, so no code can write one again and get other bytes. What holds
  an envelope in JSON names `envelope::text`, the base64 of the bytes, or
  `envelope::inlined`, for the build record of before that holds one as an
  object.
- The events, an export and the page's module held the base64 of an envelope
  already, so no schema changes, and they carry either form.
- `drive-store.sock` carried an envelope as an object. It carries the base64 of
  its bytes under protocol 14.
- The media type `application/vnd.timber.envelope.v1+json` holds DSSE's form
  from its first use. An envelope of before goes under the media type of
  before whatever names a store writes: a copy of an old version into another
  store attaches it anew.

One place still makes an envelope's bytes from what it says:
`timber_verify::run::digest`, for a merge queue's result. That is sluice's
file, whose bytes the landing's own reading does not keep, and a landing names
it by that digest. Bytes made otherwise give another digest, and the result
then counts for nothing. It writes none of timber's envelopes.

The proof that another library opens one is a test over `sigstore-types`, of
Sigstore's own Rust libraries, which timber builds with already.

Alternative: write an old envelope again in the new form. Its digest would
change, and each move, report and record that names it would name nothing.
Alternative: a digest of the payload and signatures, free of the form. Every
digest signed so far is of the bytes, and a registry names a blob by them.

### Reading lands first, signing in the next release

The change is two landings. After the first, timber reads the names, the
lasting form and an envelope in DSSE's form, holds each claim that has the names to them, and signs what it
signed before. `Roots::names_claims`, false in the host's binding, says so, and
a claim without the names then counts as it did before, with nothing asked of
the store. The second landing takes that answer away and signs the lasting
form. An older timber reads no `/v2` move, so a drive's timbers and each
repository's timber-action take the first release before any host takes the
second.

The names of an index's annotations are not of this change. The unit that
writes the lasting ones goes into the second landing's release.

### The commits stand on both bases

No commit touches a file that only a timber with the ledger has, or calls a
function that only it has: `standing.rs`, `heads.rs`, `domain.rs`, `keys.rs`,
`machines.rs`, `DriveStore::place`, `tree` and `roots`, and `Seams`' `domain`,
`keys` and `heads`. What the change adds is in new files where it can be:
`timber-seams/src/address.rs` and `taken.rs`, `timber-verify/src/names.rs`,
and test files of their own. An edit of a shared file stands in lines that
both have. Traits gain methods with an answer of their own, and no struct
that tests write out gains a field but `Checking`, which each base writes in
the same two places.

The fakes' signer names a claim that a test leaves unnamed, with the fakes'
address and a component that the test can set, so the tests of either base
that say nothing of names keep their meaning.

### What counts where a name is missing or partial

- A claim that says that its repository has no address counts for a
  repository that has none now. Its build records still move no channel.
- A provenance of timber's, a link, a layout policy, a move, a report, a
  signed policy and a policy's landing are held to both names. A review, a
  test, a rebuild, an acceptance and a carried claim count for nothing only
  where they name another repository. A fetch, a verdict and another
  builder's build record are never held.
- A claim that names the repository and no component names no other one, so
  it counts.
- The bound repository's name, by which the store is asked for `Taken`,
  comes from its present address. With no address, nothing was taken.
- A held claim whose address does not end in its root does not end the time
  before the names.
- The order of `Taken` across roots is the store's own sequence. `PROTOCOL`
  of the drive store's process keeps its number for this ask.
- A head that does not count, for whatever refusal, is moved from anew by
  the policy's move.
- A signed policy of another repository is refused at its record, and passed
  over where a channel's policy is counted.
- A layout's one address is that of the first claim that counts. An index
  that names no repository holds its claims to one address alone, refuses
  those with no names, and takes those that say none.
- A repeat publish signs a build record again unless one of ours counts.
  Where ours is not there and another host's counts, it signs none.
- A follower answers an earlier address, and an old claim that no old move
  reached, as a version with no signed head.
- An export's step fails where it names another repository, says none, or
  names none after a step of its kind and repository that has them. Steps
  are ordered by their event's number, and owners and names are compared
  without case, on any host.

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
- [A host on the first release signs a claim after another host signed one with
  the names] → The hosts on the second release count it for nothing, and the
  refusal says to ask again. The guide says to bring the hosts that sign up
  together.
- [A verifier takes a build record in SLSA's layout for a SLSA level] → The
  site's page says that timber claims none.
- [A version published halfway in the form of before is published again] → Its
  artifacts keep both records, the older of which names no policy, and a check
  counts either.
- [Reading every held claim costs time] → It is asked late, once for a
  command, and a drive's store is on the host.

## Migration Plan

1. The first landing is released. It signs nothing new.
2. Boomdrive Cloud reads `/v2`, the catalogue's types where it reads a kind of
   the catalogue, and an envelope in DSSE's form.
3. Each repository's timber-action runs the first release or a later one,
   since each release run reads the repository's earlier records: one `/v2`
   record before this stops the repository's next release.
4. The same is installed on each computer that moves its channels.
5. The second landing is released, with the lasting names of an index's
   annotations. The first publish and the first move on it sign the names.
   From then on a claim without them, not held already, counts for nothing.

After step 5 a host may go back to the first release, which reads the lasting
form but would sign claims without the names, so it is to publish and move
nothing. No way leads back to a timber before it. A fault is mended by a newer
release.
