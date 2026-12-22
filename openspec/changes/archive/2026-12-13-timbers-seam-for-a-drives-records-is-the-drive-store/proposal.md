# Proposal

## Why

The person read the claims of `timbers-promotion-chain-holds-each-signed-promotion`
on 2026-12-13 and refused the word that change gave timber's seam for
its records of a drive: "If there's something else we were going to be
tracking in the live store only for Timbers' Drive Live Store, it can
have another name but it cannot be Keeper because Keeper is not a
fucking professional name." The rule is proposed as
`timber-names-nothing-keeper@3f6bd5417c01`.

boomdrive-design ruled the word on 2026-12-13, from the person's words
"Timber's Drive Live Store" and from
`timbers-keeper-is-its-store-for-the-drive-alone@3879f80b8d72`: the seam
is the drive store, timber's store for one drive. It stays one seam,
since it records each publish, report, refusal, policy and promotion
chain of the drive in one store. The chain inside it keeps its accepted
name, the promotion chain.

## What Changes

- **BREAKING** The seam is the drive store in every answer: each absent,
  refused or unreadable answer of the seam names `the drive store
  (<profile>)`, and its JSON names the seam `drive_store`, where both
  named the keeper. `timber status --json` and the herdr plugin's
  documents carry the new word.
- **BREAKING** The serving process listens on `drive-store.sock` in
  timber's state folder, and its protocol goes to version 7, so a
  command and a serving process of before ask nothing of each other.
- The code: the seam's module `crates/timber-seams/src/drive_store.rs`,
  its trait `DriveStore`, `Seam::DriveStore` and `Seams::drive_store`;
  the fake `FakeDriveStore` and `DriveStoreOp`; the suite's
  `DriveStoreRig` and group `drive_store`; the drive's profile under
  `profiles/drive_store/drive/`, its operations over an open store
  `LiveDriveStore`; and every other name, message, test name and comment
  that held the word.
- The specs, the site's pages and the herdr plugin call the seam the
  drive store.

Out of scope:

- Where the promotion chain lives. Whether the trust domain's ledger
  also holds each channel's signed promotions, in OCI, waits on the
  person; a unit of its own carries it if the person rules so. The term
  `ledger`, `each-account-has-one-ledger-of-its-keys-and-its-stores-heads`
  and `the-ledger-is-a-signed-chain-held-behind-a-seam` stand as they
  are.
- The store's word for the seam. A `Refused` event of version 1 names
  its source's seam `ledger`, and the drive store's profile writes and
  reads that word as the drive store
  (`timbers-store-names-the-drive-stores-seam-ledger-in-version-1`).
- The names of claims that hold the word, which are cited by name until
  their new versions land.
- The Purpose line of `seam-contracts`, which a change's delta cannot
  write.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `seam-contracts`, `seam-fakes`, `conformance-suite`, `promotion`,
  `publishing`, `host-record`, `installation-reports`, `counted-policy`,
  `host-bindings`, `channel-status`, `policy-moves`,
  `installation-apply`, `drive-store`, `command-line`,
  `installation-status`, `name-repair`, `serving-process`,
  `move-checks`, `herdr-plugin`, `channel-movement` and `cache-keeping`:
  each requirement that named the seam the keeper names it the drive
  store. Eleven requirements whose scenarios' names held the word are
  removed and added whole, seven of them under a name of their own.

## Impact

- `crates/timber-seams`, `crates/timber-fakes`, `crates/timber-core`,
  `crates/timber-conformance` and `crates/timber`: the module moves and
  every name, message, test name and comment.
- `crates/timber/moon.yml`, `treefmt.nix` and the `schema-generated`
  example: the path of the generated events.
- `plugins/herdr`: the status documents, frames and tests.
- `site/`: words.
- No dependency, no schema file and no event changes.
