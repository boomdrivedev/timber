# Design

## Context

timber's core reaches its records of a drive through one seam, whose
one profile is timber's store for the drive
(`timbers-keeper-is-its-store-for-the-drive-alone@3879f80b8d72`). The
change `timbers-promotion-chain-holds-each-signed-promotion` named that
seam the keeper. The person refused the word on 2026-12-13
(`timber-names-nothing-keeper@3f6bd5417c01`, proposed), and
boomdrive-design ruled the drive store the same day.

## Decisions

### 1. One seam, the drive store

The seam is the drive store: timber's store for one drive. It stays one
seam. It appends each promotion and answers each channel's chain, and it
records each publish, report, refusal, policy and signed policy, in one
store under its one lock (`timbers-keeper-is-its-store-for-the-drive-alone`,
`timbers-keeper-appends-a-promotion-in-one-commit-of-its-stores-leader`).
Inside it, each channel's chain keeps its accepted name, the promotion
chain.

- Not taken: the promotion chain under the word `ledger` and the other
  records under another word. That splits one seam in two, against
  `timbers-keeper-is-its-store-for-the-drive-alone`, and the term
  `ledger` says the word is not for the chain. Whether the trust
  domain's ledger holds the signed promotions waits on the person.

### 2. The names

| Before | After |
|---|---|
| `crates/timber-seams/src/keeper.rs`, trait `Keeper` | `drive_store.rs`, `DriveStore` |
| `Seam::Keeper`, `Seams::keeper`, `RootLeft::keeper` | `Seam::DriveStore`, `Seams::drive_store`, `RootLeft::drive_store` |
| `crates/timber-fakes/src/keeper.rs`, `FakeKeeper`, `KeeperOp`, `KeeperState`, the fakes' `keeper` | `drive_store.rs`, `FakeDriveStore`, `DriveStoreOp`, `DriveStoreState`, `drive_store` |
| `crates/timber-conformance/src/seams/keeper.rs`, `KeeperRig`, group `keeper` | `drive_store.rs`, `DriveStoreRig`, group `drive_store` |
| `crates/timber/src/profiles/keeper/`, `NoKeeper`, `KeeperPlace` | `profiles/drive_store/`, `NoDriveStore`, `DriveStorePlace` |
| `profiles/keeper/drive/keeper.rs`, `StoreKeeper` | `profiles/drive_store/drive/live.rs`, `LiveDriveStore` |
| `crates/timber/src/commands/serve/keeper.rs` | `commands/serve/drive_store.rs` |

Every other identifier, message, test name and comment that held the
word takes `drive_store`, `DriveStore` or "the drive store" alike. The
drive's profile's operations over one open store are `LiveDriveStore`,
since they run over weir's live store.

- Not taken: `StoreDriveStore`, which names the store twice.

### 3. The seam's word in answers

`Seam::DriveStore` is shown `drive store` and serialized `drive_store`,
so a source reads `the drive store (drive, timber_local)` and a JSON
answer names the seam `drive_store`. Each other seam is one word, shown
and serialized alike.

### 4. The socket and the protocol

The serving process listens on `drive-store.sock` in timber's state
folder, and `PROTOCOL` goes to 7: an answer's source names the seam
`drive_store`, which a command of version 6 cannot read. A serving
process of version 6 still running on a host listens on its own socket,
and ends once nothing has asked it for its idle time; a command of
version 7 never asks it.

### 5. The store's word stays

A `Refused` event of version 1 of timber's store names its source's
seam `ledger`. The drive store's profile writes `ledger` for
`Seam::DriveStore` and reads `ledger` as `Seam::DriveStore`, by one
function each way. A version of the store's schema that the cloud
defines names the seam another way
(`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`).
This change proposes that decision as
`timbers-store-names-the-drive-stores-seam-ledger-in-version-1`, in
place of the proposed decision of
`timbers-promotion-chain-holds-each-signed-promotion` whose name and
words held the refused word.

- Not taken: a word `drive_store` in version 1's enum. The cloud checks
  each pushed event against version 1 as it speaks it.

### 6. The specs

A MODIFIED requirement cannot rename a scenario, and REMOVED and ADDED
cannot name one requirement. So a requirement whose words alone held the
word is MODIFIED, RENAMED first where its name held it. A requirement
with a scenario whose name held the word is REMOVED and ADDED whole:
under its new name where its name held the word, and otherwise under a
name of its own, worded as before:

- "The publish group holds each policy a landing declares"
- "A rebuild records the reports of each installation that the store
  holds and appends no promotion"
- "A policy's move that is refused is recorded"
- "A promotion that is refused is recorded"
- "A landing's policy whose channels or installations cannot be read or
  held stops no component"
- "Each fake keeps its seam's contract"
- "Each fake is scriptable per test"

The Purpose line of `seam-contracts` holds the word, and no delta writes
a Purpose line.

The drive store's longer word takes two requirements' text past the 500
characters that `openspec validate --strict` allows, so their words are
shorter, with the same meaning: the conformance suite's "The drive
store's contract" says "as it keeps them" and "a chain it cannot reach";
the promotion's "A move brings a chain the store lacks before its first
append" says "whose chain the drive store lacks".

### 7. Claims cited by name

A comment that cites a claim whose name holds the word cites it by that
name, such as
`timbers-keeper-appends-a-promotion-in-one-commit-of-its-stores-leader`,
until boomdrive-design's new claims replace them.
