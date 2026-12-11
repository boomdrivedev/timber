# Design

## Context

See proposal.md for why. The specs `export-verification` and
`command-line` give what must hold. This design says how.

What exists:

- `timber verify <version>` (`crates/timber/src/commands/verify.rs`,
  `crates/timber-core/src/verify.rs`) checks a version's attestations.
  It binds through the host's bindings file and reads the policy at the
  landed revision. It asks the signer seam
  (`Signer::verify(envelope, signers) -> Made`) which named signer made
  each envelope.
- The signer profiles (`crates/timber/src/profiles/signer/`: `host_key`,
  `kms`, `workflow`) are built verify-only for `status`, and then reach
  no service. A signer's listing (`NamedSigner`) is the policy file's
  `[signers.<id>]` table. The Sigstore instance is the bindings file's
  `[sigstore]` table.
- timber's store holds three kinds of signed step. `v1.Promoted` and
  `v1.Reported` hold `envelope` and `digest`. `v1.Published` holds
  `link.envelope` and `link.digest` where it has a link. `envelope` is
  the base64 of the envelope's canonical JSON, and `digest` is the
  SHA-256 of those bytes (`Envelope::digest`).
- The cloud's store objects build the RFC 9162 tree over each store's
  log (`each-stores-log-is-proved-by-a-hash-tree`). The leaf's form is
  fixed by
  `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`.
  The objects sign each head as a C2SP checkpoint, as a C2SP signed note
  under the key name `boomdrive.dev/<class>/<store id>`. One Ed25519 key
  for each stage signs them
  (`boomdrive-cloud:workers/control-plane/src/store/tree-head.ts`). The
  typed calls give a head as `{size, root, checkpoint}`, an inclusion
  proof as `{leafIndex, size, path}` and a consistency proof as
  `{earlier, later, proof}`, with each hash in lowercase hex. No HTTP
  route serves them, and the cloud has no export yet.
- Boom's judge (`boom:crates/judge`) checks the SSH signature of each
  person's act, against the key that boom's store registered for the
  person, and the act's `read_up_to` against the tree. Its answer for
  each entry is `counted` with a reason in words.
- The sibling change `timbers-verify-runs-in-the-page-as-webassembly`
  builds this check for the page.

## Goals / Non-Goals

**Goals:**

- One check of an export in the core, which takes the export and the
  trusted root as data, opens nothing, and so builds for the page too.
- The family's one leaf, the cloud's checkpoints and proofs read as
  the cloud writes them, with no form of timber's own beside them.
- timber's steps checked as `verify <version>` checks them now, through
  the signer seam, against the signers that the trusted root gives.

**Non-Goals:**

- The build for WebAssembly, and any change to where `git2` sits in
  `timber-core` (the sibling change).
- The signatures on Boom's acts, sluice's run records, Sigstore bundles
  under the control plane's own root, and passkey assertions (see the
  proposal's scope).
- The cloud's writer of the export, and the address that serves the
  stage's head key.
- A streamed read of very large stores: each document is read whole.

## Decisions

### 1. The export is a folder with one JSON document for each store

A store's document is one JSON object. `store` is the store's id, as in
`timber_<drive>`. `class` is its object's class, as in `TimberStore`.
`events` holds its run of events in their order, each as
`{number, parent, name, args, client, session}`, the columns of
LiveStore's `eventlog_7_<store id>`. `heads` holds the text of each
signed head, as the object's `tree_heads.checkpoint` holds it. Where a
document holds them, `before` holds the subtrees before its first
event (decision 4). `consistency` holds `{earlier, later, proof}`, and
`included` holds `{event, size, path}`, each in the form of the
object's typed call. An event may hold more fields, such as `createdAt`,
and the leaf reads none of them. The document may hold no member that
this form does not name, so a misspelt member fails at once and is not
dropped.

- Not taken: one document for the whole drive. Each store is one object
  in the cloud, and each copy syncs one store, so a document for each
  store is what each one can write and the page can hold.
- Not taken: a Sigstore bundle for each event. A store's log is no set
  of claims, and the tree and its heads are what prove it
  (`each-stores-log-is-proved-by-a-hash-tree`).
- Not taken: an archive format such as tar or zip. The page would need
  a reader for it, and a folder of JSON documents is read the same way
  in the page and on the command line.

This makes the export's form timber's, as
`a-drives-export-is-verified-by-timbers-verify` asks. It is proposed to
Boom as a decision (task 5.1), so the cloud's writer cites it.

