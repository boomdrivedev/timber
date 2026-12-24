# Tasks

Every command runs from the checkout's root as written, one at a time. A check
that names a test passes only when the test ran, never when its filter matched
none. Each new Rust test begins its name with `format_`. Read design.md's
"Facts for the builder to check again" first, and correct the design where the
code has moved.

## 1. The check of an export

- [ ] 1.1 In `crates/timber-verify/src/export.rs`, add `Format`, give `Document` the field `format` first, and let `Document::read` read `format` before the rest, with the words of design 3. Bring the comments of the module, `Document` and `read` to it. Give the field to each `Document` built in the workspace (design, fact 2) and the member to each inline document of this file's tests (fact 3), and hold each document that lacks a member to that member's name in the answer. Test that a written document begins with `format` and reads back; the later formats `boomdrive-export/2` and `boomdrive-export/100000000000000000000`, with an unknown member, with `heads` missing, and with `format` last; the values `acme/1`, `boomdrive-export/0`, `boomdrive-export/01`, the number 1 and `null`; and no `format`. Hold each answer to the exact words. Verify with `sluice exec main -- moon run verify:test-files -- --lib export::tests::`.
- [ ] 1.2 In the tests of `crates/timber-verify/src/module.rs`, test `format_later_beside_one_that_reads`: the later document is unreadable, naming `timber_d1.json`, `boomdrive-export/2` and a newer timber; Boom's store is answered; and the export does not hold. Verify with `sluice exec main -- moon run verify:test-files -- --lib module::tests::format_`.
- [ ] 1.3 Add the line `  "format": "boomdrive-export/1",` as the second line of the nine example documents (design 4), and change no `answer.json`, no `trust.toml` and no `at`. Verify with `sluice exec main -- moon run verify:test-files -- --test verify each_example_answers_as_written`, and with `git diff --stat -- crates/timber-verify/tests/exports`, which names nine files of one added line each. Commit them before 1.4.
- [ ] 1.4 In `write_every_case` of `crates/timber-verify/tests/verify/exports.rs`, write the example `newer-format` with the document of design 4. Write the examples with `sluice exec main -- env TIMBER_VERIFY_EXPORTS=write cargo test -p timber-verify --test verify each_example_answers_as_written`, the variable after `--` since `sluice exec` hands on none set before it, and check that the other examples' documents still begin with `format`. Then restore every example but the new one with `git restore -- crates/timber-verify/tests/exports`, which leaves the untracked new folder. Read its `answer.json`: Boom's store is answered, and `timber_d1.json` is unreadable with design 3's words. Verify with `sluice exec main -- moon run verify:test-files -- --test verify each_example_answers_as_written`.
- [ ] 1.5 Verify that the WebAssembly build gives each example's text, `newer-format` among them, with `sluice exec main -- moon run verify:module`.
- [ ] 1.6 Lint the crate with `sluice exec main -- moon run verify:lint`, and mend what it names in `crates/timber-verify`.

## 2. The command line and the site

- [ ] 2.1 In the tests of `crates/timber/src/commands/command_line.rs`, give the document of `verify_export_unreadable_document_exits_3_naming_it` its `format`, and hold the answer to the member that it lacks. Test `verify_export_later_format_exits_3_naming_it`: the text names the file, `boomdrive-export/2` and a newer timber, and the other store holds. Verify with `sluice exec main -- moon run cli:test-files -- --lib verify_export_`, which replays the example `newer-format` through the command too.
- [ ] 2.2 Lint the command line with `sluice exec main -- moon run cli:lint`, and mend what it names in `crates/timber/src/commands/command_line.rs`.
- [ ] 2.3 In "Verifying a drive's export" of `site/src/content/docs/how-it-works.mdx`, name `format` first among what each document holds. Add a short paragraph: `format` is `boomdrive-export/1`, `verify` reads it before the rest, and an export in a later format is answered by that format's name and the word that a newer timber reads it, so a file kept for years says how to read it. Verify with `sluice exec main -- moon run site:build`.
