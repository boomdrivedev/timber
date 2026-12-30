# Proposal

## Why

timber refuses a computer's own ledger that ends before the last state it
read, but only where the ledger's folder is still there. Where the whole
folder is gone, timber takes the computer for one that never had a ledger.
A move of the policy's that a revoked key signs then counts by the policy
alone, with a warning, so the loss of the folder brings the removed key back
(`timber-refuses-a-hosts-own-ledger-that-does-not-go-on-from-the-last-head-it-read@0bd5d74e5c1f`).

## What Changes

- **BREAKING** Where timber keeps a last head of `ledger_local` and the
  ledger is not there, each read and each append is `unreadable`, never no
  entry and never `absent`. The words name the entries that are missing, the
  folder to put back, and what a person does with no backup.
- A key that the lost ledger held as revoked signs no move of the policy
  there: the check is unreadable, in place of counting by the policy alone.
- `timber init --key <file>` still begins a new ledger once `ledger/host/` of
  the data folder is away. It is the one act that does, and it says that the
  old ledger is gone and what that means.
- The guides say what a person sees and does.

It rests on the last head and on weir's reader as the ledger's own fix brings
them (`a-ledger-that-lost-its-end-is-refused`, up to 9a100edbc6), and adds no
second reader. It is built once that fix is in the bolt.

Out of scope:

- A computer that lost its data folder and its state folder both. It keeps
  nothing that tells it from a new one, and no later change is planned for it.
- A CI job and a computer that never had a ledger. They hold no last head, and
  the policy alone says there who signs, with the warning as today.
- The copy of an account's ledger, which the cloud gives back.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `domain-ledger`: a ledger whose folder is gone is refused where timber kept
  its last head, and its answer to a tool is `unreadable`; a read with no last
  head kept answers no entry as before.
- `trust-domain`: `timber init --key` begins a new ledger in the place of one
  whose folder is gone, and says so.

## Impact

- `crates/timber-command/src/profiles/domain/`: `last_head.rs`, `local.rs`
  and their tests.
- `crates/timber-command/src/commands/init/domain.rs`, which begins a ledger.
- Tests of `profiles/keys/`, `commands/of_host.rs` and `end_to_end/init.rs`.
- `site/src/content/docs/guides/integrations/signers.mdx` and `surfaces.mdx`.
- No event, stored form, published format, dependency or crate changes.
