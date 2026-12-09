# Design

## Context

See proposal.md for why. The design builds two accepted decisions:

- `every-publish-signs-a-link-to-its-landing@2ff4ee0a25e2`: every
  publish signs a link to its landing, and timber keeps it. The link
  names the version's index, the landed revision and the digest of each
  signed verdict the landing recorded (144), or the revision alone where
  it recorded none.
- `timbers-records-are-events-of-its-store-for-each-drive@233a48d14ae4`,
  point 1: each event of timber's store carries its signed claim whole,
  so a verify checks each signature as before.

What stands on the branch:

- The claim kinds (`crates/timber-seams/src/claim.rs`), each written in
  timber's form, an in-toto statement whose predicate is `{ revision,
  build, body }` under `https://agentplot.github.io/timber/claim/<kind>/v1`.
  No kind takes a catalogued type yet: 141 is pending in the register on
  the unit `every-claim-takes-the-catalogued-kind-that-carries-it`, which
  changes the signer seam's form.
- The publish (`crates/timber-core/src/publish.rs`): for each component,
  the outputs judged, the name claimed, each artifact put and its
  provenance attached, the notes, then the index put, the publisher's
  layout policy attached (`Run::layout_policy`, which signs none where
  the index carries one of the same body), the artifacts' names, the
  version's name, and the record through the keeper (`Run::record`). A
  repeat (`Run::again`) runs the same from the layout policy on. The
  landing's verdicts are read once per publish (`Run::verdicts`), each
  with its envelope as the landing made it.
- The `Published` event (`schema/v1/Published.schema.json`), closed,
  every field required, carrying no envelope; the `publishes` table
  (`crates/timber/src/profiles/ledger/drive/open.rs`); the keeper's
  record and read of a publish (`keeper.rs`), held once by its component
  and version. `Promoted` and `Reported` carry their claim as `digest`
  and `envelope`, and the keeper checks one against the other on read
  (`envelope_of`).
- The serving process's protocol (`protocol.rs`) at version 2. The seam's
  `Publish` reads unknown fields without refusal, so a process of
  version 2 would take a publish and drop its link.
- `timber rebuild` (`crates/timber-core/src/record.rs`) records each
  publish from the tags and the store, signs nothing, and answers a
  publish the keeper holds with other content refused.
- The register (`crates/timber-conformance/src/register.rs`) holds 144
  pending on `LINK`, "phase 2 · a publish's link", and a test that 144
  is cited by no scenario.
- weir reads an event only once it passes the check of its version's
  file
  (`a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant`),
  and generates a property left out of `required` as an `Option` that a
  missing key reads as none.

## Goals / Non-Goals

**Goals:**

- Each version a publish names carries one link beside its index,
  signed before its name moves.
- Timber's store holds each publish with its link whole, so a reader
  checks the publish's signature and the landing it names from the
  store alone.
- A store deleted and rebuilt holds the same links.

**Non-Goals:**

- The catalogued type for the link, and any change to the claim form.
- A check of the link by `timber verify` beyond what any claim on the
  index gets: a policy that requires a link counts it through its
  signers, as for every kind.
- Naming the link from a promotion's cause.
- Signing the `Declared` event.

## Decisions

### 1. The link is a claim of the kind `link`, in timber's form

`ClaimKind::Link`, named `link`, written under
`https://agentplot.github.io/timber/claim/link/v1`. The seams gain, in
`claim.rs` beside the kinds or in a module of their own, a `Link` that
makes and reads the claim, as `Promotion` does:

```rust
pub struct Link {
    pub index: Digest,
    pub revision: Revision,
    pub verdicts: Vec<Digest>,
}
impl Link {
    pub fn claim(&self) -> Claim;              // subject index, kind Link, build None
    pub fn of(claim: &Claim) -> Option<Link>;  // None for another kind or body
}
```

The body is `{ "landing": { "verdicts": ["sha256:…", …] } }`: the
digest of each verdict's envelope as the landing made it
(`Envelope::digest`), every verdict `verdicts_of` answers for the
revision, in its order, an empty array where it answers none. The
claim's revision is the revision the version was claimed at
(`claimed.revision`, the landed revision in full), as every claim of
the version names it.

