# Proposal

## Why

A release takes its files from the signed results that its landing commit
names, by their hash. So `timber prune` keeps each signed result that a
landing can still ask for, with every file that it names, and a release of
any landing within the keeping time finds its files. Every other signed
result and file goes once that time has passed, so the store holds what can
still be used.

## What Changes

- **Prune lists and removes signed results too.** Each result in
  `cache/runs` is an entry beside the build entries, with its last push
  moment, and goes once the keeping time has passed.
- **Prune keeps what a landing can still ask for:** each signed result that
  the newest landing of a branch names, however old that landing is, and
  each one that a landing commit within the keeping time names, where a
  branch or a tag still reaches that commit. A deleted bolt's landings
  count, once they are part of a branch. With each such result, every file
  that it names stays.
- **Everything else goes** once the policy's keeping time, 30 days unless
  the policy says otherwise, has passed since its last upload.
- **Each line of a landing counts on its own.** A line that cannot be read
  leaves what the others name. On a landing of the pruned branch it is said,
  with its commit; where its form is one that this timber does not know, the
  prune removes no signed result and says why.
- **What another branch says stops no prune**, and what its landing can still
  name is kept.
- **Prune refuses a clone that is not whole**: a shallow one, a partial one,
  and one that lacks a branch that its remote holds. It removes nothing.
- **The date is read again right before each removal.** An entry that was
  uploaded again since the listing stays.
- **A named result that the store lacks no longer stops the prune.** Prune
  names it, and goes on. **BREAKING** for a reader of prune's exit: this was
  a refusal.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cache-keeping`: what a landing's named results keep, the recent landings,
  the clone that is refused, the second read of the date, a lost result.
- `seam-contracts`: the landing answers the recent landings that name
  results; the store lists signed results, and removes an entry only at the
  digest and the moment that it was listed with.
- `sluice-landing`: which landings are recent, read from every branch and tag.
- `branch-landing`: a plain branch has none, and refuses the same clones.
- `registry-store`: the results in `cache/runs` are listed and removed.
- `layout-store`: the same in a layout.
- `seam-fakes`: the fakes do as the profiles do.
- `conformance-suite`: the store, landing and cache groups hold it.
- `host-bindings`: prune's store reaches `cache/runs` too.
- `command-line`: what the text and the JSON of a prune say.

## Out of scope

- The permission to remove on registry.timber.dev, `registry.prune`: the
  cloud's change. Until then a prune there answers with the registry's words.
- sluice's half: the lines in the landing commit, how a landing chooses a
  line, `--again`, and how old a pass may be that answers a check. It waits
  for the timber release with this change.
- A revert that is answered by a pass whose file was pruned longer ago than
  the keeping time. Its release refuses and names the file and the command,
  as today.
- The key `[cache] keep_days` keeps its name in this tree.
- Any rule in Boom: the versions that say this are accepted there (design,
  Context).

## Impact

- `crates/timber-seams`: `landing.rs`, `store.rs`, `error.rs`.
- `crates/timber-core`: `named.rs`, `results.rs`, `prune.rs`.
- `crates/timber-command`: `profiles/landing`, `profiles/store/{registry,layout}`,
  `commands/prune.rs`, and each stand-in that implements the store seam.
- `crates/timber-fakes`, `crates/timber-conformance`.
- The site's pages `stores`, `landings` and `self-hosting`.
- No new crate, and no new dependency between crates.
