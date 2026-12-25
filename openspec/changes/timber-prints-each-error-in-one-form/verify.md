# Verify

Read at d324224dc, against the bolt's head 5ed68543a. The checks pass and
OpenSpec's own commands pass. Two pages of the site say what the code does
not do, so the change is not archived. No fault was found in the code.

## What falls short

1. **`site/src/content/docs/guides/integrations/surfaces.mdx:166-168` still
   names the old field `at`.** It says that each version's `runs` in
   `timber status --json` is "a list of `installation`, `converged_at` and
   `at`, the moment of the apply that reported it". The command prints
   `reported_at` (`crates/timber-core/src/status.rs`, `RunsOn`), as the delta
   of `installation-status` requires and as the table on the same page says.
   Task 4.3 has this page's times corrected.
2. **`site/src/content/docs/reference/errors.mdx`, "The exit codes", is wrong
   for four commands.** It says "A command that gives several answers exits
   with the worst of them: 3, then 1, then 4, then 0", with `timber status`
   and `timber policy` as the only exceptions.
   - `timber sync`, `timber push` and `timber prune` count a part that is
     absent as an answer, so they exit 0 and not 4
     (`commands/sync.rs:200` and `:215`, `push.rs:116`, `prune.rs:72`). The
     spec `command-line` requires it of push and sync, and the test
     `sync_with_one_entry_gone_prints_one_rendered_and_one_absent_and_exits_0`
     holds it.
   - `timber verify --export` exits 1 where a store does not hold, with
     `"answer": "ok"` and no `error` (`commands/verify.rs:189-192`).
   Decision 8 of the design has the same sentence.
3. **`site/src/content/docs/reference/errors.mdx:6-8` is wrong for `timber
   check`.** It says that the document of `--json` "holds an answer or an
   error, never both". `timber check --json` prints `refusals`, a list whose
   entries each hold an `error`, and `installations`, with neither `answer`
   nor `error` at its root (`commands/check.rs:363-370`, and seen from the
   built binary).

## The second reading

**What is signed or stored.** Nothing changed.

- `git diff` from the bolt's head shows no change to the types `Promotion`,
  `Satisfied`, `Reported`, `Record` and what it holds, `Ask`, `Asked`,
  `LayoutRecord` or `FetchBody`, but for a comment on `LayoutRecord`. It shows
  none to the events, their materializers or the envelopes. The seconds of a
  signed body are taken out only as an answer is printed (`timed`), and the
  `payload` of a statement to sign keeps them.
- `Why` is held by `Refusal` alone. The drive's store records a refusal as
  `ActRefused`, whose `words` are the refusal's `Display`, which reads as
  before. No event, file or claim holds a `Why`.
- `Read` is held by a chain, the held reports, the held signed policies, the
  landing's answers and the printed answers. The store keeps the moment of
  its last read as a bare number in a file of its own (`keep_moment`). No
  event, file or claim holds a `Read`.
- `SyncFailure` and `PushRefusal` are held by `CloudSync` alone, made from
  the sync's health at each ask. No event, file or claim holds either.
- All four cross the socket in answers alone, never in an ask, and protocol
  10 parts the two forms.
- An event of before was not read from a real store with this build: the
  copies of this host's stores opened, and hold no record of the repository
  asked about. That it reads rests on the unchanged code and on the tests of
  the events' examples.

**The times.** A walk over real answers of this build found each time as text
under a name that ends in `_at`, and no number that is a moment: `status`,
`policy`, `verify`, `follow`, `publish`, `prune`, `rebuild`, `sync` and four
answers of the socket. The searched fields that stay numbers are lengths of
time, sizes and events' numbers. At the edges: 0 is `1970-01-01T00:00:00Z`.
Each second tried up to 9999-12-31T23:59:59Z reads back the same. A 29 February of a common
year, a month 13, a leap second and text of another length are
refused, with no panic. A second past the year 9999, up to the largest
number, prints with a longer year and no panic, and is not read back: a
command would answer it unreadable. Only a clock or a file set to such a
moment gives one, so it is not counted as a fault.

**The errors.** Each error that the walk met is one object with `kind`,
`message` and `next`, and no `answer` beside it. `message` is what the text
prints. `timber policy`, `timber status` and `timber init actions --force`
each ran as typed. After `timber init actions --branch <name>` leaves a file,
`next` names no branch, as the message did before: running it writes the
file for `main`. The design has it so.

**headwater.** Its reader, at 514f3c62 of its change, was compiled and run
over real answers of this build through `ask_held` and `list_releases`,
which call `ok` and `moment`. It read a head, its date, both moves, the
notes, `breaking` true and false, notes and `breaking` as errors inside an
answer, and a whole answer that is refused and one that is unreadable.

**timber-action.** Its main, 00c517a, was run over the same whole errors, an
absent channel with a `next`, and a file left by `init actions`. It gave the
right kind, message and commands, and read `publish` and `verify` as before.

**The plugin for herdr.** The documents that its tests render are written by
this build. An error with a message of three lines, two commands and two
members that it does not know showed each line and command, and no more.

**The exit codes, from the built binary.** 0 from `policy`, `status`,
`sync`, `push` and `prune`; 1 from a publish not landed, `check` and a file
left; 2 from `status --json --colour`, with the usage on standard error and
nothing on standard output; 3 from a verify whose store could not be read; 4
from a channel and a component that the policy does not declare.

## The checks

`sluice exec bolt/what-timber-writes-and-signs-has-its-lasting-form`, run
once with no command after it, exited 0: `passed: 28 tasks (26 replayed)`.
A replayed task gave the result recorded for the same inputs. The run left
out `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`,
`cli:dist-aarch64-darwin` and `site:release`, which run only on the pool.

It does not run the binary tier, `check-tools`, which this stage did not run
either. The scenario of the usage as text is tested only there, by
`error_form_usage_is_text_with_json`. The same command line was run by hand
on the built binary, as above.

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
| command-line | A command line that does not read prints its usage as text | met: run on the built binary; its test is in the binary tier |
| command-line | Each time in an answer is text in UTC | met: `tests/core/times.rs`, with what is signed or stored in seconds |
| versions-question | the four requirements | met: protocol 10, `error_form_of_a_question_with_no_drive_`, and the entry's JSON in `versions.rs` |
| channel-status | the two requirements | met: `asked_at` and `read_at` as text |
| installation-status | Where each version runs on the command line | met by the command; the guide says otherwise, above |
| herdr-plugin | the three requirements | met: the cases `errors:` of `tests/run.sh`, under bash and dash |
| site | The reference page lists each kind of error and each exit code | the tables are met, by the fault `errors` of `pages.mjs`; two sentences around them are wrong, above |

## For whoever lands the bolt

`sluice exec` says that this branch would conflict with main at 84d49ec, in
nine files, `protocol.rs` and `surfaces.mdx` among them. The workflow
follow-up in tasks.md covers taking main.