The policy file reads `link` as a kind a signer may claim and a
`require` may name, asked of every artifact (`asked_of`), since a link
is about the index.

- The kind is timber's own until the catalogued kinds move. This departs
  from `timber-signs-under-the-public-catalogue-of-claim-kinds` and 141:
  in-toto's catalogue carries a Link predicate for a step's materials
  and products, which a publish's link is. Every kind timber signs is
  still in timber's form, and the form that writes a catalogue's own
  predicate layout is the signer seam's change of the unit
  `every-claim-takes-the-catalogued-kind-that-carries-it`, which moves
  every kind at once and keeps the old types readable
  (`verify-answers-a-claim-signed-under-timbers-old-type`). Signing one
  kind in a second form now would split the form before that unit. 141's
  reason in the register names the link among the kinds that move.
- Every verdict, not only those naming the version's builds: the claim
  names "each signed verdict that the landing recorded", and the link is
  the hop to the landing, not the publish's judgment, which each
  provenance already carries.

Not taken:

- in-toto's Link predicate now, `https://in-toto.io/attestation/link/v0.3`,
  with the revision and the verdicts as materials: the claim form's
  change for one kind, ahead of the unit that owns it.
- The branch in the body: the claim names the revision and the verdicts,
  and the event names the branch.
- One link per artifact: a claim about a version is a claim about its
  index (7).

Proposed to Boom as
`a-publishs-link-is-a-claim-of-timbers-own-kind-until-the-catalogued-kinds-move`.

### 2. The link is signed after the layout policy and before the names

`Run::link(&mut self, index, revision) -> SeamResult<(Envelope, Attached)>`,
called in both paths of `Run::component` after `layout_policy(&index)`
and before `name_artifacts`: it reads the verdicts (`self.verdicts()`,
read once per publish), makes the `Link`, and reads `claims_of(index)`.
An envelope there whose one signature is the ask's signer and whose
`Link::of` equals the link made is the link, and nothing is signed.
Otherwise the first bound signer signs it as the ask's signer, and it is
attached beside the index. An answer that is not ok stops the version
before any name is made, as the layout policy's does.

- Signed before the names: a version the store names always carries its
  link, as it carries its layout policy (138).
- Attached beside the index: an attestation is kept beside its digest
  (8, `an-attestation-is-kept-only-beside-its-digest`), it travels with
  the index in a copy, and a rebuild reads it back (63).
- A repeat by the same signer at the same landing signs none: a claim
  is never altered, and a second of the same says nothing new (10). A
  repeat by another signer, or after the landing recorded a further
  verdict for the revision, signs its own: what it observed differs.

Not taken:

- Signing after the version's name moves: a version would be named with
  no link while the publish runs, and with none at all where it stops
  after the name.
- Keeping the link in the keeper's record alone: it would be an
  attestation apart from its digest, and a lost store would lose it.

### 3. The `Published` event's optional `link`, and the table's columns

`schema/v1/Published.schema.json` gains `link`, left out of `required`:

```json
"link": {
  "description": "The publish's signed link to its landing, whole, where it has one.",
  "type": "object",
  "additionalProperties": false,
  "required": ["digest", "envelope"],
  "properties": {
    "digest": { "$ref": "shared.schema.json#/$defs/digest" },
    "envelope": { "$ref": "shared.schema.json#/$defs/envelope" }
  }
}
```

The first example gains a link; the second keeps none. weir writes
`link: Option<PublishedLink>`, left unwritten where none. `publishes`
gains `link_digest` and `link`, text, nullable, written from the event.
The keeper writes the envelope as `Promoted`'s is written, the base64 of
its canonical JSON, and reads it back checked against its digest: a row
whose envelope reads under another digest, or that holds one of the two
and not the other, is unreadable naming the publish.

