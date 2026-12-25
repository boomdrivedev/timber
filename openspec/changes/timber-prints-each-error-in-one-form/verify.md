# Verify

Read at 0934a813d, against the bolt at 89aaf1a7b, from the common commit
84d49ec5f. The checks pass, OpenSpec's own commands pass, and each
requirement is met. One sentence of the site's reference page, and the same
sentence of the design, still say what the commands do not do, so the change
is not archived. No fault was found in the code.

## What falls short

**`site/src/content/docs/reference/errors.mdx`, "The exit codes", and
decision 8 of the design.** Both say that a command that gives several
answers exits with the worst of them, and name the commands that differ. The
page names `status`, `policy`, `sync`, `push`, `prune`, `verify --export` and
`init`. Five more commands print an `error` inside an answer and do not count
it in the exit code, and one that is named has a second case:

| command | the `error` that its exit code passes over | where |
|---|---|---|
| `timber apply` | `current`, what ran before, and `uncounted`: the exit is the report's alone | `commands/apply.rs:60-63` |
| `timber promote` | `store`, the channel's name in the store | `commands/promote.rs:98`, `timber-core/src/promotion.rs:114` |
| `timber follow` | the same `store` of a move made, and each of `reports` that a channel waits on | `commands/follow.rs:87-95`, `timber-core/src/after.rs:303` |
| `timber verify` | `notes` | `commands/verify.rs:110`, `timber-core/src/verify.rs:63` |
| `timber publish` | what it says of causes: `unread`, `why` and `visibility` | `commands/publish.rs:87-101` |
| `timber sync` | a version in `asked` that was judged for a range and refused, where the range holds another | `commands/sync.rs:235-249` |

`apply` meets this in ordinary use: the first deploy of a site has no version
that ran before, so `current` is an `error` and the command exits 0. The test
`a_site_deployed_exits_0_with_its_report_signed_and_is_not_deployed_again`
holds that. A program that goes by the page expects 3 there. The others were
read in the code and not run.

The exit codes are right: the spec `command-line` has "Apply's exit is the
worst of its parts" as the apply's answer and the report's. The page is what
to correct. A rule may serve better than a longer list: the exit code is the
worst of the answers to what was asked, such as each component, each entry or
the report of an apply, and an `error` on a detail inside an answer does not
change it.

## What the last report found

- `surfaces.mdx` names `reported_at` where it describes `runs`: mended.
- `errors.mdx` gives the codes of `sync`, `push`, `prune`, `verify --export`
  and `init` as the code does, but for the row on `sync` above: mended for
  the cases it named.
- `errors.mdx` shows the two lists of `timber check`: mended, and the built
  binary prints them so.

## What was read again

- **The file left by `init actions`.** From the built binary in a scratch
  repository: with `--branch trunk`, `next` and the text both name `timber
  init actions --branch trunk --force`, exit 1. That command wrote the file
  for `trunk`, exit 0. With no `--branch`, `next` is `timber init actions
  --force`.
- **What main at 84d49ec5f brought.** The `hello` names protocol 10 with
  `version`, `managed`, `tree` and `built_by`. The list `not` of `timber init
  --json` goes through `answer_json`. No field of a printed answer was found
  that holds a time as a number.
- **The delta specs against main's.** Each requirement marked modified is in
  main's specs under the same name, and loses nothing there but what the
  change alters.
- **From the built binary too**: `status --json --colour` gives the usage on
  standard error, nothing on standard output, and exits 2; `check --json` with
  no policy exits 4; `verify --json` with no store exits 3 with the source's
  words on the next line of `message`.

## The second reading, at d324224dc

Not made again at this head, but for what "What was read again" names.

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
each ran as typed.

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
once with no command after it, exited 0: `passed: 31 tasks (29 replayed)`,
`recorded already under their keys for 0934a81`. A replayed task gave the
result recorded for the same inputs. The run left out
`cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin`
and `site:release`, which run only on the pool.

It does not run the binary tier, `check-tools`, which this stage did not run
either. `error_form_usage_is_text_with_json` is there alone; its command line
was run by hand, as above.

## OpenSpec

- `openspec instructions apply --change timber-prints-each-error-in-one-form
  --json`: `all_done`.
- `openspec validate timber-prints-each-error-in-one-form --strict`: `Change
  'timber-prints-each-error-in-one-form' is valid`.
- `openspec archive` was not run.

## The requirements

Each was read against the code and its tests.

| Spec | Requirement | Found |
|---|---|---|
| command-line | Every answer is readable by a program on request | met: `answer_json`, and the tests `error_form_json_`, `error_form_of_a_publish_not_landed_` and `error_form_of_one_chain_unreadable_` |
| command-line | Init actions' answer is readable by a program | met: `init_actions_a_file_left_as_json`, and `error_form_a_file_left_names_the_command_that_writes_its_branch` for another branch |
| command-line | An error's message is the reason in timber's words and the source's | met: `SeamError::message`, which the text prints too |
| command-line | An error names the commands that help | met: `SeamError::next`, each row of the design's table tested |
| command-line | An error's further members stand beside its message | met. The tests of `timber check` hold `kind`, `file`, `entry` and `claim`, and none holds a broken rule's `message` and `next`, which the code sets |
| command-line | A command line that does not read prints its usage as text | met: run on the built binary; its test is in the binary tier |
| command-line | Each time in an answer is text in UTC | met: `tests/core/times.rs`, with what is signed or stored in seconds |
| versions-question | the four requirements | met: protocol 10, `error_form_of_a_question_with_no_drive_`, and the entry's JSON in `versions.rs` |
| channel-status | the two requirements | met: `asked_at` and `read_at` as text |
| installation-status | Where each version runs on the command line | met, and the guide says the same |
| herdr-plugin | the three requirements | met: the cases `errors:` of `tests/run.sh`, under bash and dash |
| site | The reference page lists each kind of error and each exit code | the tables are met, by the fault `errors` of `pages.mjs`; the sentence on several answers is wrong, above |

## For whoever lands the bolt

The workflow follow-up in tasks.md stands: headwater has to read both forms of
an error, and `moved_at` as text, before this version reaches a computer.
