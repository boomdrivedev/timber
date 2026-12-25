# Verify

Read at faadba027, against the bolt at 89aaf1a7b, from the common commit
84d49ec5f. The checks pass, OpenSpec's own commands pass, and each
requirement and scenario of the specs is met. One case of the errors page is
wrong, so the change is not archived.

## What falls short

### The errors page gives the wrong exit code for a layout that `timber sync` left as it was

**`site/src/content/docs/reference/errors.mdx`, "The exit codes", and
decision 8 of the design.** Both say that an `error` on a detail inside an
answer does not change the exit code, and that the table names each command
whose code does not follow from the rule. `timber sync` has a case that does
not follow and is not there:

- Where a layout cannot be refreshed and the host has a record of it, its
  own answer is `"answer": "ok"` with `kept`, and the reason stands inside
  it as `because`, an `error` (decision 1 of the design names it as one
  "that an answer names beside its value").
- That error sets the exit code: `Ok(Refresh::Kept(kept)) =>
  render::code(&kept.because)` (`crates/timber-command/src/commands/sync.rs:225`).
- `sync_whose_layout_cannot_be_refreshed_prints_what_it_holds_and_the_stores_words_and_exits_3`
  (`commands/command_line.rs`) holds it: with a store that says `connection
  refused`, `timber sync` exits 3.

A program that goes by the page expects 0 there. The code is right, and the
page is what to correct: the row of `timber sync` has to say that a layout
left as it was, `kept`, adds the code of the `error` in its `because`. The
table of decision 8 needs the same row, with that test.

This was the only such case found. Each place in
`crates/timber-command/src/commands` that makes an exit code was read against
the page: `apply`, `check`, `follow`, `init`, `init actions`, `policy`,
`promote`, `prune`, `publish`, `push`, `rebuild`, `serve`, `status`, `sync`
and `verify`. The other rows of the table are right.

## What was mended since 0934a813d

- **The branch in `next` of a file left.** `forced` writes `--branch=<name>`.
  `error_form_a_file_left_names_the_command_that_writes_its_branch` runs the
  command in `next` for `main`, `trunk`, `-x`, `--force`, a name with a space
  and one with a quote, and each writes the file asked for.
- **The plugin and the process of two versions.** The design's Risks say what
  each pairing shows.
- **Who reads the module of `timber-verify`.** The design's table of readers
  has the row, with headwater's plan.
- **The exit codes.** The page gives one rule, and the cases that the last
  report named follow from it or are in its table. Each test that decision 8
  names exists and passed in the run below.

The bolt's head merges into this one with no conflict. The code that it adds
prints no error and no time in an old form.

## What the second reader held, at 0934a813d

- **The merge lost nothing.** The edits of this change before the merge and
  after it were compared line by line, with main's rename of the crate
  counted. They differ in the protocol's number and its comment, in the forms
  given to what main brought, in tests that main had mended alike, and in the
  text on the `hello`. Over main, no other line of its code went.
- **What main brought is in the one form.** Main's commits since 5ed68543a
  were walked for each type that is printed: the setup of `timber init`, the
  declarations of a publish, the keys that timber does not know, the revision
  that acceptance was read at, the check of a channel's moves, and the
  `hello`. Each error goes through `answer_json`. The fields that hold a
  moment as a number are asks, signed bodies and stored records, and each
  printed body goes through `timed`. The recorded answers of the module and
  the plugin hold no old form, no `answer` beside an `error`, and no number
  that is a moment. A soak's `ran` is a length, and a chain's `at` an event.
- **Protocols 9 and 10**, read in `reach.rs` and `drive_store.rs`, not run
  between two installed versions:
  - A newer command of 10 and a process of 9: the command asks it one time to
    end, waits for that end, and starts its own, or takes the service
    manager's next. The person sees nothing where it goes well. A service that
    still starts the old version is named at once, with "Update the service".
  - An older command of 9 and a process of 10: the process runs on. The
    command ends at once, naming both protocols and the version to run.
  - A process or a command with no version, as a build from a checkout is:
    a command with a version has the process end; one with none ends at once
    with "It gives no version. Run the timber that started it".
  - Each wait has a limit of 30 seconds. The `hello`, the ask to end, its
    answer and the last line have one form in both. No test pairs 9 with 10 by
    number: the tests pair this protocol with 7, 8 and the next.
- **An older page open in a browser.** The process's pages are HTML with no
  script and no refresh, so an open one asks nothing and stands as it was
  until the person loads it again.

## What was read again, at 0934a813d

- **The file left by `init actions`.** From the built binary in a scratch
  repository: with `--branch trunk`, `next` and the text both named the
  command that writes over the file, exit 1. That command wrote the file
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
`recorded already under their keys for faadba0`. A replayed task gave the
result recorded for the same inputs. The run left out
`cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin`
and `site:release`, which run only on the pool.

It does not run the binary tier, `check-tools`, which this stage did not run
either. `error_form_usage_is_text_with_json` is there alone; its command line
was run by hand at 0934a813d, as above.

## OpenSpec

- `openspec instructions apply --change timber-prints-each-error-in-one-form
  --json`: `all_done`, 43 of 43 tasks.
- `openspec validate timber-prints-each-error-in-one-form --strict`: `Change
  'timber-prints-each-error-in-one-form' is valid`.
- `openspec archive` was not run.

## The requirements

Each was read against the code and its tests, here or at the heads named
above, and no code but `forced` has changed since 0934a813d.

| Spec | Requirement | Found |
|---|---|---|
| command-line | Every answer is readable by a program on request | met: `answer_json`, and the tests `error_form_json_`, `error_form_of_a_publish_not_landed_` and `error_form_of_one_chain_unreadable_` |
| command-line | Init actions' answer is readable by a program | met: `init_actions_a_file_left_as_json`, and `error_form_a_file_left_names_the_command_that_writes_its_branch` for another branch and for one that starts with a dash |
| command-line | An error's message is the reason in timber's words and the source's | met: `SeamError::message`, which the text prints too |
| command-line | An error names the commands that help | met: `SeamError::next`, each row of the design's table tested |
| command-line | An error's further members stand beside its message | met. The tests of `timber check` hold `kind`, `file`, `entry` and `claim`, and none holds a broken rule's `message` and `next`, which the code sets |
| command-line | A command line that does not read prints its usage as text | met: run on the built binary; its test is in the binary tier |
| command-line | Each time in an answer is text in UTC | met: `tests/core/times.rs`, with what is signed or stored in seconds |
| versions-question | the four requirements | met: protocol 10, `error_form_of_a_question_with_no_drive_`, and the entry's JSON in `versions.rs` |
| channel-status | the two requirements | met: `asked_at` and `read_at` as text |
| installation-status | Where each version runs on the command line | met, and the guide says the same |
| herdr-plugin | the three requirements | met: the cases `errors:` of `tests/run.sh`, under bash and dash |
| site | The reference page lists each kind of error and each exit code | the tables are met, by the fault `errors` of `pages.mjs`; the exit code of a layout left as it was is wrong, above |

## For whoever lands the bolt

The workflow follow-up in tasks.md stands: headwater has to read both forms of
an error, and `moved_at` as text, before this version reaches a computer.
