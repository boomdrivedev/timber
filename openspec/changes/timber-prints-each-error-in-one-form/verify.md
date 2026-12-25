# Verify

Read at d324224dc, against the bolt's head 5ed68543a. The checks pass and
OpenSpec's own commands pass. The work falls short in one place, so the
change is not archived.

## What falls short

**`site/src/content/docs/guides/integrations/surfaces.mdx:166-168` still
names the old field `at`.** On what `timber status --json` prints, it says:

> Each version published carries `runs` in the one answer form: a list of
> `installation`, `converged_at` and `at`, the moment of the apply that
> reported it

The command prints `reported_at` there
(`crates/timber-core/src/status.rs`, `RunsOn`), as the delta of
`installation-status` requires ("a list of `installation`, `converged_at`
and `reported_at`, the moment of the apply that reported it"). Task 4.3 and
decision 8 of the design have this page corrected where it describes the
times. The table of the versions question on the same page already says
`reported_at`, so the page disagrees with itself. The fix is that one name.

## The checks

`sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form`, run
once with no command after it, exited 0: `passed: 28 tasks (26 replayed)`.
A replayed task gave the result recorded for the same inputs. The run left
out `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
`cli:dist-aarch64-darwin` and `site:release`, which run only on the pool.

It does not run the binary tier, `check-tools`, which this stage did not run
either. The scenario of the usage as text is proved only there, by
`error_form_usage_is_text_with_json`. That test was read and not run here.

## OpenSpec

- `openspec instructions apply --change timber-prints-each-error-in-one-form
  --json`: `all_done`, 32 of 32 tasks.
- `openspec validate timber-prints-each-error-in-one-form --strict`: `Change
  'timber-prints-each-error-in-one-form' is valid`.
- `openspec archive` was not run.

## The requirements

Each was read against the code and its tests.

| Spec | Requirement | Found |
|---|---|---|
| command-line | Every answer is readable by a program on request | met: `answer_json`, and the tests `error_form_json_`, `error_form_of_a_publish_not_landed_` and `error_form_of_one_chain_unreadable_` |
| command-line | Init actions' answer is readable by a program | met: `init_actions_a_file_left_as_json` |
| command-line | An error's message is the reason in timber's words and the source's | met: `SeamError::message`, which the text prints too |
| command-line | An error names the commands that help | met: `SeamError::next`, each row of the design's table tested |
| command-line | An error's further members stand beside its message | met. The tests of `timber check` hold `kind`, `file`, `entry` and `claim`, and none holds a broken rule's `message` and `next`, which the code sets |
| command-line | A command line that does not read prints its usage as text | met as read; its test is in the binary tier |
| command-line | Each time in an answer is text in UTC | met: `tests/core/times.rs`, with what is signed or stored in seconds |
| versions-question | the four requirements | met: protocol 10, `error_form_of_a_question_with_no_drive_`, and the entry's JSON in `versions.rs` |
| channel-status | the two requirements | met: `asked_at` and `read_at` as text |
| installation-status | Where each version runs on the command line | met by the command; the site's page says otherwise, above |
| herdr-plugin | the three requirements | met: the cases `errors:` of `tests/run.sh`, under bash and dash |
| site | The reference page lists each kind of error and each exit code | met: the fault `errors` of `pages.mjs`, on small pages and the built one |

## For whoever lands the bolt

`sluice exec` says that this branch would conflict with main at 84d49ec, in
nine files, `protocol.rs` and `surfaces.mdx` among them. The workflow
follow-up in tasks.md covers taking main.
