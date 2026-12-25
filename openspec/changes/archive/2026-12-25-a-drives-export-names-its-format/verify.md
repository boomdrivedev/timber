# Verification

The checks pass, every task is done, and the work meets each requirement and
scenario of the specs. Read at `666b0afa2`, against
`bolt/what-timber-writes-and-signs-has-its-lasting-form` as `sluice exec` read
it, at `8c493a2`.

## The checks

`sluice exec` with that branch and no command, on `666b0afa2`, ended with exit
0: "passed: 20 tasks (18 replayed)", "recorded already under their keys for
666b0af". Most of the tasks were therefore replayed from earlier passes on the
same inputs, and did not run again. `verify:test`, `verify:module`,
`verify:lint`, `command:test`, `command:lint`, `site:build` and `site:test` are
among them. It left out `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
`cli:dist-aarch64-darwin` and `site:release`, which run only in the forge.

The command was first given from the change's own folder by mistake. sluice
refused that folder as no repository, exit 3, before any check, so the run above
is the only one that ran a check.

## OpenSpec

- `openspec instructions apply --change a-drives-export-names-its-format --json`:
  9 of 9 tasks done.
- `openspec validate a-drives-export-names-its-format --strict`: valid.

## The specs

Each test named passed in the checks above. Those that begin with `format_`,
`document_`, `answer_` or `leaf_` are in `crates/timber-verify/src/export.rs`
unless `module.rs` is named, and those that begin with `verify_export_` are in
`crates/timber-command/src/commands/command_line.rs`.

### export-verification

- **A document's format is read before its other members**: `Document::read`
  reads `format` alone, then the document.
  - A format that verify reads: `format_begins_a_written_document_and_reads_back`
    and `document_with_only_a_whole_log`.
  - A later format with members of its own, and the format as the last member:
    `format_of_a_later_number_names_a_newer_timber`, which holds one exact
    answer for the three texts.
  - A later format beside one that reads: `format_later_beside_one_that_reads`
    in `module.rs`, and the example `newer-format`.
- **A later format is answered as needing a newer timber**:
  `format_of_a_later_number_names_a_newer_timber`, with the numbers 2, 10 and
  100000000000000000000, and `verify_export_later_format_exits_3_naming_it`.
- **A format of no export is answered with what to write**:
  `format_that_is_not_there_gives_the_member_to_hold` and
  `format_of_no_export_gives_the_member_to_hold`, which hold the exact words,
  and those name no newer timber.
- **An export holds one document for each store**:
  - Two stores: `answer_two_stores_in_file_order`.
  - A folder with no document: `verify_export_empty_folder_exits_4`.
  - A document that does not read: `document_with_a_member_of_no_form`, which
    leaves out each of the other required members in turn and holds the answer to
    its name; `answer_unreadable_document_leaves_the_rest`; and
    `verify_export_unreadable_document_exits_3_naming_it`.
- **A document's members are named**: `document_with_only_a_whole_log` and
  `document_with_a_member_of_no_form`.

### verify-module

- **The module answers as verify of an export does**: `verify:module` answers
  each of the nine examples as written, `newer-format` among them, from the
  WebAssembly build. `verify_export_prints_each_examples_answer` holds the
  command to the examples too. The new scenario is also held by
  `format_later_beside_one_that_reads` in `module.rs`.

## The design

- The words in `Format::read` are those of decision 3, and the module, the
  command and the example's `answer.json` give the same.
- Nine example documents gained one line each. No `answer.json`, `trust.toml`
  or `at` of an example that stood before changed.
- The site names `format` first among what a document holds, and says what a
  later one answers.

## What is open

Nothing for this change. The time that the second reading of a large document
takes was not measured, as the design's risks say.
