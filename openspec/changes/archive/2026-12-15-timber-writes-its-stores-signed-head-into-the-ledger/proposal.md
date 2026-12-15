# Proposal

## Why

Each tool writes its store's signed head into its trust domain's ledger
after each signed act and each hour that the head moved, so the ledger
orders every act against every key event and anchors every store
(`each-store-writes-its-signed-head-into-the-ledger@60e1bff1b9eb`,
`each-account-has-one-ledger-of-its-keys-and-its-stores-heads@89231d1144ef`).
The bolt's two units before this one made the host's local trust domain,
its ledger `ledger_local` and each machine's keys. timber writes no head
yet, so an agent that rewrites timber's store on the host leaves no
trace, and no act of timber can be ordered against a revocation.

## What Changes

- **A head after each write.** After each write to timber's store for a
  drive, a publish, a report, a promotion, an approval (a member's
  signed move), a refusal or a declared policy, timber writes the
  store's head into the host's ledger: its size, the number of its log's
  events, and its tree's root over each event's leaf in the family's one
  form. A head that the ledger already holds for the store is not
  written again. Since the store moves only by a write of timber's, no
  hour passes in which its head moved and the ledger did not take it,
  and no timer runs.
- **Each head is a `v1.HeadWritten`.** timber writes the published
  event of version 1, which the pinned set marks stable, with no event
  of its own. `v1.HourlyHeadWritten` is the store's object's in the
  cloud: its drive is never `local`, no client pushes it, and the
  cloud's join of a host's ledger takes no version 1 event but
  `v1.HeadWritten`.
- **Signed by the host's machine principal.** The checkpoint is a C2SP
  checkpoint in a C2SP signed note, under the origin
  `boomdrive.dev/timber/<drive>`, and `boomdrive.dev/timber/local/<host>`
  for the drive `local`, signed by the host's signer, the key that
  `[signing]` names or the given host key, where its public half is a
  standing `ssh-ed25519` key of a machine of the domain
  (`only-an-owner-adds-or-revokes-a-machines-key@fda3597b1d44`). A head
  that no machine's key signs is not written, and the act's answer
  says which key an owner adds with `timber keys add --machine`.
- **The host named before its first attach.** A head's `host` is
  `hst-` and the first 32 hexadecimal digits of the SHA-256 of the
  signing key's public half, the form in which the cloud names a host by
  its key, since the host's ledger takes heads only before the host's
  first attach and no cloud id exists then.
- **Nothing after the host's attach.** The host's ledger takes no head
  once an account's `host.toml` is on the host: its earliest attach
  froze it
  (`a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen@140ba14943e6`).
- **The act stands.** A head that cannot be written leaves the act as
  recorded; the act's answer carries a warning that says why, and the
  next write writes the head that covers it. A host with no trust
  domain writes no head and says nothing.
- **The ledger reads its heads.** The core counts a head entry where
  its checkpoint is a signed note of its store's origin with its size
  and root, signed by a standing machine key at its place; `timber
  keys` lists no head.
- **`timber ledger stores`.** It lists each store whose head the ledger
  holds: the store, its drive, the newest head's size and root, its
  entry, when it was written and the machine that signed it, and each
  head that counts for nothing with why; as JSON on request.
- **`timber promote` and `timber rebuild` bind the host's signer** to
  sign their store's head alone, and sign no claim.

Out of scope:

- An account's ledger: a store that syncs, whose head after a signed act
  a host pushes into `ledger_<account>` and whose hourly head the
  cloud's object writes, and a host that has attached. They wait on
  the later change of timber that reads and writes the host's synced
  copy of an account's ledger.
- A local domain that joins an account: the join's pages, its mapping
  and the frozen ledger. They wait on that join's change of timber,
  after boomdrive-cloud's `a-local-trust-domain-joins-an-account` bolt.
- A head signed by a machine's key in a key service, or by a workflow
  identity. A C2SP signed note is signed by an Ed25519 key, and a KMS
  machine key is `ecdsa-sha2-nistp256`. It waits on a later change.
- An act that counts for good once its head is in the ledger before any
  revocation
  (`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation@efe950d61624`).
  It comes with the change that checks an act's signer against the
  ledger.
- The anchoring of the local ledger's own head in a public log or at
  its git remote, and a head's check in a drive's export by `timber
  verify`.
- The serving process's lead of `ledger_local`. The command that makes
  an act writes its head, so no command asks it of the serving process.

## Capabilities

### New Capabilities

- `store-heads`: timber's store's signed head in the host's trust
  domain's ledger: when it is written, its event, its checkpoint and
  origin, its signer and host, the cases that write none, its count in
  the ledger, and `timber ledger stores`.

### Modified Capabilities

- `seam-contracts`: the drive store answers its tree; the signer
  answers the key it signs a note with and signs a note; the types of
  the trust domain's ledger hold a store's head.
- `seam-fakes`: the fake drive store answers its tree, the fake signer
  signs a note, and the fake ledger of a trust domain holds a head.
- `domain-ledger`: the ledger takes a store's head, held only from its
  read to its append, and refuses one after the host's attach.
- `host-key-signer`: the host key signs a C2SP note, and a sign of a
  note makes no key.
- `host-bindings`: every command that writes the drive's store binds
  the host's signer to sign its head; promote binds it for that alone.
- `command-line`: promote signs nothing but its store's head.
- `principal-keys`: `timber keys` passes over each store's head.

## Impact

- Seams: `crates/timber-seams/src/domain.rs` (`StoreHead`, `Tree`,
  `KeyEvent::Head`), `crates/timber-seams/src/signer.rs` (`note_key`,
  `sign_note`), and one operation, `tree`, of the drive store's seam,
  `crates/timber-seams/src/ledger.rs` in the bolt, which main moved to
  `drive_store.rs`.
- Verifier: `crates/timber-verify/src/export.rs`, the tree's root over
  leaves made public, and the checkpoint's text.
- Core: a new `crates/timber-core/src/heads.rs`, called after each write
  in `publish.rs`, `apply.rs`, `ledger.rs`, `refused.rs` and
  `record.rs`; `crates/timber-core/src/domain.rs`, the read of a head.
- Profiles: `crates/timber/src/profiles/domain/` (map, per-call holding,
  the refusal after attach), `crates/timber/src/profiles/ledger/drive/`
  (the tree, the protocol's version), `crates/timber/src/profiles/signer/`
  (the host key's note).
- Bindings and commands: `crates/timber/src/bindings/mod.rs`, a new
  `crates/timber/src/commands/ledger.rs`, and each act's answer.
- Fakes and conformance: `crates/timber-fakes/`, `crates/timber-conformance/`.
- Docs: `README.md`, `site/src/content/docs/guides/integrations/signers.mdx`.
- No event, store or schema of timber's own changes. A rollback leaves
  each head in the ledger, which a build without this change reads as
  an event it counts for nothing.
