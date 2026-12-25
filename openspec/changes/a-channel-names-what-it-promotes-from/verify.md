# Verify: a-channel-names-what-it-promotes-from

## Outcome

Verified on 2026-12-25 at `d7c8c0344`: the checks pass, OpenSpec finds the
change valid with every task done, and the work meets its specs. The change
is ready to archive.

## The checks

The repository's checks for this head, run once, exited 0: `passed: 35 tasks (33 replayed)`. A replayed task's result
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

**A followed policy that names `bound_to` in `[acceptance]` or `[layout]`.**
The spec, design 3, the comment of `Of::Followed` and the two new tests say
the same, and the code does it:

- The walk finds `bound_to` there as `Found::Refused`, which `Of::Followed`
  does not refuse, and leaves it for its own table's reader.
- `check::head`, which judges each move, reads the acceptance, so no move
  counts under such an `[acceptance]`. Nothing in the followed check reads
  the layout.
- `promotes_from` there is found as an unknown key, which refuses the policy,
  as design 3 says.

**An access past what the reader can count.** The last arm of `past_the_hour`
is reached only by a time past the hour. It takes a text of numbers that each
have a unit, where weir's reader, at the revision that `Cargo.lock` pins and
with no limit given, refuses it and gives no form to write. For such a text
that reader gives a form whenever it can hold the sum, whatever the order of
the units, a unit named twice or zeros before a number. It gives none only
past `i64::MAX` seconds.

The build answered, for an access of:

| text | told |
|---|---|
| `1m1m` | write `2m` |
| `5s1m` | write `1m` or `2m` |
| `0m0s`, `0w0d`, `00m`, forty zeros and `s` | under the least time, `1m` |
| forty zeros and `5m` | write `5m` |
| `1m` and forty zeros and `s` | write `1m` |
| `59m60s` | write `1h` |
| `1m1h`, `60m1s` | over the hour, with why |
| `1s9223372036854775807s`, `153722867280912931m` | over the hour, with why |
| `1mm`, `m1`, `1M`, `s`, no text | not a whole number and one unit |

No text under the hour was told as past it.

## Joined with the one form of an error

On 2026-12-25 the change `timber-prints-each-error-in-one-form`, at
`1381c5749`, was merged in. Three files conflicted. `render.rs` and the
`command-line` spec keep what each side added, and `end_to_end/serve.rs`
takes the serving process's hello at protocol 10, with `promotes_from` still
in its policy.

What this change added was read against the one form, `error` with `kind`,
`message` and `next`:

| looked at | found |
|---|---|
| the tests of `timber check` over a wrong policy file | one, `renamed_key_of_two_channels_is_two_refusals`, read the older form and now reads `error`; the others look for the words in the text or in the whole refusal, and hold as they are |
| the snapshots of the wrong policy files | they hold the reader's words and no JSON, so none changed and none was taken anew |
| the example channels of `timber-verify` | each answer that is an error holds the new form; in five, the `message` came in with the digests of the records before `promotes_from`, and now names those of its own, no signed record written again; the kept channel of `bound_to` answers `ok` and did not change |
| the tests of `timber policy --json` and `timber prune --json` | `cache` holds `seconds` and `given`; an entry holds `pushed_at` as text in UTC; `layout`, where absent, holds `error` |
| the pages and the skill that this change edited | they show an error as text only, and the page of errors names no key of the policy file |

No behaviour changed but that form.
