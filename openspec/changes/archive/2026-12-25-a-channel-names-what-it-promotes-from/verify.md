# Verify: a-channel-names-what-it-promotes-from

## Outcome

Verified on 2026-12-25 at `d7c8c0344`: the checks pass, OpenSpec finds the
change valid with every task done, and the work meets its specs. The change
is ready to archive.

## The checks

`sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form`, run
once, exited 0: `passed: 35 tasks (33 replayed)`. A replayed task's result
stands for the same inputs. The tests and the lint of each crate, `site:build`,
`nix:typecheck` and `root:changes` are among them.

The run leaves out the archives and the site's release, which run on the
pool, and the `end_to_end` programs of tasks 1.9, 1.10, 1.11 and 4.10. Those
were not run here, and their passing rests on tasks.md.

## OpenSpec

- `openspec instructions apply --json`: 55 of 55 tasks done.
- `openspec validate --strict`: the change is valid.

## The specs

Each spec was read against the tests that the checks name and against a
build of this head, given policy files in scratch repositories.

| spec | finding | where |
|---|---|---|
| `followed-moves` | met | the four tests `renamed_key_of_a_followed_policy_*`, one for each scenario |
| `policy-file` | met | the tests `renamed_key_*` and `length_of_time_*` and the snapshots of the wrong files |
| `policy-check` | met | the tests of `commands/check.rs`, one over each wrong policy file |
| `seam-contracts` | met | `SoakTime`, `AccessTime` and `Keeping`; `timber policy --json` answers `{ "seconds": 2592000, "given": true }` |
| `cache-keeping` | met | the tests `length_of_time_*` of `tests/core/prune.rs` |
| `command-line` | met | `timber policy` shows `30d`, given, and `36h`, written; `timber prune` calls the same function, and was not run |
| `channel-movement` | met | the policy reader's tests; `timber check` refuses a cycle of `promotes_from` |
| `policy-moves` | met | only the key in its scenarios changes, and no code of a move does |

What the build answered:

- `timber check` tells two `bound_to` and a `soak_time` of `1h30m` as three
  refusals, the last with `90m` to write, and exits 3.
- It tells `keep_days = 14` with `expire_after = "14d"` to write, `bound_to`
  beside `promotes_from` as one to remove, and both names in `[acceptance]`
  as two refusals.
- It refuses a `[layout]` that requires a claim of a signer not named.
- It refuses an access of `90s`, `1m30s`, `2h` and `0m` in the spec's words,
  and passes `120s`.

## The two findings of the verify before this one

- **A followed policy whose `[layout]` names `bound_to`.** The spec, design 3
  and the comment of `Of::Followed` now say what the code does, and a test
  holds each of `[acceptance]` and `[layout]`.
- **An access past what the reader can count.** `9223372036854775808s` is
  told that a yes grants temporary access for at most one hour. The new
  condition was read against weir's reader: with no limit given, that reader
  refuses numbers that each have a unit, and gives no form to write, only
  where the time is past the longest that it holds.
