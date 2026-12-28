# Verify

Outcome at 3603e8165: the work meets the change, judged by reading. No test
ran for this report. The whole of the gate's checks is owed on the bolt's
newest head, on the Mac Studio, by the person's word of 2026-12-27.

## Checks

- `sluice exec bolt/timber-reaches-the-clouds-registry`: no outcome. The run
  was ended before its end, on that word, and recorded nothing. Until then
  `root:format`, `root:commits`, `root:lint-biome` and `nix:typecheck` ended
  with no failure, and the lint of `core`, `command`, `conformance`, `fakes`
  and `seams` was answered from an earlier pass. The lint of `verify` and
  `cli` did not end, and no test had started.
- `openspec instructions apply --json`: 28 of 28 tasks done.
- `openspec validate --strict`: the change is valid.

## What is owed

- The gate's checks on the bolt's newest head, every unit and seam test
  among them.
- By hand, the binary tier, which no gate runs: `landing_sluice::`,
  `landing_branch::`, `the_landing_group_over` and `signed_results::` of
  `command:test-files -- --features tools --test end_to_end`.
- The live runs against GitHub's registry and ECR, with a person's
  credential. The one on GitHub's registry says how it answers a
  `cache/runs` that was never pushed.
- The time of a changed crate's checks after an edit of one line, before this
  change and after it, which `tasks.md` asks of the report. It was not
  measured, since it needs those checks to run.

## What holds, by reading

| spec | read in |
|---|---|
| `cache-keeping` | `named.rs`, `prune.rs`, `results.rs`, and `tests/core/{named,prune}.rs` |
| `seam-contracts` | `timber-seams`: `landing.rs`, `store.rs`, `error.rs` |
| `sluice-landing` | `landing/sluice/{mod,commit}.rs`, `landing/whole.rs`, and `landing_sluice.rs` |
| `branch-landing` | `landing/branch/mod.rs`, and `landing_branch.rs` |
| `registry-store`, `layout-store` | `store/registry/mod.rs`, `store/layout/mod.rs`, with their tests |
| `seam-fakes`, `conformance-suite` | `timber-fakes`, `timber-conformance` |
| `host-bindings` | `bindings/mod.rs`, and `bindings/tests.rs` |
| `command-line` | `commands/prune.rs`, and `signed_results.rs` |

Each requirement and scenario has code that meets it, and the tests that
`tasks.md` names are there. A line of a whole name and a whole hash with
other white space between them is answered as in a form that is not known, so
it keeps each signed result: `is_plainly_broken` in `commit.rs` reads the two
parts again with one space, and
`a_broken_line_is_told_from_one_in_a_form_that_is_not_known` holds the line
with two spaces. The site's pages `stores`, `landings` and `self-hosting` say
the same as the specs.