### 2. The check is one module of `timber-core`, pure but for the signer seam

`crates/timber-core/src/export.rs` holds the form (serde types, with
`deny_unknown_fields` on the document) and the check. It has one entry
point, `verify_export(signers, given, export, heads) -> ExportVerified`.
Here `signers` is the signer profiles bound verify-only, `given` is the
trusted root's `NamedSigner`s, `export` is the documents read, each
either read or the words why it was not, and `heads` is the given head
keys. The module uses `timber-seams` and pure crates alone: no `git2`,
no store, no file and no clock. The binary reads the folder and the
trusted root and renders the answer, so the command asks the core one
question (`each-command-calls-the-one-core-and-renders-its-answer`).

- Not taken: `timber-seams`. It holds the seams' contracts and their
  forms, and no check.
- Not taken: a sixth crate. timber's code takes sluice's five crates
  (`the-scaffold-is-sluices-and-the-binary-names-its-revision`). The
  sibling change decides how the page builds this module. The module
  takes nothing of `git2`, so it can move unchanged.

### 3. The leaf and the tree are timber's own few lines, held to the claim's vectors

The leaf is the SHA-256 of `0x00` and the RFC 8785 JSON
(`serde_json_canonicalizer`) of `{args, client, name, number, parent,
session}`. `args` is the lowercase hex SHA-256 of the arguments' RFC 8785
JSON, or of `null`. A node is the SHA-256 of `0x01`, the left and the
right (`tlog_tiles::record_hash`, `tlog_tiles::node_hash`). The check
keeps the tree's right edge as it reads the events, and reads the root
at each size from the edge. It gives every root that a head names in
one pass.

- Not taken: Boom's judge's `tree` module. It would bring Boom's judge,
  with `jsonschema` and its own pins of weir's crates, into timber for
  forty lines. The claim alone fixes the leaf, and each copy computes it
  as written there. The tests hold timber to the claim's example and to
  the cloud's committed vectors, as Boom and the cloud are held.

### 4. Events from a snapshot start from their subtrees

A document whose events begin at event `k + 1` holds `before`. This is
the root of each perfect subtree of the first `k` leaves, the largest
first, the hashes that RFC 9162 splits `k` into. The check folds them
into the root at size `k`. The chain holds only where a signed head at
size `k` has that root. The check then pushes the held events onto that
edge. A page's copy starts from the cloud's newest snapshot, and the
cloud keeps the signed head at that cut
(`compaction-moves-old-events-to-the-archive`), so it can give
`before` from its `tree_nodes`.

- Not taken: an inclusion proof for each held event. It costs a proof
  for each event, and the edge does the same with one hash for each
  level.
- Not taken: every export from event 1. A customer's export can do
  this, since the cloud answers a pull below its live log from the
  archive. The page's copy cannot.

### 5. Heads and proofs are read with Azul's crates

The check reads each head with `signed_note::Note::from_bytes` and then
`tlog_tiles::Checkpoint::from_bytes` on the note's text. It requires
the checkpoint's origin to be `boomdrive.dev/<class>/<store>` of its
document. It verifies the note with a `signed_note::StandardVerifier`
for each given head key. The trusted root gives each stage's head key
as its 32-byte Ed25519 public key in base64. The check makes that key's
verifier key for each origin with
`signed_note::new_ed25519_verifier_key(origin, key)`, since the cloud
signs every origin with one key for each stage, under that origin's
key name. It holds a head's root to the computed root where the run
gives its size (decision 4). It checks a head that the run does not
give with `tlog_tiles::check_tree` against a head that holds, either
way round. It checks each event in `included` with
`tlog_tiles::check_record` against a head that holds at its `size`.
Both crates are pinned at `=0.2.0`. Their proofs are RFC 6962's audit
path and consistency proof, which RFC 9162 keeps.

- Not taken: a verifier key for each origin in the trusted root. A
  drive has a store for each tool, and each new store would need a new
  line, although one key signs them all.
- Not taken: timber's own parser of signed notes and checkpoints. The
  decision `verify-a-drives-export-with-timbers-open-verifier` names
  Azul's crates for this.

### 6. The trusted root is a TOML file in the forms timber already reads

