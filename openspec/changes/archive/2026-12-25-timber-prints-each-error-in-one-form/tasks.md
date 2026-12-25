# Tasks

Every command runs from the checkout's root as written, one at a time. A
check that names a test passes only when the test ran, never when its filter
matched none. Each new Rust test begins its name with `error_form_`, or with
`time_form_` where it is of a time. Read
design.md's "Facts for the builder to check again" first, and correct the
design where the code has moved.

## 1. The form

- [x] 1.1 In `crates/timber-seams/src/error.rs`, add `SeamError::message()` and `SeamError::next()` (design 3, 4). Test the message of each kind with and without the source's words, words that end with and without a line's end, an unrecorded refusal, and each row of design 4's table. Verify with `sluice exec main -- moon run seams:test-files -- --lib error::tests::error_form_reason_`.
- [x] 1.2 In the same file, let `answer_json` give `error` with `kind`, `message`, `next` and the reason's own members (design 1, 2), and rewrite its comment. Replace the property `answer_json_names_each_answer_that_is_not_one` with `error_form_json_`: for any error, one key `error`, no `answer`, the right `kind`, the reason's members as serde writes them, and the source's words whole in `message`. Verify with `sluice exec main -- moon run seams:test-files -- --lib error::tests::error_form_json_`.
- [x] 1.3 Add `utc_text` to `error.rs`, over `utc` and `utc_seconds`, and give `Read::Kept`, `Why::NotLandedAsFetched`, `SyncFailure` and `PushRefusal` the names and the text of the design's table (design 9). Test that each writes text under its new name, reads back to the same second, and refuses a number. Verify with `sluice exec main -- moon run seams:test-files -- --lib time_form_`.
- [x] 1.4 Lint the crate with `sluice exec main -- moon run seams:lint`, and mend what it names in `crates/timber-seams`.

## 2. The core and the module

- [x] 2.1 Give the new form to the tests of `crates/timber-core` that read an error's JSON: the module of `src/versions.rs`, and `check.rs`, `follow.rs`, `in_force.rs`, `status.rs` and `verify.rs` of `tests/core/`. Correct the comments that describe the old form. Verify with `sluice exec main -- moon run core:test-files`.
- [x] 2.2 In `crates/timber-core/src`, print each time of the design's table as text under its new name, `Promotion` and `Reported` through the core's own form of them (design 9). Add `tests/core/times.rs` with `time_form_` tests: a whole status, a versions entry, the ask of a person's move, a held follow, a prune and a render hold no time as a number and each under its name; the claim's body, the statement to sign and the host's record of a layout keep their seconds. Give the crate's other tests the new form. Verify with `sluice exec main -- moon run core:test-files -- --test core time_form_`.
- [x] 2.3 Run the crate's tests again over both forms with `sluice exec main -- moon run core:test-files`.
- [x] 2.4 Give both forms to `crates/timber-conformance/src/core`, where `surfaces.rs`, `status.rs`, `layouts.rs` and `publish.rs` read an answer's JSON. Verify with `sluice exec main -- moon run conformance:test-files`.
- [x] 2.5 Give the new form to the tests in `crates/timber-verify/src/module.rs` and `src/export.rs`. Verify with `sluice exec main -- moon run verify:test-files -- --lib`.
- [x] 2.6 Write again `answer.json` of each example that holds an error (design, fact 5), and no other file of an example: a write of every case makes new keys. Read each difference: only the error's form changes. Verify with `sluice exec main -- moon run verify:test-files -- --test verify`.
- [x] 2.7 Verify that the WebAssembly build gives the same texts with `sluice exec main -- moon run verify:module`.
- [x] 2.8 Lint the core with `sluice exec main -- moon run core:lint`, and mend what it names in `crates/timber-core`.
- [x] 2.9 Lint the check's crate with `sluice exec main -- moon run verify:lint`, and mend what it names in `crates/timber-verify`.
- [x] 2.10 Lint the conformance suite with `sluice exec main -- moon run conformance:lint`, and mend what it names in `crates/timber-conformance`.

## 3. The commands

