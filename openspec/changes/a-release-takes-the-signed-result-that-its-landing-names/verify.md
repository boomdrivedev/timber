# Verify

Read at `ba65ef97b`. One requirement is not met, so the change is not
archived.

## Checks

`sluice exec bolt/timber-reaches-the-clouds-registry`, run once: exit 0,
"passed: 27 tasks (25 replayed)". It leaves out `cli:dist-*` and
`site:release`, which run only on the pool. No gate runs the binary tier
(`--features tools --test end_to_end`) and this stage did not: its tests
were read, not run. The live registry runs are by hand, with a person's
credential.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 31 of 31 tasks.
- `openspec validate --strict`: the change is valid.

## Found work

**publishing, "A result in a root that the repository left is copied".**
The requirement has a publish "put each file that it names and that root
holds, and then the result, into the bound root", where "it" is the
result. `verdicts` in `crates/timber-core/src/results.rs` copies only the
files of the checks that the landing's lines name: its loop reads
`verdict.files` of the results in `named`, and `said` has dropped the
other checks of the run by then.

A result in the root left that passed `web:dist` and `web:docs`, each with
a file, and that the landing names for `web:dist` alone, is so copied
without the file of `web:docs`:

- The bound root holds a result without a file that it names, which
  cache-push's "A push writes the signed result last" says never stands.
- A later landing that names the same result for `web:docs` finds the
  result in the bound root, so no root left is read, and the publish is
  refused for a lost file that the root left still holds.

Both follow from reading the code; no test was run for them.
`a_result_in_a_root_left_is_copied_after_its_files` has one check in each
result, so it does not cover this. To mend: copy the files of every check
in the result, and add that case to the test.

## The rest

Each other requirement and scenario of the 14 delta specs was read against
the code and its tests, and no other shortfall was found.