```toml
[heads]
keys = ["fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0+I="]

[signers.main]
workflow = "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main"
kinds = ["promotion", "link"]

[signers.ops]
ssh = "ssh-ed25519 AAAA… ops"
kinds = ["promotion", "report"]

# Left out, [sigstore] is Sigstore's public-good instance. Another
# instance takes the bindings file's form:
# [sigstore]
# root = "~/.config/timber/sigstore/trusted_root.json"
# signing = "~/.config/timber/sigstore/signing_config.json"
```

The binary reads `[signers.<id>]` with the policy file's own reader of
that table, and `[sigstore]` with the bindings file's own reader, which
takes both `root` and `signing`. Left out, the instance is Sigstore's
public-good one. It then builds the signer profiles verify-only, as
`status` builds them. A verifier takes its signers from what it is
given, never from what it checks (142; weir 115), so the export carries
no signer of its own.

- Not taken: signers read from each `v1.Declared` event. The event
  names no signer, and a listing inside the export would vouch for
  itself.

The form is proposed to Boom with decision 1 (task 5.1).

### 7. A step is held where its digests match and a given signer made it

For each `v1.Promoted`, `v1.Reported` and linked `v1.Published` event of
a `TimberStore` document, the check decodes `envelope`. It holds the
SHA-256 of those bytes to `digest`, and parses the envelope and its
statement as `verify <version>` does. It holds the claim's subject to
the event's `index`. It holds a promotion's `predecessor` to an earlier
`v1.Promoted` event of the same repository, component and channel. It
then asks each bound signer profile `verify(envelope, given)`. It tells
the step as made by the signer that answers, expired where that
signer's identity has expired (81). It fails the step where no profile
finds a given signer, or where the signer's `kinds` lack the claim's
kind. The check for each event of another class is no check: the
answer says, for that store, that its steps are not checked here.

- Not taken: checking Boom's acts here with timber's own SSH signature
  code. Boom's judge owns that check, and a second copy would drift from
  it. A later change calls Boom's judge once it answers whether a
  signature holds apart from whether its rules count the act.

### 8. The answer has one part for each store, and the exit is the worst part

`ExportVerified` lists each store with its own answer, in the order of
the documents' file names. Each store holds `chain`
(holds, or fails at an event), `heads` (each holds, is unproved, or
fails, with its size), `included` (each holds or fails) and `steps`
(each made by a signer, failed with why, or not checked here). A
document that does not read is that store's unreadable answer. The
binary prints a line for each store and an indented line for each check
that does not hold. `--json` prints the answer whole. The exit is the
worst part, as `timber follow` exits: 0 where the export holds, 1 where
a check fails or a head is unproved, 3 where a document or the trusted
root does not read, and 4 where the folder is absent or holds no
document.

### 9. The command takes `--export` and `--trust` in place of a version

`VerifyArgs.version` becomes optional. `--export <folder>` and
`--trust <file>` are taken together and conflict with the version,
`--component`, `--branch` and `--policy`, so clap answers exit 2 for any
mix. `run` takes the export's path before it binds, so the export mode
never reads the bindings file. `verify <version>` keeps its
requirement as it stands.

## Risks / Trade-offs

- [The cloud writes no export yet, and the form may meet the writer's
  needs late] → The form is timber's and is proposed to Boom as a
  decision. The cloud's writer cites it, and a member that the writer
  needs is a new version of the decision and of this form.
- [Three copies compute the leaf, the cloud's, Boom's and timber's] →
  Each is held to the claim's example, and timber also to the cloud's
  committed verifier-key vector. A copy that drifts fails its own
  tests.
- [`tlog_tiles` and `signed_note` are young crates] → They are pinned
  exactly. Tests hold them to the signed note's reference example and to
  the cloud's vectors, and a proof is tested both holding and with one
  hash changed.
- [`git2` keeps `timber-core` off `wasm32-unknown-unknown`] → The module
  uses none of it. The sibling change builds it for the page, and may
  move it unchanged.
- [Boom's acts are told as not checked] → The answer says so for that
  store and never says that they hold. The need for a typed answer from
  Boom's judge is told to the conductor.
- [A large store's document is read whole] → A drive's store holds
  10,000 events before a snapshot. A whole archive is read once, which
  is acceptable for a command run by hand.

## Migration Plan

Nothing migrates. `timber verify <version>` is unchanged. The export
mode is new, and no export exists until the cloud writes one in this
form.

## Open Questions

- The address that will serve the stage's head key, and the form it
  serves the key in. The trusted root takes the raw key in base64, which
  any such form gives.