- [x] 3.1 In `crates/timber-command/src/render.rs`, let `not` print `SeamError::message()` under its indent. Test that the text of a refusal with a source's words is the `message` of its JSON, and that an indent stands before timber's own lines alone. Verify with `sluice exec main -- moon run command:test-files -- --lib render::tests::error_form_`.
- [x] 3.2 In `crates/timber-command/src/commands/check.rs`, move `file`, `entry` and `claim` into `error`, with the rule's words as `message` (design 3, 5), and give its tests the new form. Verify with `sluice exec main -- moon run command:test-files -- --lib commands::check::tests`.
- [x] 3.3 In `crates/timber-command/src/commands/init.rs`, move `left` into `error`, with the file's words as `message` and `timber init actions --force` in `next`, and give `init_actions_a_file_left_as_json` the new form. Verify with `sluice exec main -- moon run command:test-files -- --lib init_actions_`.
- [x] 3.4 Give the new forms, of an error and of a time, to the other tests of `src/commands/command_line.rs`, `sync.rs` and `apply.rs`. Add there `error_form_` tests for the command-line spec's scenarios: a publish not landed, one channel's chain unreadable inside a status, a channel that the policy does not declare, and a store that cannot be read. Verify with `sluice exec main -- moon run command:test-files -- --lib commands::`.
- [x] 3.5 In `crates/timber-command/tests/end_to_end/cli.rs`, add `error_form_usage_is_text_with_json`: the built binary with `status --json --colour` prints the usage on standard error, nothing on standard output, and exits 2. Verify with `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end error_form_usage_`.

## 4. The serving process

- [x] 4.1 Make `PROTOCOL` 10 in `crates/timber-command/src/profiles/drive_store/drive/protocol.rs`, say in its comment what version 10 changes beside what 9 does, and let the test of the `hello` name 10. Verify with `sluice exec main -- moon run command:test-files -- --lib profiles::drive_store::drive::protocol::tests`.
- [x] 4.2 Give the new forms to the tests in `src/commands/serve/`, with an `error_form_` test that a question that does not read is answered with an `error` that names `drive`, and that the connection answers the next one. Verify with `sluice exec main -- moon run command:test-files -- --lib commands::serve::`.
- [x] 4.3 In `site/src/content/docs/guides/integrations/surfaces.mdx`, correct the one answer form, the times, the table of `breaking`, the `hello` and "from protocol 8 on". Verify with `sluice exec main -- moon run site:build`.
- [x] 4.4 Give the new forms to the tests of `crates/timber-command/tests/end_to_end/` that read a time, `serve.rs`, `prune.rs`, `herdr_documents.rs` and `status_across_machines.rs`, and to those that read an error: `adapter.rs`, `cargo_served.rs`, `credentials.rs`, `npm_served.rs`, `push_after_landing.rs` and `status_across_machines.rs`, and any that `grep -rnE '"(absent|refused|unreadable)"' crates/timber-command/tests` finds beside them. Verify that they build and lint with `sluice exec main -- moon run command:lint`, and mend what it names in `crates/timber-command`.
- [x] 4.5 Run the test that reads an error across two machines with `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end status_across_machines::`.
- [x] 4.6 Run the tests of the push that reads one with `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end push_after_landing::`.
- [x] 4.7 Run the other tests of 4.4 that read an error or a time with `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end -- serve:: prune:: adapter:: credentials:: cargo_served:: npm_served::`. Two of them fail on macOS before this change: mend their port and the length of their socket's path.

## 5. The plugin for herdr

- [x] 5.1 Write the binary's documents again with `TIMBER_HERDR_DOCS=write`, and give the new forms by hand to the errors and the times in `plugins/herdr/tests/docs/kinds/` and `unreadable/`, one with a `next`. Verify with `sluice exec main -- moon run command:test-files -- --features tools --test end_to_end herdr_documents::`.
- [x] 5.2 In `plugins/herdr/lib/words.jq` and `bin/status.sh`, read `error` and show `kind`, `message` and `next` (design 7), and read each time as text by its new name (design 9). Write the frames again with `TIMBER_HERDR_FRAMES=write` and read each difference. In `tests/run.sh`, correct the lines that expect the old words, and test an error with a command, one with none, a kind that is not known, and a document in another form. Say in the plugin's `README.md` what an error shows. Verify with `sluice exec main -- moon run plugin-herdr:test-sh`.
- [x] 5.3 Verify the same under dash with `sluice exec main -- moon run plugin-herdr:test-dash`.

## 6. The reference page