The seam's `Publish` gains `link: Option<Envelope>`, `#[serde(default,
skip_serializing_if = "Option::is_none")]`. The keeper holds a publish
once by its component and version as before: a later record of the
same version, with another link or none, answers held and writes
nothing.

- Optional, not required: weir reads an event only once it passes its
  check, so a required `link` would refuse every `Published` event a
  host's store holds from before. An optional property keeps each of
  them valid, and keeps version 1 the version the cloud pins.
- An object of digest and envelope: the digest names the link as
  `Promoted`'s and `Reported`'s do, so a later reader, a promotion's
  cause among them, finds it by digest; the envelope lets a reader check
  the signature from the store alone.

Not taken:

- A required `link`, and a `v1.Published` of a second version: each
  refuses or doubles what the stores hold, where an optional property
  refuses nothing.
- The link's digest alone: a reader could not check the signature from
  the store.
- An event of its own for the link: one act, two events, which a
  reader joins; the decision gives each record's event its claim.

Proposed to Boom as
`a-publishs-link-is-attached-beside-its-index-and-carried-whole-in-its-published-event`
(decisions 2 and 3).

### 4. The serving process's protocol, version 3

`PROTOCOL` becomes 3. A publish crosses the protocol as the seam's
`Publish`, which reads unknown fields without refusal: a process of
version 2 would hold a publish and drop its link. An asker of version 3
that meets one of version 2 answers unreadable naming what it said, as
version 2 did of version 1.

### 5. The answer and the text

`Published::Version` gains `link: Attached`, of kind `link`, the ask's
signer, the envelope's digest and the index. The JSON carries it as
`link`. `timber publish` prints, beneath the version's line and before
its artifacts, `  link by <signer>, envelope <digest>`.

### 6. A rebuild records the link the store holds

`rebuild` reads `claims_of(index)` for each publish it makes and takes
the first envelope, in the store's order, that `Claim::from_envelope`
reads as a link about that index made for the tag's revision; none
where none is. `recorded_publish` compares a held publish with the one
built on every field but the link: equal so, it is held and left as it
is; other, it is refused as before.

- The first in the store's order: two hosts' publishes of one version
  attach two links, and the first attached is the one the first
  publish's record carries, where that publish signed one.
- The link compared apart: a publish recorded before links holds none,
  and a rebuild after its index gained one must not refuse it.

Not taken:

- A rebuild that signs a link where the index carries none: a rebuild
  signs nothing (63), and a link signed by a rebuild would claim a
  landing its host never published.

Proposed to Boom as
`a-rebuild-records-the-first-link-the-store-holds-beside-each-index`.

### 7. The fakes, the suite and the register

The fake keeper keeps each `Publish` as given, the link with it, and
needs no rule of its own. A match on `ClaimKind` in the fakes takes an
arm where it needs one. The publish group gains its link scenarios below
its marker, each citing 7, 11, 78 and 144; the keeper's group its link
scenarios, citing 60, 61 and 63; the record's group its link scenarios,
citing 63 and 144. 144's entry and the `LINK` unit leave the register,
and the test that 144 waits is replaced by one that the publish group
cites it and no entry holds it. 141's reason names the publish's link,
in-toto's Link, among the kinds that move.

Existing tests that count the claims on an index after a publish, or
the signer's calls, take the link: one claim more on the index, one sign
more for a first publish.

## Risks / Trade-offs

- [A link signed under timber's own type departs from 141] → The
  register keeps 141 pending, naming the link; the catalogue unit moves
  it with every kind, and a link signed before stays readable.
- [A host's store holds `Published` events from before] → `link` is
  optional, so each passes its check and reads with no link; a unit test
  opens a store written with the table before its columns and reads its
  publish.
- [A serving process of protocol 2 runs on the host] → Each command
  answers unreadable naming what it said, until the process is started
  again.
- [A signer that fails after the index is put] → The index stands with
  no name, as a publish that stops after its index already leaves it;
  the next publish of the revision ends at the same index and signs the
  link.
- [A version published before this change, published again] → The
  repeat attaches a link, and the keeper's record of the version stays
  as first recorded, with none.

## Migration Plan

1. Land the change; the binary's version stays `0.0.0` on main.
2. On each host, stop the serving process once, so the next asker
   starts one of protocol 3.
3. Rollback: none is planned. The previous binary reads a `Published`
   event with a `link` as unreadable, and no release offers either
   binary.
