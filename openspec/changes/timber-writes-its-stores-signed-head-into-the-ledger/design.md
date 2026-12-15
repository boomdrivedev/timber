# Design

## Context

See proposal.md for why. The design rests on these claims:

- `each-store-writes-its-signed-head-into-the-ledger@60e1bff1b9eb`, `each-account-has-one-ledger-of-its-keys-and-its-stores-heads@89231d1144ef` and `ledger@bd1e88a8e3d3`: each tool writes its store's signed head into its trust domain's ledger after each signed act and each hour that the head moved; the tool writes the hourly head where the store stays on its host.
- `a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen@140ba14943e6`: the host's own ledger takes no entry after its earliest attach.
- `only-an-owner-adds-or-revokes-a-machines-key@fda3597b1d44` and `principal@39275bcf038b`: a machine's key signs only for its machine, and a principal is named by the leaf of its first key event.
- `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments` and `each-stores-log-is-proved-by-a-hash-tree@2f243ef0d07d`: a store's tree, its leaves and its root.
- `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320` and `each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`: timber writes only events of the pinned published set that it marks stable.
- Proposed, waiting on the person: `a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema@8a201d4123f0`, and boomdrive-design's naming ruling of 2026-12-13 that the trust domain's ledger is the module `domain` of each crate, with `StoreHead` among its types, which the bolt's units build on.

The planner's answer of 2026-12-15 to this stage set the way: the bolt's two earlier units built the ledger's foundation, and this change adds the store's head, signed by the host's machine principal, plus `timber ledger stores`, with the ledger's version 1 events as published. It named `v1.HourlyHeadWritten` for the hourly head. Decision 2 departs from that one word, for the reasons it gives.

What stands in the bolt at `db13ffbe`:

| Part | Where |
|---|---|
| The pinned published set at `24b8acb5`, whose `stores/ledger/marks.json` marks versions 1 and 2 stable | `devenv.yaml`, `devenv.lock`, `TIMBER_PUBLISHED_SCHEMAS` |
| The generated `v1.HeadWritten` and `v1.HourlyHeadWritten`, which the store already materializes and nothing writes | `crates/timber/src/profiles/domain/events/v1.rs` |
| The seam `Ledger` with `entries` and `append(after, event)`, `Entry`, `Head`, `KeyEvent` (with `Unmapped`), `Principal` | `crates/timber-seams/src/domain.rs` |
| `LocalLedger`, `ledger_local` opened alone and held from its first read to its last append, waiting 30 seconds; the map, which answers every version 1 event as `Unmapped` | `crates/timber/src/profiles/domain/` |
| The core's `read` of the domain, each principal with its standing keys, and each entry that counts for nothing | `crates/timber-core/src/domain.rs` |
| `timber keys`, `timber init` | `crates/timber/src/commands/keys.rs`, `init.rs` |
| The fake ledger of a trust domain, `FakeDomainLedger` | `crates/timber-fakes/src/domain.rs` |
| The drive store's seam, its one commit reached by `record` and `append`, answered over its socket at protocol 4 | `crates/timber-seams/src/ledger.rs`, `crates/timber/src/profiles/ledger/drive/` |
| The tree's leaf and the RFC 9162 fold, private, in the check of a drive's export | `crates/timber-verify/src/export.rs` (`leaf`, `Edge`, `read_head`) |
| The host key signer, signing claims in `timber-claim`; the given host key at `timber/host/signing.key` | `crates/timber/src/profiles/signer/` |

main has moved the drive store's seam to `crates/timber-seams/src/drive_store.rs`, its trait to `DriveStore` and its profile to `crates/timber/src/profiles/drive_store/drive/`, at protocol 7 on `drive-store.sock`, and the bolt has not taken main yet.

## Goals / Non-Goals

**Goals:**

- Every write to timber's store on a host of a local trust domain leaves the store's head in the host's ledger, signed by the host's machine key, in the cloud's published event, so that the cloud's join takes the host's ledger as it is.
- The writer and every reader compute a store's tree alike, by one function.

**Non-Goals:**

- A ledger event of timber's own, or an event the pinned set does not mark stable.
- A timer, or a process that outlives its command.
- Any change to timber's store's own schema or events.

