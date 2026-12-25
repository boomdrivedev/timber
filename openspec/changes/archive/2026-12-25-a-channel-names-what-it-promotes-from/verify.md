# Verify: a-channel-names-what-it-promotes-from

## Outcome

Verified on 2026-12-25 at `6b640ae5d`: the checks pass, OpenSpec finds the
change valid with every task done, and the work meets its specs. The change
is ready to archive.

The change was verified whole at `d7c8c0344`. It then joined the one form of
an error, at `1381c5749`. This reading holds that joining and what was
committed after it, and reads each spec against the code and its tests again.

## The checks

The repository's checks for this head, run once, exited 0: `passed: 36 tasks
(30 replayed)`. A replayed task's result stands for the same inputs.

The run leaves out the three archives and the site's release, which run on
the pool. The `end_to_end` programs of tasks 1.9, 1.10, 1.11 and 4.10 are run
by hand and were not run here: their passing rests on tasks.md.

## OpenSpec

- `openspec instructions apply --json`: 56 of 56 tasks done.
- `openspec validate --strict`: the change is valid.

## The joining

The merge `2bc8a7ba7` was read as it differs from git's own merge of the two
sides, and each line that either side added or removed was looked for in it.

| looked at | found |
|---|---|
| `render.rs`, in conflict | the test of each side is kept |
| the `command-line` spec, in conflict | the requirements of each side are kept, once each |
| `end_to_end/serve.rs`, in conflict | the hello of the serving process is the joined side's, at protocol 10, with the tree and the build that both sides expect |
| `commands/check.rs` | one test read `unreadable` and reads `error` now |
| every other file | no line of either side is lost, and none that a side removed is back |

After the merge, five example channels name in their `message` the digests of
their own records. No signed record changed.

**The one form of an error.** The seven errors that the example channels
answer each hold `kind`, `message` and `next`, and none holds the older form.
The test of `timber check` reads `error`. The other tests of this change read
the words of a refusal, and no JSON of an error. No code that this change adds
writes an error's JSON of its own.

## The specs

| spec | finding | where |
|---|---|---|
| `followed-moves` | met | the four tests `renamed_key_of_a_followed_policy_*`, one for each scenario |
| `policy-file` | met | the tests `renamed_key_*` and `length_of_time_*` and the snapshots of the wrong files |
| `policy-check` | met | the tests of `commands/check.rs`, one over each wrong policy file |
| `seam-contracts` | met | the tests of `SoakTime`, `AccessTime` and `Keeping` in `timber-seams` |
| `cache-keeping` | met | the tests `length_of_time_*` of `tests/core/prune.rs` |
| `command-line` | met | `timber policy` and `timber prune` write a keeping time by one function, tested with `30d` and `36h` |
| `channel-movement` | met | the policy reader's tests; its scenarios change the key alone |
| `policy-moves` | met | its scenarios change the key alone, and no code of a move does |
