# Verify

The verify stage's report on
`change/timber-reads-a-signed-run-that-names-its-files` at `768612283`,
cut from `bolt/timber-reads-a-run-that-names-its-files` at `1b17818bd`.

**Outcome: the checks pass, every task is done, the change validates
strictly, and the work meets each requirement and scenario of its spec.**

## The checks

`sluice exec bolt/timber-reads-a-run-that-names-its-files`, run once in
the place with no command after it, exited 0. moon completed 12 tasks and
none failed; sluice counted 11 passed and recorded 11 results for
`7686122`.

| project | tasks completed |
|---|---|
| `cli` | `cli:lint`, `cli:typecheck`, `cli:test` |
| `root` | `root:format`, `root:lint-biome`, `root:commits`, `root:changes` |
| `site` | `site:toolchain`, `site:install`, `site:build`, `site:test` |
| `nix` | `nix:typecheck` |

`cli:test` passed 912 library tests and 63 seam tests, with none failed
and none ignored. Each test that the tasks name is among them.

sluice left out four tasks that run only on the pool:
`cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
`cli:dist-aarch64-darwin` and `site:release`. No archive was built here.

## OpenSpec

- `openspec instructions apply --change timber-reads-a-signed-run-that-names-its-files --json`:
  state `all_done`, each of the 11 tasks, 1.1 to 3.3, done.
- `openspec validate timber-reads-a-signed-run-that-names-its-files --strict`:
  `Change 'timber-reads-a-signed-run-that-names-its-files' is valid`.

## The spec against the work

The tests are under `profiles::landing::sluice` in `crates/timber`.

| requirement | scenario | where the work meets it |
|---|---|---|
| A signed run that names its files is read | A host's run that names a file; A pool's run that names a file | `records::record` reads `files` and `pushed`; `records::tests::a_run_that_names_its_files_reads_in_both_forms` |
| | A run with neither | both members default to none; `files::tests::a_run_that_names_no_file_has_its_results_as_subjects`, and the record tests of runs with neither still pass |
| Each file is named by its check's key | A file named for another check's key; A name in another form; A digest in another form | `files::held_to_the_form`; `files::tests::a_file_named_in_another_form_is_unreadable`, whose reader `records::tests::read` holds each refusal to the remote, the ref and the path |
| Only a check that ran and passed names files | A failed check that names a file; A replayed check that names a file; One file named by two results | `files::held_to_the_form` and `files::subjects`; `files::tests::only_a_check_that_ran_and_passed_names_a_file_and_once` |
| A run says whether it pushed its files | Files with no word of the push; A push of no file | `files::subjects`; `files::tests::a_run_says_whether_it_pushed_exactly_where_it_names_files` |
| A run's subjects are its results and their files | Two files of one check; Subjects that say other than the results | `record` compares the statement's subjects with those of `files::subjects`; `records::tests::subjects_that_say_other_than_the_results_and_their_files_are_unreadable`, with all five cases |
| Naming files changes no verdict and no publish | The same verdicts | `published::a_run_that_names_its_files_gives_the_same_verdicts` |
| | The same version; A file whose digest is not its entry's | `published::a_landing_whose_runs_name_their_files_publishes_the_same_version`, which asserts that the entry's digest is not the one that the run names |

## The design against the work

- `Files` and `Pushed` keep their fields private to `files.rs`, and the
  refusals have design 3's words and order.
- sluice's example has the two SHA-256 digests that task 1.1 gives, and
  its signature verifies by the key in the proposal:
  `dsse::tests::sluices_example_is_kept_as_sluice_signed_it`.
- No seam type, core code, command output or event changes.
- The sluice row of the site's landings guide says what task 3.3 asks.