## Decisions

### 1. The change builds on the bolt as it stands

The apply's first task checks each part of the table above at the branch's head. Where a part landed under another name, the apply builds on it under that name, the drive store's seam among them should the bolt take main first. Where a part is missing, the apply stops short with `flume needs` naming it.

### 2. Each head is a `v1.HeadWritten`, written after each write

timber writes every head as `v1.HeadWritten`, after each write to its store for a drive: each `record` that commits, a publish, a report, a refusal or a declared policy, and each `append` of a promotion, the policy's move or a member's signed move. It writes none where the ledger holds a head of that store and drive at that size or larger, so a write that commits nothing writes nothing.

timber's store moves only by timber's writes, and each write leaves its head in the ledger, so no hour passes in which the head moved and the ledger did not take it, and the hourly head of the claim is never due.

- Not taken: `v1.HourlyHeadWritten` for the hourly head, as the planner's answer named it. The published event is the store's object's in the cloud: "which no client pushes", its drive "a drive the cloud keeps, never `local`", and no `host`. The cloud's ledger refuses a client's push of it, since only `writeHourlyHead` of a store's object writes it. The cloud's join of a host's ledger, on boomdrive-cloud's `bolt/a-local-trust-domain-joins-an-account`, refuses a page whose version 1 entry is not `v1.HeadWritten`, and calls that event "a store's signed head, as each store writes its head into the host's ledger each hour". A host's ledger that held `v1.HourlyHeadWritten` could never join.
- Not taken: a head after signed acts alone, and an hourly head from a timer in the serving process. The serving process ends after ten idle minutes and runs no timer, so a head due at an hour's end would have no writer.
- Not taken: an hourly head written by the next command that opens the store. An hour could pass with the head moved and out of the ledger for as long as no command runs.

### 3. The drive store answers its tree, by the verifier's fold

The drive store's seam gains one operation, `tree`, answering `Tree { store, drive, size, root }`, absent for a store whose log holds no event. Its profile reads the log of the open store, in order, through weir-resident's leader, and folds each event's leaf, `timber_verify::export::leaf`, by the RFC 9162 fold that the check of a drive's export uses. `crates/timber-verify/src/export.rs` makes that fold public as one function over leaves, `tree_root`, so the writer and the verifier compute one root.

The drive store's protocol gains the ask `Tree` and moves one version, so a command and a serving process of different builds refuse each other as before.

This is the change's one touch of the drive store's seam and profile. `Tree` lives in `timber_seams::domain`, beside `StoreHead`.

- Not taken: a table of leaves that the store's materializer fills. It changes timber's store, which the cloud's `TimberStore` materializes too, for a read that one fold of the log answers.
- Not taken: the domain's profile opening timber's store itself. The drive store's profile is the one that holds the store, and a serving process may lead it.

### 4. The checkpoint is a C2SP checkpoint in a signed note of the head's own origin

The checkpoint's text is `<origin>\n<size>\n<base64 root>\n`, signed as a C2SP signed note with one Ed25519 signature under the key name that is the origin. The origin is `boomdrive.dev/timber/<drive>`, and `boomdrive.dev/timber/local/<host>` for the drive `local`, which every host has. These are the forms of the published `v1.HeadWritten`'s examples, `boomdrive.dev/boom/<drive>` and `boomdrive.dev/sluice/local/<host>`.

`timber-verify` gains the one function that writes a checkpoint's text from an origin, a size and a root, which `read_head` reads back.

- Not taken: `boomdrive.dev/TimberStore/timber_<drive>`, the cloud's origin for the store's object. The check of a drive's export reads a head of that origin as signed by a head key of the trusted root, so a host's head under it would read as the cloud's.

### 5. The host's signer signs the note, as a machine of the domain

The signer seam gains two operations:

- `note_key(identity)`: the public half, in OpenSSH's form, of the key that signs a note as `identity`, read at the moment of use, and absent where none is at hand.
- `sign_note(identity, text)`: `text` as a C2SP signed note with one Ed25519 signature under the key name of its first line.

