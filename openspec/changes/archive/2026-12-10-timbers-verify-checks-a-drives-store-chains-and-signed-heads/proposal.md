# Proposal

## Why

A customer verifies their drive's export with timber's open `verify`
alone, and the export is in the form that `verify` reads
(`a-drives-export-is-verified-by-timbers-verify`,
`verify-a-drives-export-with-timbers-open-verifier`). The page checks
each link and each signature of a history with that same checker
(`the-page-checks-each-link-of-a-history-as-it-opens`). Today
`timber verify` checks only a version's attestations: it reads the
policy from the landed history and the claims from the bound store. It
reads no export, no store's log and no tree head, and no form of an
export exists. Each store's object now keeps an RFC 9162 tree over its
log and signs each head as a C2SP checkpoint
(`each-stores-log-is-proved-by-a-hash-tree`), so a verifier can check a
store's log with no call to any service (142; weir 115).

Sources: `a-drives-export-is-verified-by-timbers-verify@7cfe22fa97ee`,
`the-page-checks-each-link-of-a-history-as-it-opens@2629b3853068`.

## What Changes

- **The export's form is timber's.** A drive's export is a folder that
  holds one JSON document for each store of the drive. A document names
  the store and its object's class, and holds the store's events in
  their order, the store's signed heads, and the proofs that tie the
  heads and any event held alone to them.
- **`timber verify --export <folder> --trust <file>`.** A new mode of
  `verify` reads an export and a trusted root, and binds nothing else:
  no bindings file, no store, no landing, no policy and no service. The
  trusted root names the keys that sign tree heads and the signers that
  sign steps.
- **Each store's chain.** For each store, `verify` checks that the
  events are numbered without a gap and that each names the event before
  it. It computes each event's leaf in the form that
  `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`
  fixes, and builds the tree over the leaves.
- **The cloud's signed tree heads, with their proofs.** `verify` checks
  that each head is a checkpoint of its own store's origin, and that it
  is signed by a key that the trusted root gives. It checks that the
  head's root is the tree's root at that size. Where the events do not
  give a head's size, a consistency proof must tie that head to a head
  that holds. An event held alone needs an inclusion proof in a head
  that holds.
- **Each signature on a step.** For timber's own steps, a promotion, a
  report and a publish's link, `verify` checks the envelope's digest
  against the digest that the event names. It checks the claim's
  subject against the index that the event names. It then asks which
  signer that the trusted root gives made the signature, as it does for
  a version's attestations.
- **One answer for each store, and one exit.** `verify` answers for
  each store whether its chain holds, each head, and each step. It names
  each event, head or step that fails. It exits 0 where every check
  holds and 1 where one fails. It exits 3 where it cannot read a
  document or the trusted root, and 4 where the folder holds no store.
- **The checks read only what they are given.** The core's check takes
  the export and the trusted root as data and opens nothing. The page
  can thus run the same code.

Out of scope, each waiting on a later change:

- Running these checks in the page as WebAssembly: the change
  `timbers-verify-runs-in-the-page-as-webassembly`, in the same bolt.
- The signatures on Boom's acts. Boom's judge owns the check of a
  person's SSH signature, the key that the store registered for them,
  and the act's `read_up_to`. Its answer for each entry is only "counts"
  or "refused, with words", so `verify` cannot tell a signature that
  fails from an act that Boom's rules refuse. This waits on a change in
  boom that gives the result of that check in a typed form. timber's
  `verify` then calls Boom's judge for the boom store and keeps no copy
  of that check.
- The cloud's writer of the export in this form, and a public address
  for the key that signs tree heads. Both belong to boomdrive-cloud,
  whose export does not exist yet.
- The proofs that put each store's head into the control plane's
  transparency log, and its anchor in a public log
  (`the-chain-head-is-anchored-in-a-public-log`). These wait on that
  log.
- Sigstore bundles under the control plane's own trusted root, and
  passkey assertions (142): no store event carries either yet.
- sluice's signed run records, which sluice keeps in git and not in its
  store.

## Capabilities

### New Capabilities

- `export-verification`: `timber verify`'s check of a drive's export
  under a trusted root that it is given. It covers the export's form,
  each store's chain of events, the signed tree heads and their proofs,
  the signatures on timber's steps, and the answer.

### Modified Capabilities

- `command-line`: `timber verify --export <folder> --trust <file>`
  takes no version, binds nothing but what it is given, and exits by
  the worst of its stores' answers.

## Impact

- Code: a new module of `timber-core` for the export's form and its
  checks. The `timber` binary's `verify` command gains the export mode,
  reads the trusted root, and builds verify-only signer profiles from
  it. The core asks the signer seam as `verify` does now.
- Dependencies: the Azul crates `tlog_tiles` (checkpoints, inclusion
  and consistency proofs) and `signed_note` (the C2SP signed note and
  its Ed25519 signature), and `serde_json_canonicalizer` (RFC 8785).
  Each is pure Rust and calls no service.
- Specs: the new `export-verification`, and `command-line`.
- Site: `site/src/content/docs/how-it-works.mdx` says how to verify a
  drive's export, and gives the trusted root's form.
- Boom: the design's decisions go to Boom as proposed claims, to be
  accepted by the person.
