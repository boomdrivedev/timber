# Proposal

## Why

Two timber commands on one computer get in each other's way. Where no
serving process answers, `timber publish`, `timber follow` and `timber
promote` hold the drive's store alone from their first read to their
end, through the build, each signature and each call to the registry. A
second command waits 30 seconds for the store and then fails. The
person's rule is that a call that can wait never holds a queue
(`a-call-that-can-wait-never-holds-a-queue@86cf773b3995`), and `timber
apply` already lets its store go before it applies.

timber also stands on weir at `9485643a`, while sluice's and flume's main
stand on a newer weir with a newer LiveStore. Each tool takes
LiveStore at the revision that weir names
(`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`).

## What Changes

- **A publish, a follow, a promote and a qualify hold the store for one
  act at a time.** Outside a job, each read or write of the drive's store
  takes a way to it and lets it go before the command does anything else.
  So the store is free while the command builds, signs, calls the registry
  or asks the landing for a check, and a second command is answered at
  once.
- **weir's pin moves** to `f107dcc8` for every weir crate, `weir-tree`,
  `weir-git-tree` and `weir-cadence` among them, and **LiveStore's pin moves** to
  `edeedc8a`, which weir names there. `f107dcc8` is one landing behind
  weir's newest main, `6d8c5e7f`. That landing changes `weir-tree`
  alone, by a function that timber does not call. The design says why
  timber cannot take it before sluice does.
- **sluice's pin moves** to `76b5facd` of its main, so that the build
  holds one revision of each weir crate.
- **timber names its events' fields to weir.** weir now refuses an event
  that holds a secret or a path of the computer in a field that its tool
  does not name. timber names the fields that hold names and envelopes,
  and, for a store with no sync, the one that may hold a path: a
  publish's store, which names a layout's folder.
- **A recorded refusal has a stand-in for each path of the computer in
  its source and its words**, in every store, since a drive that is local
  today sends its whole history once it joins a cloud. The person still
  reads the whole words on the terminal.
- **The serving process reads the host's key as a child of its own**,
  with a limit, as weir's key store now asks.

What a person sees of each command stays as it is. One test is new: a
version published into a layout named with a `~` is found from another
folder. The existing tests hold the rest, and those that weir's API or
its checks reach change with them.

## Capabilities

### New Capabilities

### Modified Capabilities

- `drive-store`: a publish, a follow, a promote and a qualify hold the
  store for each act alone; a recorded refusal's words hold no path of the
  computer; and a read of an event leaves out what its version
  lacks.

## Impact

- `Cargo.toml`, `Cargo.lock`, `nix/git-crates.nix`.
- `crates/timber-command`: the drive store's client, opening, live
  store, job sync and their tests, the binding, `timber serve`, and the
  revision of sluice that `timber check` names in a refusal.
- `crates/timber-verify/src/events/`, written again by weir's generator
  from the schemas already pinned.
- `site/src/content/docs/guides/integrations/ledgers.mdx`.
- weir calls the cloud's host calls in version 7, which Boomdrive Cloud
  answers.

Out of scope:

- weir's newest main. It waits on a sluice that takes it.
- `timber apply`, which lets its store go before its target's apply, and
  its reads before that; `timber rebuild`, `timber status` and the other
  commands, which hold their store for their own length. No later change
  is planned for them.
- A job's command, which holds its store for its own length, since its
  runner ends with the job (`ci-job-sync`).
- A new schema version. The pinned schemas stay.
