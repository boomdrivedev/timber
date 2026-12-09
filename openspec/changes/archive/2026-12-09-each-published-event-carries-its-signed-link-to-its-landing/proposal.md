# Proposal

## Why

Every publish signs a link to its landing, and timber keeps it: the link
names the version's index, the landed revision and the digest of each
signed verdict the landing recorded
(`every-publish-signs-a-link-to-its-landing`, 144). Each record of
timber's for a drive is an event of its store that carries its signed
claim whole, so a reader checks its signature from the store
(`timbers-records-are-events-of-its-store-for-each-drive`). The code
signs no link, and the `Published` event carries no envelope, so no
reader can check a version's publish, the hop from a version back to its
landing, from timber's store alone.

Sources: `timbers-records-are-events-of-its-store-for-each-drive@233a48d14ae4`,
`every-publish-signs-a-link-to-its-landing@2ff4ee0a25e2`.

## What Changes

- **A link is a kind of claim.** The claim kinds gain `link`: a claim
  about a version's index, made for the landed revision, with no build,
  whose body names the digest of each verdict the landing recorded for
  that revision, in the landing's order, none where it recorded none. A
  signer may be listed for it and a policy may require it, as for a
  report. It is written under timber's own predicate type, as every kind
  is until the catalogued kinds move.
- **Each publish signs its link.** Once a version's index is put and the
  publisher's layout policy attached, and before any artifact's name or
  the version's name is made, the publish signs the link in the identity
  of the party that runs it and attaches it beside the index. A repeat
  publish signs none where the index carries a link of its signer with
  the same body, and signs and attaches one where it carries none.
- **The `Published` event carries the link whole.** `schema/v1/Published`
  gains `link`, the link's envelope as signed with its digest. It is
  optional: an event written before reads as written, and a rebuilt
  publish of an index that carries no link holds none. The `publishes`
  table keeps the link's digest and envelope, and the keeper answers
  each publish with its link, checked against its digest.
- **The answer names the link.** `timber publish` prints the link
  beneath each version's line, and `--json` carries it as `link` with
  its kind, signer, envelope digest and the index it is attached to.
- **A rebuild carries the link the store holds.** `timber rebuild`
  records each publish with the first link the store holds beside its
  index that names the tag's revision, and compares a publish the keeper
  holds apart from its link.
- The serving process's protocol carries a publish's link, as its
  version 3.
- Clause 144 leaves the register, cited by the publish group; 141 stays
  pending, its reason naming the link among the kinds that move.

Out of scope, each waiting on a later change:

- The catalogued kind for the link, in-toto's Link, which the unit
  `every-claim-takes-the-catalogued-kind-that-carries-it` takes with
  every other kind once the signer seam writes a catalogue's own
  predicate layout (141).
- A signature over the `Declared` event: a link is a claim about a
  version's index, and a policy names no index. A change of its own
  signs the policy event.
- A promotion's cause naming the publish's link by its digest, the hop
  the lineage gives a promotion (`the-links-of-the-lineage`); the cause
  names the publish by its revision and index until then.
- The cloud's side: its pin of timber's version 1 with the link, in
  boomdrive-cloud's unit `the-cloud-keeps-each-drives-timber-store`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `seam-contracts`: the link as a kind of claim, and the keeper's
  publish carrying its link whole.
- `publishing`: each publish signs its link, attaches it beside the
  index before the names move, signs none twice, and answers it.
- `drive-store`: the `Published` event's optional `link` and the
  `publishes` table's link.
- `host-record`: an entry holds its link, and a rebuild carries the link
  the store holds beside each index.
- `command-line`: publish prints each version's link.
- `conformance-suite`: the publish group and the keeper's group hold the
  link, and 144 leaves the register.

## Impact

- Code: `timber-seams` (`ClaimKind::Link`, the link's body, `Publish`'s
  `link`), `timber-core` (the publish's link, its answer, the rebuild's
  read of the link), `timber-fakes` where a match on the kinds needs an
  arm, `timber-conformance` (the publish, keeper and record groups, the
  register), and `timber` (the generated `v1::Published`, the
  `publishes` table, the keeper's record and read, the protocol's
  version 3, the policy file's kinds, publish's text).
- Files: `schema/v1/Published.schema.json`, the generated Rust under
  `crates/timber/src/profiles/ledger/drive/events/`, the policy file's
  snapshot of a kind there is not, and the site's
  `guides/integrations/ledgers.mdx`, `guides/integrations/signers.mdx`
  and `how-it-works.mdx`.
- Stores: each version published carries one more claim beside its
  index, which `timber copy` carries with the index.
- Hosts: a serving process of protocol version 2 answers no command of
  this change until it is started again; a drive's store takes the
  `publishes` table's new columns at its next opening.
- boomdrive-cloud: pins `v1.Published` with its `link`, with the rest of
  timber's version 1, which no cloud speaks yet.
