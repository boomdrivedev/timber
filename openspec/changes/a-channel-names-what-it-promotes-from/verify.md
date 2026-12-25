# Verify: a-channel-names-what-it-promotes-from

## Outcome

Read a second time on 2026-12-25 at `44a785683`, against main at
`84d49ec5f`. The checks pass, and OpenSpec finds the change valid with every
task done, but the work falls short. The change goes back to its apply
stage and is not archived.

## Found work

Main's reader and this one's were each built from their own tree and given
the same files. "Main" below is `84d49ec5f`.

1. **A followed publisher's policy that names `bound_to` no longer reads.**
   `crates/timber-verify/src/followed/policy.rs:257` reads the newest policy
   record with `Parsed::new`, so the whole channel is unreadable. Of main's
   ten example channels under `tests/channels`, whose policies say
   `bound_to`, the six that main answers `ok` are unreadable here. A follower
   cannot mend a publisher's file. `followed-moves` says that the check
   counts each `ci` move that the publisher's check counts, and a publisher
   on an earlier timber counts these. The new requirement of a refusal in
   force does not say which way a followed policy goes, so the spec needs to.
2. **An older revision whose `[acceptance]` or `[layout]` names
   `promotes_from` no longer reads.** Main leaves the key out, names it, and
   answers the claims. This one answers `[acceptance] names promotes_from,
   and only a channel promotes from another`. The key is in `AUDIENCE`'s
   `refused` in `keys.rs`, which an older revision is held to as well.
   `renamed_key_under_an_audience_is_refused_by_the_name_written` asserts it
   of an older revision, against the design's goal that no older revision
   that reads today stops reading.
3. **`timber check` passes a `[layout]` that names `promotes_from`.** Main
   refuses it as an unknown key and exits 3. This one says `reads, and
   nothing in it is refused` and exits 0, while the policy in force answers
   the layout unreadable. `[layout]` with `bound_to` passes too, as it does
   on main. An `[acceptance]` that names both is told of one only.
4. **Other readings of an older revision that differ from main's.**
   - Both names in one table: the binding is the same, but main names
     `promotes_from` as left out and this one names nothing.
   - `promotes_from` alone in a channel's table: main leaves it out and names
     it, and this one binds the channel by it. Where its value is no channel,
     a number, or beside `prereleases = true`, the channels stop reading.
   - `expire_after` alone: main answers the given thirty days and names the
     key. This one reads it, and is unreadable where it is no length of time.
   - A soak time past `i64::MAX` seconds, which design 4 accepts.
5. **Two refusals of an `access` say to write what is refused next.**
   `access = 90` says `write `90s`, in quotes`, and `"1m30s"` says
   `write `90s``. `90s` is then refused as not in whole minutes.
6. **`timber check` names `bound_to = 3` twice**, once as the renamed key and
   once as `invalid type: integer `3`, expected a string`.
7. **No example of a followed policy by the old name is left** under
   `tests/channels`, so nothing shows finding 1.
8. In `crates/timber-command/src/render.rs`, the doc comment of
   `unknown_key_answer_is_a_line_for_each_key_and_none_for_none` stands over
   the new test before it.

## What holds

- **The landed policies.** 802 commits that main reaches in the 15
  repositories with a policy file, 118 distinct texts and heads. Read as an
  older revision, each gives the same signers, channels, installations,
  declarations, claims, keeping time and unknown keys as on main. In force,
  the texts that name `bound_to` are refused, as meant.
- **`keep_days` at 0, 1 and `u32::MAX`**, alone and beside `expire_after`,
  and `bound_to` in a component's channel, in `[[component]]`, in
  `[acceptance]` and in `[layout]`, read at an older revision as on main, but
  for the unknown keys of finding 4.
- **Who may sign.** No landed policy lists a member, so none has a first
  policy that counts, on either side. In made-up histories with a member the
  first policy is the same revision on both. No store on this computer holds
  a promotion. The cloud's stores were not read.
- **The words for an old name.** Each `write ... in its place` and each
  `remove it` was done and the file read again. It reads, or the next refusal
  is of a mistake that the old value held as well. `timber check` names three
  renamed keys and an unknown one in one run.
- **An access** that reads grants what was written, from `1m` to `1h`.
  timber holds no signed request, and the `Declared` that it writes, version
  3, has no access. The cloud's page takes `m` up to 60 or `1h` alone
  (`accessShape` in `packages/page-socket/src/access-request.ts`), so the
  change that records an access has to settle `120s` first.
- **Readers of `days`** in the JSON: none outside timber, on the main of each
  repository on this computer.
- **The fixtures** were written by `followed_channels` with
  `TIMBER_VERIFY_CHANNELS=write`, which signs with keys made in memory. Each
  policy text is main's with the key renamed, the policies' and moves'
  payloads are main's but for digests, and so is each `answer.json`. The
  expected answers in `CASES` did not change.
- **The page and the skill** show the old name only in the example of its
  refusal. Each of the seven examples that names a changed key reads.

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
policy files. Each scenario is met as written. The findings above are what
the scenarios leave out or what a spec beside them says.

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
