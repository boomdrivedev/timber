# Verify

Read at 89e23354b, against the bolt at 89aaf1a7b, from the common commit
84d49ec5f. The checks pass, OpenSpec's own commands pass, and each
requirement and scenario of the specs is met.

## What changed since faadba027

Of the code, the plugin and the site, one line: the row of `timber sync` in
`errors.mdx`. It was read against `commands/sync.rs` and holds, as do the
rows of decision 8's table that say the same. No word of it was changed.

| The row says | The code |
|---|---|
| a cache entry that is not there adds no 4 | `exit` counts an absent entry as an answer |
| a pinned package that the store does not name adds no 4 | `pin_code` does the same for a pin |
| a version judged for a range and refused adds no 1 where the range holds another | `layout_code` counts it only where a range of its name holds none |
| a layout left as it was gives the code of the `error` in its `because`, its answer `ok` with `kept` | `exit` takes the code of `kept.because`. `Refresh::Kept` is written as `kept` inside an `ok` answer, and its `because` as `{"error": {…}}` |
| the JSON holds an `error` for each | an entry, a pin and a judged version each go through `answer_json` |

Since 695c14d8b only `tasks.md`, with its task 10.4, this report and the
archive differ. The archive applied the change's specs, and `openspec
validate --specs --strict` then gave `Totals: 73 passed, 0 failed (73
items)`.

The sections below give the readings at earlier heads, each under its head,
and those were not made again.

## The second reading of what changed since 72a522b4e, at 695c14d8b

**The command that helps where a file is left.** `forced`
(`crates/timber-command/src/commands/init.rs`) writes `--branch=<name>`, the
name quoted for a shell, for every branch but `main`.
`error_form_a_file_left_names_the_command_that_writes_its_branch` runs the
command in `next` as given for `main`, `trunk`, `-x`, `--force`, a name with a
space and one with a quote. Each writes the file asked for, and the text names
the same command.

**The exit codes.** Each place in `crates/timber-command/src/commands` that
makes an exit code was read against the page and decision 8: `apply`,
`check`, `follow`, `init`, `init actions`, `policy`, `promote`, `prune`,
`publish`, `push`, `rebuild`, `serve`, `status`, `sync` and `verify`. The rule
and each row hold, with one case added in 695c14d8b: a layout that `timber
sync` left as it was answers `ok` with `kept`, and the `error` in its
`because` gives the exit code (`commands/sync.rs:225`). The page and decision
8 now say so, and
`sync_whose_layout_cannot_be_refreshed_prints_what_it_holds_and_the_stores_words_and_exits_3`
holds it. Two cases have no test of their own, a pin that the store does not
name in `sync` and an entry gone in `prune`: decision 8 names them, and they
stay so by the planner's word.

**The Risks.** The plugin of 84d49ec5f was run over the documents of this
change, and this one over the documents of 84d49ec5f:

- The older one gives no line of an answer that holds an error, and renders
  one that holds none. By its `status.sh`, a document that is itself an error
  is shown as it came, as no answer of timber's. The design said that it gives
  no line there too, and was corrected in 695c14d8b.
- This one shows each line and each error whole, and a time as `null` or as a
  number of seconds, as the design says.
- Boomdrive's flake, at 03fcc0839, takes the plugin and timber from its one
  input `timber`.

**The table of readers.** No other repository's main links the crate
`timber-verify` or loads its module. headwater's change
`headwater-reads-each-follow-its-source-names`, at fa875a5a, plans to link it
for the check of one channel's moves (its decision D6). headwater's main,
bb8544dc, reads `moved_at` with `as_i64`, as the table says.

The bolt's head merged into faadba027 with no conflict, and the code that it
adds prints no error and no time in an old form.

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

Not made again since, but for what "What was read again" names.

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
once at 89e23354b, the archive's commit, with no command after it, exited 0:
`passed: 32 tasks (28 replayed)`, `recorded 4 results under their keys for
89e2335`. The commit after it changes this report alone. A replayed task gave the
result recorded for the same inputs. The run left out
`cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin`
and `site:release`, which run only on the pool.

It does not run the binary tier, `check-tools`, which this stage did not run
either. `error_form_usage_is_text_with_json` is there alone; its command line
was run by hand at 0934a813d, as above.

## OpenSpec

- `openspec instructions apply --change timber-prints-each-error-in-one-form
  --json`: `all_done`, 44 of 44 tasks.
- `openspec validate timber-prints-each-error-in-one-form --strict`: `Change
  'timber-prints-each-error-in-one-form' is valid`.
- `openspec archive timber-prints-each-error-in-one-form --yes` applied 8
  added and 11 modified requirements, in 89e23354b.

## The requirements

Each was read against the code and its tests, here or at the heads named
above. Since 0934a813d no code but `forced` has changed, and of the site the
errors page alone.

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
| site | The reference page lists each kind of error and each exit code | met, by the fault `errors` of `pages.mjs` |

## For whoever lands the bolt

The workflow follow-up in tasks.md stands: headwater has to read both forms of
an error, and `moved_at` as text, before this version reaches a computer.
