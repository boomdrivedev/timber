# Verify

Read at `43a8d3d3c`. The checks pass and every requirement and scenario is
met, so the change is archived.

## Checks

`sluice exec bolt/timber-reaches-the-clouds-registry`, run once: exit 0,
"passed: 27 tasks (13 replayed)". It leaves out `cli:dist-*` and
`site:release`, which run only on the pool. No gate runs the binary tier
(`--features tools --test end_to_end`) and this stage did not: its tests
were read, not run. The live registry runs are by hand, with a person's
credential.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 32 of 32 tasks.
- `openspec validate --strict`: the change is valid.
- Each modified requirement is in the main specs under its name, and keeps
  every scenario that it has there.

## Requirements

Each requirement and scenario of the 14 delta specs was read against the
code and its tests, and no shortfall was found.

publishing, "A result in a root that the repository left is copied":
`verdicts` in `crates/timber-core/src/results.rs` copies the files of every
check in the result, named by the landing or not, and then the result.
`a_result_in_a_root_left_is_copied_with_the_files_of_its_other_checks`
holds it to a run with a check that no line names.

## For the landing

sluice says that the branch would conflict with main, in seven source files
and `openspec/specs/seam-contracts/spec.md`. It lands in its bolt, so that
is for the bolt's merge with main.