The host key profile answers both from its key file: an `ssh-ed25519` key, the key hash the first four bytes of the SHA-256 of the name, a newline, the byte 1 and the key's 32 bytes, as `signed_note` writes it. The given host key is never made for a note. Every other profile refuses, by the seam's default, naming its key's kind: a key service's key is `ecdsa-sha2-nistp256`, and a C2SP note's signature is Ed25519.

The core takes the machine whose standing key is `note_key`'s answer, from the domain's `read`. Where no machine of the domain holds that key standing, no head is written, and the act's answer warns with the key's fingerprint and `timber keys add --machine <name> --ssh-key <public half> --key <owner key>`.

- Not taken: the host's attach key, which weir holds for the cloud. No host of a local domain has one, and `weir-attach` signs nothing for a tool.
- Not taken: a head signed by a key the ledger does not hold. No reader could tell which machine wrote it.

### 6. A head names its host by its signing key

A head's `host` is `hst-` and the first 32 lowercase hexadecimal digits of the SHA-256 of the 32 bytes of the signing key's public half: weir's `host_id_of` and the cloud's formula for a host's id, applied to the machine key. The host's ledger takes a head only before the host's first attach (decision 8), when the host has no id from the cloud, and the published event requires `host` in the form `^hst-[0-9a-f]{32}$`. The cloud's join checks only that form. The id is a function of the key alone, so it needs no file and changes with the key that signs.

- Not taken: the id of an account's `host.toml`. No head is written on a host that holds one.
- Not taken: a new event without `host`, asked of the cloud first. `v1.HeadWritten` takes every field a host's head has, and a well-formed id costs no change of the cloud.

### 7. The core writes the head after each write

