# Proposal

## Why

Publishes to a drive's store stall. timber's follow times out with "the
store timber_<drive> holds 1 events that its object has not taken, and
timber waited 60 seconds for its sync" (timber runs 50218012770 and
50219709222). In production, LiveStore's sync answered the push with
ServerAheadError, and weir's sync client never pulled or pushed again.
weir's fix landed on weir's main as `c85d94c1` (#93): where the store's
object answers a push that it is ahead, the sync pulls from the store's
head, rebases its waiting events and pushes them again. timber takes the
fix only through its weir pin, which names `966eb7f1`.

The pin brings 381 commits of weir. Three of them change what timber
gives weir at an opening, and one changes when a store syncs:

- weir names no drive `local` (`a-drive-is-the-same-with-or-without-the-cloud`).
- An opening gives the tool's data folder and state folder
  (`a-history-that-only-its-host-holds-lives-in-the-data-folder`).
- An opening gives the tool's build, which names the store's tables
  (`every-copy-of-a-stores-tables-names-the-build-that-filled-them`).
- A drive's store syncs only where `host.toml` names the drive and
  lists the store among the drive's stores
  (`a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`).

## What Changes

- **weir's pin moves** from `966eb7f1` to `c85d94c1` in `Cargo.toml`,
  `Cargo.lock` and `nix/git-crates.nix`. The lock takes weir's three new
  crates, `weir-branch`, `weir-drive-id` and `weir-sign`.
- **timber names `local` itself**, and keeps it from every sync, as
  before.
- **timber gives weir its state folder as both folders**, so each
  store stays in `stores/timber_<drive>/` of timber's state folder.
- **timber gives weir its build**, its revision and the build that made
  it, as `timber --version` prints them.
- **A drive's store syncs where an account's `host.toml` names the drive
  and lists the store `timber`.** timber finds that `host.toml` by
  weir's one reading of the file, `Attachment::syncs`. Only a write to
  such a drive starts the serving process.

## Capabilities

### New Capabilities

### Modified Capabilities

- `drive-store`: a drive's store syncs, and a write starts the serving
  process, only where an account's `host.toml` names the drive and lists
  the store `timber`.

## Impact

- `Cargo.toml`, `Cargo.lock`, `nix/git-crates.nix`.
- `crates/timber/src/profiles/drive_store/drive/open.rs`, and the call of
  `is_local` in `crates/timber/src/bindings/mod.rs`.
- The tests' `host.toml` files list the store `timber`, and the tests'
  `CloudSync` values give `last_answer`.
- A host whose `host.toml` lists no stores, as flume's attach writes it
  at weir `47487cc3`, keeps timber's store on the host with no backend
  until its `host.toml` lists `timber`. A job's sync reads no `host.toml`
  and is not changed.
