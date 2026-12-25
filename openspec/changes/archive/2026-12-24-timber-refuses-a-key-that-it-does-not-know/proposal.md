# Proposal

## New names

- `unknown_keys`: the list, in the JSON of an answer that read an older
  revision of the policy, of each key that timber left out there.
- `instead`: in an entry of that list, the known key whose name is closest
  to the unknown one.

The other fields of an entry, `revision`, `table` and `key`, name where the
key is written. No setting and no command is new.

## Why

timber passes over a key that it does not know in a channel's table and in
several others. `[channels.stable]` with `aprovers` for `approvers` reads
as a channel that names no approvers, so any member may promote to it, and
nothing says so. The accepted rule
`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a`
has each tool refuse such a file.

## What Changes

- **BREAKING: an unknown key refuses the file.** Where
  `.config/timber.toml` holds a key or a table that timber does not know,
  each read of the policy in force is refused, and so is `timber check`.
  The refusal names the file, the table, the key and the closest key that
  timber knows, or, where none is close, the keys that the table holds. One
  answer names every such key in the file.
- **Every table is held to it**: the top level, `[signers]`, `[roots]`,
  `[acceptance]`, `[layout]`, `[upstream]`, each entry of a `require`,
  `[cache]`, `[channels]`, `[installations]` with their `runs` and
  `agents`, `[[component]]`, `[projections]`, `[version]`, `[build]`,
  `[adapters]` and `[workflow]`.
- **A name that the writer chooses stays free**: a channel's, an
  installation's, a component's, a signer's, a root's, an output's, an
  adapter's and an adapter's setting's.
- **An older revision still reads.** Where timber reads the policy at a
  revision that is no longer its branch's head, it leaves the key out, and
  the answer names it under `unknown_keys`.
- **Settings planned and not read yet say so.** `[integrations]`,
  `[secrets]` and `approvals` are refused in words that say that this
  timber does not know them yet.
- **Keys that timber reads only to refuse keep their own words.**

Out of scope:

- **Reading `[integrations]`, `[secrets]`, `approvals` or any other new
  key.** Each waits on the change that builds it, which adds the key to
  the list of its table.
- **A known key that has no effect where it is written**, such as
  `approvers` on a channel pattern. timber knows the key.
- **An adapter's settings in `target.<adapter>`.** The adapter reads them
  and refuses one that it does not know already.
- **The host's bindings file**, which refuses an unknown key already.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: an unknown key makes the policy in force unreadable, with
  words that say what to write; an older revision reads without it; the
  names of an adapter definition's keys are judged.
- `policy-check`: `timber check` names every unknown key and still judges
  the rest of the file.
- `seam-contracts`: the policy answers for an older revision, and answers
  the keys that it leaves out there.
- `seam-fakes`: the fake policy answers the unknown keys that a test sets.
- `landed-policy`: which reads are of an older revision, and that their
  answers name each key left out.
- `conformance-suite`: the verify group holds the policy for an audience to
  one asking, and each asking for the keys left out to the version's own
  revision.

## Impact

- **Code**: the policy file's parser and its profile, the policy seam with its fake and its
  conformance scenarios, the core's reads of an older revision, and the
  text and JSON of the commands that make them. `strsim`, already in the
  lockfile through clap, becomes a direct dependency of
  `timber-verify`.
- **Files that people write**: a policy that holds an unknown key stops
  publishes, moves and applies until it is mended. A `timber check` of the
  new version finds each one first.
- **Readers of timber's JSON**: they gain a field, which is left out where
  the list is empty.
- **Other repositories**: design.md names the one file to mend.
