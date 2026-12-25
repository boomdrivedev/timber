# Proposal

## New names

- `promotes_from`: in a channel's table, the channel whose versions this
  one takes. It takes the place of `bound_to`.
- `expire_after`: in `[cache]`, how long a cache entry is kept from its
  push, such as `"30d"`. It takes the place of `keep_days`.
- `seconds`: in the JSON of `timber policy` and `timber prune`, the time
  that cache entries are kept, as a number. It takes the place of `days`.

`promotes_from` is the accepted rule's name. No command is new.

## Why

A person who writes a channel's table has to guess what `bound_to` means,
and the accepted rule
`every-tools-policy-spells-a-gate-with-require-policy-and-approvers@e471d67704b1`
names the key `promotes_from`. A length of time takes other units in each
key of the file, and the accepted rule
`a-length-of-time-is-a-whole-number-and-one-unit@90e119624628` gives one
form. Both have to settle while no outside account holds a file.

## What Changes

- **BREAKING: a channel says `promotes_from`.** `bound_to` in the policy in
  force is refused, naming the table and `promotes_from = "beta"` to write.
  The given `stable` says `promotes_from = "beta"`.
- **BREAKING: a cache says `expire_after`.** `keep_days = 14` is refused,
  naming `expire_after = "14d"` to write. What `timber prune` keeps and
  removes does not change.
- **Each length of time is a whole number and one of `s`, `m`, `h`, `d` and
  `w`**, read by the family's one reader. A refusal gives the form to write,
  such as `90m` for `1h30m`.

  | key | least | greatest |
  |---|---|---|
  | `soak_time`, in a `require` and in an installation | `1s` | none |
  | `access`, in an installation's `agents`, in whole minutes | `1m` | `1h` |
  | `expire_after`, in `[cache]` | `0s` | none |

- **`timber check` names every renamed key of the file in one run**, beside
  each other refusal.
- **An older revision reads as it was written**: `bound_to`, `keep_days`,
  and each `soak_time` and `access` that timber read before.
- **A followed publisher's policy that names `bound_to` or `keep_days`
  reads**, since a follower cannot mend it.
- **`timber check` refuses each file that the policy in force would refuse**,
  in the same words, a layout and a channel that no installation follows
  among them.
- **BREAKING: the JSON of a keeping time is `seconds`**, and its text is
  such as `30d`.

Out of scope:

- **`bound_to` in timber's events and in the JSON of its answers.** The
  events take `promotes_from` at their next version, and the answers with
  them. That waits on the change that writes that version.
- **A soak time or an access in the drive's store.** No event that timber
  writes holds one. The next event that holds a soak writes
  `soak_time_seconds`, a number, and that waits on its version in the cloud.
- **`approvals` and teams**, which wait on
  `a-channel-moves-on-its-approvers-signed-yes`.
- **The settings files of other repositories.** design.md names each line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: `promotes_from`, `expire_after`, the form of `soak_time`
  and `access`, the refusal of a renamed key, and its reading at an older
  revision.
- `policy-check`: `timber check` names every renamed key at once, and
  passes no policy that would be refused in force.
- `followed-moves`: a followed policy reads a renamed key as made.
- `channel-movement`: a channel's table names `promotes_from`.
- `policy-moves`: the same, in the tables that its scenarios write.
- `cache-keeping`: the keeping time is `expire_after`.
- `seam-contracts`: a soak time takes five units, and a keeping time is a
  number of seconds.
- `command-line`: how a keeping time is shown.

## Impact

- **Code**: `timber-verify`'s policy reader and its list of keys, the types
  `SoakTime`, `AccessTime` and `Keeping` in `timber-seams`, the prune, and
  the text of two commands.
- **Dependency**: `weir-duration`, a crate of weir's that takes no other.
- **Files that people write**: a policy that names `bound_to` or `keep_days`
  stops publishes, moves and applies until it is mended. One file of our
  repositories does.
- **Order**: this change builds on
  `timber-refuses-a-key-that-it-does-not-know` and on weir's
  `weir-reads-a-length-of-time-for-every-tool`.
