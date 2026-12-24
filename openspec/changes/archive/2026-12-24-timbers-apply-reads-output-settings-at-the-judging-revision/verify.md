# Verification

Read at `120356017`, against the bolt
`bolt/a-landing-is-published-accepted-and-applied-under-its-judging-revision`
at `823c1cbcc`, which this branch holds whole.

**Outcome: the checks pass and the work meets each requirement.** The
change can be archived.

## The repository's checks

`sluice exec bolt/a-landing-is-published-accepted-and-applied-under-its-judging-revision`,
run once, exited 0: `passed: 22 tasks (17 replayed)`. A replayed task is
one that passed before on the same inputs. The tests among them:

| task | passed | failed |
|---|---|---|
| `cli:test` | 1049 unit, 64 `profiles` | 0 |
| `core:test` | 30 unit, 536 `core` | 0 |
| `conformance:test` | 11 unit, 42 `suite` | 0 |
| `seams:test` | 87 | 0 |
| `fakes:test` | 19 | 0 |
| `verify:test` | 255 and 3 | 0 |

The lints of the crates, `root:format`, `root:lint-biome`, `root:commits`,
`root:changes`, `nix:typecheck`, `site:build` and `site:test` passed too.

## OpenSpec

- `openspec instructions apply --change ... --json`: 29 of 29 tasks done.
- `openspec validate ... --strict`: the change is valid.
- Each MODIFIED requirement was compared with its standing spec. Each
  keeps every scenario's name, and differs by this change's own lines
  alone.

## The requirements

Read in the code and its tests. Each unit test named passed in the checks
above.

| spec | requirement | held by |
|---|---|---|
| installation-apply | output settings at the judging revision | `output_settings.rs` `read`; six tests `output_settings_*` |
| installation-apply | the head where the judging revision has none | `judged`, and the required key kept; four tests `head_settings_*`. The policy file's reader answers no installation for a revision with no file (`File::none`) |
| installation-apply | settings that cannot be read stop the apply | `unread_at`; two tests `unread_settings_*` |
| installation-apply | absent where the version lacks a named output | `Handed::held`; three tests `lacking_output_*` |
| seam-contracts | a target answers its output settings | `Target::outputs` of the adapter, Dash0 and the clan push, with a test for each. `alchemy`'s own definition types each setting as a string, and the adapter's test of such a definition answers none |
| seam-fakes | the fake target's output settings | three tests in `timber-fakes`' `target.rs` |
| conformance-suite | the target's group, and the apply group | the scenario "the settings that name outputs", and three in `core/apply.rs`; both groups pass over the fakes |
| adapter-definitions | the type `output`, its default, form, placeholder and missing file | `definition.rs`, `table.rs`, `Adapter::holds_outputs`, and their tests and snapshots |
| cloudflare-workers-adapter | `archive` names one output | `cloudflare_workers.toml` and three tests |
| nix-cache-target | `list` is an `output`; the script takes settings as arguments | `nix_cache.toml` and its unit tests; the shell's words in `build` by an `end_to_end` test |

The guide, `targets.mdx`, says at which revision each setting is read and
describes the type `output`, as the code does.

## Not run here

The checks named for this head run no `end_to_end` test.

- The tests of `nix_cache_script.rs`, which hold the scenario "A setting
  holding a shell's words", were read and not run. Task 5.4 records 24
  passed and none failed at `1f5d2e10d`; only `tasks.md` has changed
  since.
- The three live rigs, of Dash0, the GitHub release and the clan push,
  reach live services and were only linted.