- [x] 6.1 Write `site/src/content/docs/reference/errors.mdx` and its group in the sidebar of `site/astro.config.mjs` (design 8), name the page in `site/README.md`, and link to it from `integrations/surfaces.mdx`. The words and examples speak of any project. Verify with `sluice exec main -- moon run site:build`.
- [x] 6.2 In `site/scripts/pages.mjs`, add the fault `errors` for the page `reference/errors/index.html`, and test it in `pages.test.mjs` on a small page that lacks `unreadable`, one that lacks a code, and the built page. Verify with `sluice exec main -- moon run site:test`.
- [x] 6.3 Verify that the change's specs still archive with `sluice exec main -- moon run root:changes`.

## 7. The newest main

- [x] 7.1 Take main at 84d49ec5f by a merge, keeping both sides' meaning: protocol 10 with the ask to take over, the `hello` with `version`, `managed`, `tree` and `built_by`, and each error and time that main prints in the two forms. Verify that it all builds and lints with `sluice exec main -- moon run command:lint`.
- [x] 7.2 Write `answer.json` again of each example channel that holds an error (design, fact 5), and no other file of an example. Verify with `sluice exec main -- moon run verify:test-files`.
- [x] 7.3 Verify that the WebAssembly build gives the same texts with `sluice exec main -- moon run verify:module`.
- [x] 7.4 Run the tests of the seams, the core and the conformance suite over what main brings with `sluice exec main -- moon run seams:test-files core:test-files conformance:test-files`.
- [x] 7.5 Give the new forms to main's tests in `crates/timber-command`, `publish_no_outputs.rs` and `followed_channels.rs` among them. Verify with `sluice exec main -- moon run command:test-files`.

## 8. What the pages say

- [x] 8.1 In `site/src/content/docs/guides/integrations/surfaces.mdx`, name `reported_at` where the page describes each version's `runs` in `timber status --json`. Verify with `sluice exec main -- moon run site:build`.
- [x] 8.2 In `site/src/content/docs/reference/errors.mdx`, give the exit codes as the commands give them, the commands that differ from the worst of their answers among them, and the lists that `timber check` prints (design 8). Verify with `sluice exec main -- moon run site:test`.

## 9. The command that helps where a file is left

- [x] 9.1 In `crates/timber-command/src/commands/init.rs`, name the branch asked for in `next` and in the words of a file left (design 4). Test that the command in `next`, run as it is given, writes the file asked for, on `main`, on another branch and on one whose name a shell would not read plainly. Verify with `sluice exec main -- moon run command:test-files -- --lib -- init_actions_ error_form_a_file_left_`.

## 10. One rule for the exit codes, and one form of the branch

- [x] 10.1 In `crates/timber-command/src/commands/init.rs`, give `--branch=<name>` in `next` and in the words of a file left, for every branch other than `main` (design 4). Let the test that runs the command in `next` hold a name with a dash at its start, one with a space and one with a quote. Verify with `sluice exec main -- moon run command:test-files -- --lib -- init_actions_ error_form_a_file_left_`.
- [x] 10.2 In `site/src/content/docs/reference/errors.mdx`, give the exit code as the worst of the answers to what was asked, and keep in the table only the commands whose code does not follow from that rule (design 8). Verify with `sluice exec main -- moon run site:test`.
- [x] 10.3 Run the tests that design 8 names for the first deploy of a site and for each row of that table with `sluice exec main -- moon run command:test-files -- --lib -- a_site_deployed_exits_0_ error_form_of_one_chain_unreadable_ policy_as_text_shows_the_layout_absent_ sync_with_ a_range_holding_ push_with_one_archive_missing_ verify_export_failed_head_ a_key_or_a_sign_in_missing_`.
- [x] 10.4 In the row of `timber sync` in `site/src/content/docs/reference/errors.mdx` and in the table of design 8, say that a layout left as it was adds the code of the `error` in its `because`. Verify with `sluice exec main -- moon run command:test-files -- --lib -- sync_whose_layout_cannot_be_refreshed_`.

## Workflow follow-up

- Before the bolt lands, whoever lands it checks that headwater reads both
  forms of an error and `moved_at` as text, and has reached each computer
  (design, Migration Plan, 1). On 25 December 2026 no commit of headwater
  reads either.
- timber-action reads both forms on its main. Its version 2 is the first that
  runs this timber (design, Migration Plan, 2).
- Where main moves again before the bolt lands, its new tests and answers take
  both forms, and the socket's protocol stays above main's (design, facts 3
  and 6).
