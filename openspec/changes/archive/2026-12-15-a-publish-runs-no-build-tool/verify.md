# Verify

The verify stage of `a-publish-runs-no-build-tool`, on
`change/a-publish-runs-no-build-tool` at `3ddc605e`, against
`bolt/a-publish-runs-no-build-tool` at `c062e75`.

Verdict: the checks pass and the work holds, so the change is archived
with this report.

## The repository's checks

`sluice exec bolt/a-publish-runs-no-build-tool`, run once with the
host's sluice (0.133.0), exited 0: 15 tasks passed, and sluice recorded
their results under their keys for `3ddc605`.

| project | tasks |
|---|---|
| root | format |
| nix | typecheck |
| seams | lint, typecheck |
| fakes | lint, typecheck |
| core | lint, typecheck |
| verify | lint, typecheck |
| conformance | lint, typecheck |
| cli | lint, typecheck, schema-generated |

No wider suite or layer was run.

## OpenSpec

- `openspec instructions apply --change a-publish-runs-no-build-tool --json`
  answers `state: all_done`: all 17 tasks are done.
- `openspec validate a-publish-runs-no-build-tool --strict` answers
  `Change 'a-publish-runs-no-build-tool' is valid`.

## The specs against the work

Each requirement of the six delta specs was read against the code, and
each test that the tasks name is there.

- **moon-build.** Every operation reads the common git directory
  first. Only `ensure` calls `version()`, and `report`,
  `left` and `restore` call no moon
  (`crates/timber/src/profiles/build/moon/mod.rs`). `archive.rs` reads
  the regular-file entries outside `.moon/`. It refuses a build
  identity that is not lower-case hexadecimal, and an entry that is
  absolute, leaves the checkout or leads through a link. It reads every
  entry before it writes a file. A failed task's report names no files.
  A passing task with no archive is absent. A restore whose archive is
  missing or holds logs alone is absent. Tests:
  `the_reads_run_no_moon`, `ensure_reads_the_version_first`,
  `a_failed_tasks_report_names_no_files`,
  `a_passing_tasks_report_names_its_archived_files_alone`,
  `a_passing_task_with_no_archive_is_absent`,
  `a_missing_repository_is_unreadable_for_ensure_report_and_left` (which
  asks restore too), `left_with_no_moon_answers_from_the_checkout`,
  `an_archive_removed_after_the_run`, and the five `restore_*` tests
  and five `archive::` tests.
- **seam-contracts.** `Build` has ensure, report, left and restore, and
  restore's comment cites
  `a-publish-with-verdicts-asks-the-build-seam-for-nothing`
  (`crates/timber-seams/src/build.rs`). `Why::Unchecked` replaces
  `Why::Unnamed`, with both forms of its words
  (`crates/timber-seams/src/error.rs`).
- **seam-fakes.** `FakeBuild::restore` answers the given build
  identity, a pass and the scripted files, or absent `output <name> at
  <revision>`. It records the revision, the output with its task and the
  build. Tests: `restore_answers_what_a_test_scripted` and
  `restore_of_an_output_not_scripted_is_absent`.
- **publishing.** `Run::component` asks the build nothing for a
  component with no outputs. With no verdicts, it ensures once and then
  reports each output. With verdicts, `Run::restored` judges each
  output in declared order with `by_task` (unchecked, failed verdict,
  the first passing verdict). It then renders only the entries of the
  outputs' build identities, refuses `NotInStore` at the first output
  that has no rendered entry, and restores each output. All of this
  happens before the name is claimed
  (`crates/timber-core/src/publish.rs`). Each scenario has its test in
  `crates/timber-core/tests/core/publish.rs`, among them
  `a_restore_that_answers_absent_is_the_publishs_answer_and_claims_nothing`,
  which checks that no tag is claimed and nothing is put.
- **conformance-suite.** The build group renames the scenario to "a
  tool that cannot be reached", in which only ensure is unreadable, and
  adds "an output restored with no tool" through `BuildRig::rendered`,
  for the fake rig and for `MoonRig`. The publish group's refusals
  follow `Why::Unchecked` and the join by task.
- **host-bindings.** The bound moon build is asked to ensure on a
  landing with no verdicts and to restore on a landing with verdicts. The
  binary tier covers this with
  `timbers_two_archives_are_published_from_their_cache_entries_with_no_moon`
  and `a_repository_that_declares_no_outputs_publishes_with_no_moon`.

The site's builds page names four operations and describes restore,
the publish with verdicts, and the moon row as built.

## Notes

- The moon-build scenario "moon is not there" requires that report
  answers absent where moon does not exist and nothing was ensured. The
  code does this: `report` runs no moon, and it answers absent where no
  checkout was made. No test asks report with a missing moon. The
  conformance scenario "a tool that cannot be reached" asserts only
  ensure. This does not block the change.
- The build group's scenario "a build that cannot be reached" is renamed
  above the marker that says nothing above it changes. Task 3.4 and the
  conformance-suite delta both ask for this rename.
- The site puts "a component with no outputs asks the build nothing" in
  the contract paragraph, not in the moon row. The page says it once.
- These are left for the workflow's follow-up: the person accepts the
  proposed claim
  `the-moon-build-reads-an-outputs-files-from-its-archive-in-the-checkout`
  in Boom, and ops publishes the first version that carries this change
  and moves the timber tag that the `ci.yml` and `sluice.yml` jobs name.
