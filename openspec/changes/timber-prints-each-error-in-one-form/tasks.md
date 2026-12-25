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

- [x] 3.1 In `crates/timber/src/render.rs`, let `not` print `SeamError::message()` under its indent. Test that the text of a refusal with a source's words is the `message` of its JSON, and that an indent stands before timber's own lines alone. Verify with `sluice exec main -- moon run cli:test-files -- --lib render::tests::error_form_`.
- [x] 3.2 In `crates/timber/src/commands/check.rs`, move `file`, `entry` and `claim` into `error`, with the rule's words as `message` (design 3, 5), and give its tests the new form. Verify with `sluice exec main -- moon run cli:test-files -- --lib commands::check::tests`.
- [x] 3.3 In `crates/timber/src/commands/init.rs`, move `left` into `error`, with the file's words as `message` and `timber init actions --force` in `next`, and give `init_actions_a_file_left_as_json` the new form. Verify with `sluice exec main -- moon run cli:test-files -- --lib init_actions_`.
- [x] 3.4 Give the new forms, of an error and of a time, to the other tests of `src/commands/command_line.rs`, `sync.rs` and `apply.rs`. Add there `error_form_` tests for the command-line spec's scenarios: a publish not landed, one channel's chain unreadable inside a status, a channel that the policy does not declare, and a store that cannot be read. Verify with `sluice exec main -- moon run cli:test-files -- --lib commands::`.
- [x] 3.5 In `crates/timber/tests/end_to_end/cli.rs`, add `error_form_usage_is_text_with_json`: the built binary with `status --json --colour` prints the usage on standard error, nothing on standard output, and exits 2. Verify with `sluice exec main -- moon run cli:test-files -- --features tools --test end_to_end error_form_usage_`.

## 4. The serving process

- [x] 4.1 Make `PROTOCOL` 10 in `crates/timber/src/profiles/drive_store/drive/protocol.rs`, say in its comment what version 10 changes and that 9 is main's, and let the test of the `hello` name 10 and count 8 and 9 among the versions before. Verify with `sluice exec main -- moon run cli:test-files -- --lib profiles::drive_store::drive::protocol::tests`.
- [x] 4.2 Give the new forms to the tests in `src/commands/serve/`, with an `error_form_` test that a question that does not read is answered with an `error` that names `drive`, and that the connection answers the next one. Verify with `sluice exec main -- moon run cli:test-files -- --lib commands::serve::`.
- [x] 4.3 In `site/src/content/docs/guides/integrations/surfaces.mdx`, correct the one answer form, the times, the table of `breaking`, the `hello` and "from protocol 8 on". Verify with `sluice exec main -- moon run site:build`.
- [x] 4.4 Give the new forms to the tests of `crates/timber/tests/end_to_end/` that read a time, `serve.rs`, `prune.rs`, `herdr_documents.rs` and `status_across_machines.rs`, and to those that read an error: `adapter.rs`, `cargo_served.rs`, `credentials.rs`, `npm_served.rs`, `push_after_landing.rs` and `status_across_machines.rs`, and any that `grep -rnE '"(absent|refused|unreadable)"' crates/timber/tests` finds beside them. Verify that they build and lint with `sluice exec main -- moon run cli:lint`, and mend what it names in `crates/timber`.
- [x] 4.5 Run the test that reads an error across two machines with `sluice exec main -- moon run cli:test-files -- --features tools --test end_to_end status_across_machines::`.
- [x] 4.6 Run the tests of the push that reads one with `sluice exec main -- moon run cli:test-files -- --features tools --test end_to_end push_after_landing::`.
- [x] 4.7 Run the other tests of 4.4 that read an error or a time with `sluice exec main -- moon run cli:test-files -- --features tools --test end_to_end -- serve:: prune:: adapter:: credentials:: cargo_served:: npm_served::`. Two of them fail on macOS before this change: mend their port and the length of their socket's path.

## 5. The plugin for herdr

- [x] 5.1 Write the binary's documents again with `TIMBER_HERDR_DOCS=write`, and give the new forms by hand to the errors and the times in `plugins/herdr/tests/docs/kinds/` and `unreadable/`, one with a `next`. Verify with `sluice exec main -- moon run cli:test-files -- --features tools --test end_to_end herdr_documents::`.
- [x] 5.2 In `plugins/herdr/lib/words.jq` and `bin/status.sh`, read `error` and show `kind`, `message` and `next` (design 7), and read each time as text by its new name (design 9). Write the frames again with `TIMBER_HERDR_FRAMES=write` and read each difference. In `tests/run.sh`, correct the lines that expect the old words, and test an error with a command, one with none, a kind that is not known, and a document in another form. Say in the plugin's `README.md` what an error shows. Verify with `sluice exec main -- moon run plugin-herdr:test-sh`.
- [x] 5.3 Verify the same under dash with `sluice exec main -- moon run plugin-herdr:test-dash`.

## 6. The reference page

- [x] 6.1 Write `site/src/content/docs/reference/errors.mdx` and its group in the sidebar of `site/astro.config.mjs` (design 8), name the page in `site/README.md`, and link to it from `integrations/surfaces.mdx`. The words and examples speak of any project. Verify with `sluice exec main -- moon run site:build`.
- [x] 6.2 In `site/scripts/pages.mjs`, add the fault `errors` for the page `reference/errors/index.html`, and test it in `pages.test.mjs` on a small page that lacks `unreadable`, one that lacks a code, and the built page. Verify with `sluice exec main -- moon run site:test`.
- [x] 6.3 Verify that the change's specs still archive with `sluice exec main -- moon run root:changes`.

## Workflow follow-up

- Before the bolt lands, whoever lands it checks that headwater reads both
  forms of an error and `moved_at` as text, and has reached each computer
  (design, Migration Plan, 1). On 25 December 2026 no commit of headwater
  reads either.
- timber-action reads both forms on its main. Its version 2 is the first that
  runs this timber (design, Migration Plan, 2).
- As the bolt takes main, main's tests and new answers take both forms, and
  the socket's protocol stays 10 (design, fact 6).