A new core module, `crates/timber-core/src/heads.rs`, holds `write(seams, identity, at)`, and `after(seams)`, which each write of the drive store calls once after it commits: in `publish.rs` (the policy and the publish), `apply.rs` (the report), `ledger.rs` (each append, the signed move's and the walked chain's), `refused.rs` and `record.rs` (rebuild's records). `write` answers the head written, nothing, or a warning. The binding's `heads` (`timber_seams::domain::Heads`) give `after` the host's signer of a head, held apart from the signers a claim is signed by, and the identity it signs as, none where the binding binds no signer for one, and the binding's clock, which stamps each head, since the core reads no clock; they keep each warning of the act's writes once, in order, so a write deep in an act, a refusal's record among them, needs no answer of its own to carry it. The act's command renders them beside its answer, `warning: the head of timber_<drive> is not in the ledger: <why>`, and no exit changes.

The order of its steps puts each cheap check before a key is read:

1. Read the domain's entries. No domain, no first entry that counts: nothing, no warning.
2. Ask the drive store's `tree`. Absent, or a size the ledger's last counted head of the store and drive reaches: nothing.
3. Ask `note_key` as the binding's signer, and find the machine whose standing key it is: else a warning (decision 5).
4. Make the host (decision 6), the origin and the checkpoint's text (decision 4), and ask `sign_note`.
5. Append the `StoreHead` after the head read in step 1. Where the ledger moved, read it again and write once more from step 2; where it moved again, warn. Where the ledger refuses after an attach (decision 8), warn.

### 8. The ledger: the event, its holding and the attach

- **The event.** `KeyEvent` gains `Head(StoreHead)`, with `store`, `drive`, `host`, `size`, `root`, `checkpoint` and `at`. The map writes it as `v1.HeadWritten` and reads every `v1.HeadWritten` back as it, leaving `v1.HourlyHeadWritten` and the other version 1 events `Unmapped`.
- **Held only from read to append.** The binding gives an act's core a `LocalLedger` that opens `ledger_local` for each read and each append and shuts it once each answers, waiting 30 seconds as now, so a head's write holds it only from its read to its append, and the seam needs no operation to let it go at the end of a write that appends nothing. The append is taken only after the head read, so a writer between the two is refused and the core reads again (decision 7). `timber init` and `timber keys` keep holding it from their first read to their last append, so a touch is never lost to a head.
- **No store made by a read.** A read on a host whose state folder holds no `stores/ledger_local/` answers no entry and makes no folder; only an append makes the store.
- **The attach.** An append of a head is refused where an account's `host.toml` is in flume's configuration folder, read as the drive store's profile reads it, naming the file. Key events are the join's change to refuse.

### 9. The core counts each head, and `timber keys` passes over them

`read` counts a `Head` entry where its checkpoint reads, by `read_head`, as a signed note of its store's origin whose size and root are the entry's, signed under a key that stands for a machine at the entry's place; it holds each store and drive's newest counted head. Any other head counts for nothing, with why, among the domain's heads alone. A head changes no principal's key events. `timber keys` lists no head, counted or not.

### 10. `timber ledger stores`

`crates/timber/src/commands/ledger.rs` holds `timber ledger stores [--json]`. Like `timber keys`, it binds nothing, opens `ledger_local` itself, and answers absent naming `timber init`, exit 4, where the ledger holds no entry.

```console
$ timber ledger stores
domain local sha256:9be0c2…
timber  local  size 12  root bQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=  entry 7  2026-12-15T10:00:00Z  deneb
timber  d1     size 3   root 8KC60fL2sp05/U+C5fErQgdgMwvlNyE+O/SIP4pd1lY=  entry 9  2026-12-15T10:05:00Z  deneb
entry 8 counts for nothing: its checkpoint is signed by no machine's standing key
```

```json
{"domain": "sha256:9be0c2…",
 "stores": [{"store": "timber", "drive": "local", "size": 12, "root": "bQwY…=", "entry": 7, "at": "2026-12-15T10:00:00Z", "machine": "deneb"}],
 "uncounted": [{"entry": 8, "why": "its checkpoint is signed by no machine's standing key"}]}
```

The word `ledger` here is the trust domain's, as the term gives it.

### 11. The bindings

publish, apply and follow bind the host's signer already. promote and rebuild bind it too, `[signing]`'s or the given host key, for their store's head alone: promote's core signs no claim. The binding's heads hold that signer apart from the signers a claim is signed by, so promote's and rebuild's signers stay verify-only, and a given host key whose name cannot be read binds no signer of a head, leaving the act as it is. The given host key is made only by a claim's sign, as before. Each act's binding holds the trust domain's ledger as `LocalLedger::each_call` holds it (decision 8).

### 12. Claims for Boom

The change proposes two decisions, each citing this design:

- `timber-writes-its-stores-head-into-the-hosts-ledger-after-each-write@bb6253ae7163`: while its store stays on its host and the host has not attached, timber writes the store's head into the host's local domain's ledger as `v1.HeadWritten` after each write, signed by the host's machine key under `boomdrive.dev/timber/<drive>`, so no hourly head falls due (decisions 2, 4, 5).
- `a-head-written-before-a-hosts-first-attach-names-the-host-by-its-signing-key@f8de26c97eb3`: a head written before the host's first attach names the host as `hst-` and the first 32 hexadecimal digits of the SHA-256 of its signing key's public half (decision 6).

## Risks / Trade-offs

- [The drive store's seam is renamed on main, and the bolt has not taken main] → The change adds one operation, one ask and one protocol version to it, and nothing else of it. When the bolt takes main, the operation moves to `drive_store.rs` and the profile's `drive_store/drive/`, and the protocol's version goes past main's.
- [A head for each write grows the ledger] → A write is one act of a command, and a head is a few hundred bytes. A write that commits nothing writes no head.
- [A head's write waits up to 30 seconds while `timber keys` holds the ledger for a touch] → The act stands, warns, and the next write writes the head.
- [Two commands write heads at once] → The second reads the ledger again and writes once more; a head left out is the next write's.
- [A build without this change reads each head as an event it counts for nothing, so its `timber keys` lists each head as counting for nothing] → A rollback to such a build shows each head and loses none.
- [A head's host id is not the one the cloud gives the host at its attach, which comes from the attach key] → The cloud's join checks only its form, and the head's signer is read from its checkpoint.
- [A host whose signer is a key service's key writes no head] → The act's answer says so; it waits on a later change.

## Migration Plan

Nothing to migrate. A host with a trust domain writes a head at its first write after the upgrade, covering every event before it. A rollback leaves each head in the ledger.
