# Tasks

Read the proposal, the design and the delta spec first, and check again each
fact that the design marks **check**. Every path is under
`crates/timber-command/src/profiles/landing/sluice/` unless it starts at the root.
Each check runs as `sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form -- <command>`, one at a time, and one that
names a test passes only where it reports that test as run.

## 1. The reader

- [x] 1.1 In `records.rs`, make `Run` and `RunResult` the run that both forms read to (design 3): `Run` holds the combination, the system, the results and `pushed`, and a result's `observed` is its outcome, or none for a replay. Move the serde form of sluice's own type into structs of their own that turn into `Run`. In `files.rs`, take the system and the replay from there and keep each refusal's words. Move the tests that read `outcome`, `replayed` or `claims.system` of a read run to the new fields, their cases unchanged. Check: `moon run command:test-files -- --lib profiles::landing::sluice::`
- [x] 1.2 Add `fixtures/test-result/statement.json`, the JSON of design 2 whole, and `TEST_RESULT_STATEMENT` for it in `mod.rs`'s `fixtures`, whose comment names sluice's change as the form's owner. Add `test_result.rs`, which turns a Test Result's predicate and subjects into `Run` (design 4), and have `record` read the predicate by the statement's type. Say both forms in the module comments of `records.rs`, `files.rs` and `test_result.rs`. A new test reads the fixture, signed by the tests' `signed`, and `NAMED` to equal runs, and again with a `url` and an unknown annotation on the executor. Check: `moon run command:test-files -- --lib profiles::landing::sluice::test_result::tests::one_run_reads_the_same_in_the_two_forms`
- [x] 1.3 A new test puts the signed fixture in a pool's bundle with `in_a_pools_bundle`, reads it to the run of the bare envelope, and writes it back byte for byte. Check: `moon run command:test-files -- --lib profiles::landing::sluice::test_result::tests::a_test_result_in_a_pools_bundle_reads_and_is_kept_whole`
- [x] 1.4 Refuse a statement of any other type in design 5's words, and add the case of `https://in-toto.io/attestation/test-result/v0.2` to the test of malformed records. Check: `moon run command:test-files -- --lib profiles::landing::sluice::records::tests::a_malformed_record_is_unreadable_naming_its_ref_and_path`
- [x] 1.5 Refuse a `configuration` with none or two of `combination` or `executor`, and a combination with no `gitCommit`, in design 5's words. A new test runs each case, and one more entry of another name, which reads. Check: `moon run command:test-files -- --lib profiles::landing::sluice::test_result::tests::a_test_result_names_one_combination_and_one_executor`
- [x] 1.6 Refuse a statement with no check, a check named by two subjects, checks on two systems and a subject with no `sha256`, in design 5's words. A new test runs each case, and reads a run whose subjects end in `@` to the empty system. Check: `moon run command:test-files -- --lib profiles::landing::sluice::test_result::tests::each_check_is_one_subject_on_one_system`
- [x] 1.7 Refuse a check with no outcome, a replay in a list, a check in both lists or twice in one, and a listed name that is no check's subject, in design 5's words. A new test runs each case. Check: `moon run command:test-files -- --lib profiles::landing::sluice::test_result::tests::each_check_passed_failed_or_was_replayed`
- [x] 1.8 Refuse a `result` that disagrees with `failedTests`, a `result` of `WARNED` and a name in `warnedTests`, in design 5's words. A new test runs each case, and reads a run of replays alone with `PASSED`. Check: `moon run command:test-files -- --lib profiles::landing::sluice::test_result::tests::the_result_agrees_with_the_lists`
- [x] 1.9 Hold a Test Result's files to `files::subjects` (design 4). A new test runs a file before any check, a file of a failed check and of a replayed one, a file named for another key, two files out of the byte order of their names, files with no `pushed`, and `pushed` with no file. Check: `moon run command:test-files -- --lib profiles::landing::sluice::test_result::tests::a_test_results_files_are_held_to_the_same_rules`
- [ ] 1.10 Read sluice's own form in a module of its own, `own.rs`, by one typed read of the whole payload, and have `record` read `predicateType` alone first and pick the reader by it (design 4). New tests hold the refusals, their places and the odd records that read, in the words of the reader at `5d3f009d2`. Check: `moon run command:test-files -- --lib profiles::landing::sluice::own::`
- [ ] 1.11 Read a Test Result typed, each object from an object alone and each member once (design 4), with `raw_value` of `serde_json` turned on in the crate. New tests run a member that stands twice, one of another shape, a list and a null among them, and what is passed over in any shape. Check: `moon run command:test-files -- --lib profiles::landing::sluice::test_result::`
- [ ] 1.12 Name the check and the file where a Test Result gives a file twice or out of the order of the names, in design 5's words. Check: `moon run command:test-files -- --lib profiles::landing::sluice::test_result::tests::a_test_results_files_are_held_to_the_same_rules`

## 2. What counts

- [x] 2.1 A new test in `records.rs` gives `verdicts` a replay in each form with the one pass on its key and system in the other form, a pass on another system beside it, and a Test Result of another combination under the landing's path. Each replay gives the one pass with that pass's own envelope, and the other combination gives none. Check: `moon run command:test-files -- --lib profiles::landing::sluice::records::tests::a_replay_rests_on_a_pass_in_either_form`
- [x] 2.2 In `published.rs`, add the signed fixture as a fifth landing, so that both tests there hold it to the verdicts and the version of the other four. Say it in the module's comment. Check: `moon run command:test-files -- --lib profiles::landing::sluice::published::`

## 3. The page and the lints

- [x] 3.1 In `site/src/content/docs/guides/integrations/landings.mdx`, say in sluice's row that a signed result is in-toto's Test Result or sluice's own form of before, that both count alike, and that a replay is marked on its subject. Speak of any project. Check: `moon run site:build`
- [x] 3.2 Format the crate with `cargo fmt` and fix what its lint names. Check: `moon run command:lint`
- [ ] 3.3 Format and lint the crate again with the readers of 1.10 to 1.12 in it. Check: `moon run command:lint`
