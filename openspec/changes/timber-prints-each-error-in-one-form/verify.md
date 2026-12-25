# Verify

Read at 0934a813d, against the bolt at 89aaf1a7b, from the common commit
84d49ec5f. The checks pass and OpenSpec's own commands pass. A second reader
then read what changed since 813bd97e5, the merge of main among it. Four
things are open, one of them in the code, so the change is not archived.

## What falls short

### 1. `next` of a file left does not run for a branch that starts with a dash

`forced` (`crates/timber-command/src/commands/init.rs`) quotes the branch for
a shell and sets it after a space. A dash needs no quotes in a shell, and
timber's own reader takes it for an option. From the built binary:

- `--branch=-x` leaves the file with `next` `timber init actions --branch -x
  --force`. Run as given, that says `unexpected argument '-x' found` and
  writes nothing.
- `--branch=--force` gives `--branch --force --force`, which says `a value is
  required for '--branch <BRANCH>'`.

The spec says that running the command writes the file asked for. Git takes
no branch of such a name, and timber does not refuse one. `--branch=<name>`
with an equals sign is the form that reads. A space, a single quote, a double
quote, `#` with `$`, and an empty name each gave a command that wrote the file
of that name, in zsh and in bash.

### 2. The design is wrong on an older pane over a newer process

Under Risks the design says of the plugin and the process at two versions:
"Answers show as before. An error of the other form is shown whole". The
plugin of 84d49ec5f was run over the documents of this change, and this one
over the documents of 84d49ec5f:

- **Older plugin, newer process.** `words.jq` ends with `Cannot index object
  with null (null)` and gives no line, for one repository in all three
  documents tried and for the list of all in two of three. One error anywhere
  in the document is enough, since `.[$kind]` is asked with no `answer`.
- **Newer plugin, older process.** Every line shows, and an error is shown
  whole. The times do not hold: a move reads `asked by ci at null`, the
  landing `as last fetched null`, and the head `as of 1793000100`.

The plugin that stands cannot be mended from here. The design has to say what
happens, so that whoever updates a computer updates the plugin in the same
step, as step 4 of the Migration Plan already orders it.

### 3. The design does not say who outside reads the module of timber-verify

The table of readers has no row for it, and names the module as "of the
export's check" alone, where main has since added `moves`, the check of a
channel's moves. What was found:

- No other repository's main takes the crate or the module: none names it in
  code, a manifest or a flake, Boomdrive Cloud among them, whose pages load
  Boom's and Rollway's modules and not timber's.
- headwater plans to. Its open change
  `headwater-reads-each-follow-its-source-names`, at fa875a5a, decision D6 and
  task 5.1, links the crate `timber-verify` at a named revision of timber for
  the check of one channel's moves, and shows its words where a move fails. No
  code of it is written.

The design needs that row, and what changes in the same step: a reader of the
JSON takes `error` with `kind` and `message` where it would have read
`answer` and the key of that name; one that links the crate gets
`SeamError`, whose Rust form is as before, and takes its words from
`message()`.

### 4. The exit codes on the errors page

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

## What the second reader held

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
- **`errors.mdx`.** Each row that the page has is right, `timber init` among
  them. The rows that it lacks are finding 4.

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
| command-line | Init actions' answer is readable by a program | met: `init_actions_a_file_left_as_json`, and `error_form_a_file_left_names_the_command_that_writes_its_branch` for another branch; not met for one that starts with a dash, finding 1 |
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
