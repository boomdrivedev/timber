# Verify: a-channel-names-what-it-promotes-from

## Outcome

Verified on 2026-12-25 at `44a785683`: every check passes, OpenSpec finds
the change valid with every task done, and the work meets each requirement
of its seven specs. The change is ready to archive.

## The checks

`sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form`, run
once, exited 0: `passed: 46 tasks (43 replayed)`. A replayed task's result
stands for the same inputs. `seams:test`, `verify:test`, `verify:module`,
`core:test`, `command:test`, `conformance:test`, `conformance:coverage`,
`fakes:test`, `site:build`, `nix:typecheck`, `root:specs` and
`root:changes` are among the 46, and so is the lint of each crate.

The run left out the three archives, `cli:dist-*`, and `site:release`,
which run only on the pool.

## OpenSpec

- `openspec instructions apply --json`: 40 of 40 tasks done.
- `openspec validate --strict`: the change is valid.

## The specs

Read against the code, the tests by name and the snapshots of the wrong
policy files.

| spec | finding | where |
|---|---|---|
| `policy-file` | met | `crates/timber-verify/src/policy/keys.rs`, `mod.rs` and `givens.toml`; the tests `renamed_key_*` and `length_of_time_*`; for the first policy, `crates/timber-command/src/profiles/policy/file/tests.rs` |
| `policy-check` | met | the tests `renamed_key_*` of `crates/timber-command/src/commands/check.rs`, in text and in JSON |
| `channel-movement` | met | `gate_of`, `laid` and `resolve` of `policy/mod.rs`, with the snapshots of a cycle and of a rebound channel |
| `policy-moves` | met | only the key in its scenarios changes, and no code of a move does |
| `cache-keeping` | met | `crates/timber-core/src/prune.rs`; `length_of_time_*` of `tests/core/prune.rs` |
| `seam-contracts` | met | `SoakTime`, `AccessTime` and `Keeping` of `crates/timber-seams/src/policy.rs` |
| `command-line` | met | `render::kept`, which `timber policy` and `timber prune` both call |

No policy text in `crates`, `plugins`, `site` or `.config` names `bound_to`
or `keep_days` but the tests and the page that show the refusal or an older
revision. `bound_to` stays in the JSON of the answers, as the proposal
says.

## Not run here

The `end_to_end` programs, tasks 1.9, 1.10, 1.11 and 4.10, are in the tools
layer, which the checks leave out. Their edits were read, and their passing
rests on the ticks in tasks.md alone.

## A note that holds nothing back

In `crates/timber-command/src/render.rs`, the new test
`length_of_time_keeping_is_shown_in_the_largest_unit_that_holds_it` stands
between `unknown_key_answer_is_a_line_for_each_key_and_none_for_none` and
that test's doc comment, so the comment now reads as the new test's. No
behaviour and no spec depends on it.
