# Design

## Context

See proposal.md for why. The facts below hold on 25 December 2026 with main
at 84d49ec5f taken into this change: followed channels, the refusal of a key
that timber does not know, `timber init`'s setup and protocol 9 among them.
The commands and the profiles are the crate `timber-command`.

One function gives every answer its JSON: `answer_json`
(`crates/timber-seams/src/error.rs:30-37`). About 30 places in the core, the
commands, the serving process and the WebAssembly module call it, for a
whole document and for each part inside one. So the form changes in one
place, and every surface changes with it.

`SeamError` itself also has a serde form, `{"refused": {…}}`. The store's
records and the asks between a command and the serving process use it. It is
not what `--json` prints, and it stays.

### Who writes the form, and who reads it

The writer is timber: each command's `--json`, `/status.json` and
`/<owner>/<name>/status.json` of the serving process, the line that answers
a versions question on `drive-store.sock`, and the module of `timber-verify`,
with its `verify`, the check of an export, and its `moves`, the check of a
followed channel's moves.

| Reader | Where | What an unchanged reader does with the new form |
|---|---|---|
| timber-action (00c517a) | `action/src/timber.ts`, `kindOf` and `reasonWords` | Its main reads both forms of an error, and reads no time. The action's version 1 stays on timber 0.24, so a workflow meets the new form first with version 2 |
| headwater (main bb8544dc) | `crates/headwater-lookups/src/timber.rs`: `ok` reads each error, `head_of` and `held` read `moved_at` with `as_i64` | Reads an error as of no form, with the whole JSON as the reason. Takes a `moved_at` that is text as no moment, so each lookup of a timber channel fails |
| timber's plugin for herdr, here | `plugins/herdr/lib/words.jq:52-83` `why_words`, `not_lines` and `installations_lines`, and each `.answer` below them; `plugins/herdr/bin/status.sh:48` | Shows a document that is itself an error as no answer of timber's, and gives no line of an answer that holds an error |
| the module of `timber-verify` and its crate | no program of another repository's main | None reads it. headwater's open change `headwater-reads-each-follow-its-source-names` plans to link the crate for the check of one channel's moves, so it is built against this form |

headwater's own change, `headwaters-rules-take-match-and-a-unit-for-each-time`
(a226776e, being built), plans the reading of both forms of an error. Its
design takes the value of an answer that is one as unchanged, so it does not
plan the text of `moved_at` yet.

A search of `origin/main` found no reader in Boom, Boomdrive, Boomdrive
Cloud, crew, eddy, Flume, millpond, Rollway, sluice, sluice-action, weir,
plugin-boomdrive or the two staging repositories: no program there asks
`drive-store.sock`, port 7420 or a `timber … --json`. Boomdrive Cloud's test
drives hold timber's events, not its answers. No module for Nix and no page
reads the form. The `result` output of timber-action hands timber's JSON on
as printed, so a workflow of a person's own may read it; no workflow of ours
does.

Tests in other repositories that hold the old forms, for their own changes:
headwater's `crates/headwater-lookups/tests/lookups.rs`, its
`tests/answers/timber-versions.json` and `timber-versions-chain.json`, the
tests of `timber.rs`, and `crates/headwater-command/tests/support/mod.rs`.

### The times

Every member of today's `--json` that holds a time, but for `converged_at`,
is a whole number of seconds since the Unix epoch. This is all of them:

| Today | After | The type that writes it | Printed by | Read by |
|---|---|---|---|---|
| `asked_at` | the same name | `Overview`, `Repositories` (`timber-core/src/status.rs`) | `status`, both `status.json` | the plugin |
| `at` in `kept` | `read_at` | `Read::Kept` (`timber-seams/src/error.rs`) | `status`, `policy`, the versions question | the plugin; the commands' asks |
| `at` in a promotion, a chain's or the one to sign | `moved_at` | `Promotion` (`timber-seams/src/drive_store.rs`), a signed body, through `Channel` and `Asked` (`timber-core/src/promotion.rs`) | `status`, `promote` | the plugin |
| `at` beside `converged_at` | `reported_at` | `Runs`, `RunsOn` (`timber-core/src/status.rs`) | `status`, the versions question | none |
| `at` in a report | `reported_at` | `Reported` (`timber-verify/src/reports.rs`), a signed body, through `Newest` (`timber-core/src/after.rs`) | `follow` | none |
| `at` in `last_error` | `failed_at` | `SyncFailure` (`timber-seams/src/drive_store.rs`) | `status` | the plugin; the commands' asks |
| `since` in `push_refusal` | `refused_at` | `PushRefusal`, the same file | `status` | the plugin; the commands' asks |
| `fetched` in the refusal `not_landed_as_fetched` | `fetched_at` | `Why` (`timber-seams/src/error.rs`) | each command that reads the landing | the plugin; the commands' asks |
| `moved_at` | the same name | `HeadMoved`, `MoveTo` (`timber-core/src/versions.rs`) | the versions question | headwater |
| `rendered_at` | the same name | `Refreshed`, `Kept` (`timber-core/src/render.rs`) | `sync` | none |
| `pushed` | `pushed_at` | `Fate` (`timber-core/src/prune.rs`) | `prune` | none |
| `until` | `expires_at` | the same | `prune` | none |

`converged_at` is text already, copied from the report as the target gave it.
`serving` of `sync` names the serving process, its revision and its process
ID, and holds no time. An `at` of a layout, a checkout, a channel or an
export's chain is a place, a version or an event's number, and stays.
`fetched` of a pin of `sync` is an upstream, and stays.

## Goals / Non-Goals

**Goals:**

- One form of error wherever `--json`, a page's JSON, the socket's question
  or the module gives one.
- No loss: each fact that a program reads from an error today, it still can.
- One form of a time wherever the same places print one.

**Non-Goals:**

- A new form for an answer that is one, or a `format` member on it.
- A finer word of `kind` for each refusal. The rule fixes timber's three.
- A new form of what is signed or stored, a time in it too.
- Reading the old form anywhere in timber or its plugin
  (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

## Decisions

### 1. `answer_json` gives `error`, in place of `answer`

```json
{
  "error": {
    "kind": "refused",
    "message": "the landing (branch, origin) refused: main has not landed 4f2a9c1",
    "next": [],
    "source": { "seam": "landing", "profile": "branch, origin" },
    "why": { "not_landed": { "branch": "main", "revision": "4f2a9c1" } },
    "said": null
  },
  "drive": "local"
}
```

The words in the example show the form; the code's own words stand.

An answer that is one stays `{"answer": "ok", "value": …}`. A reader tells
the two apart by which key is there. An error carries no `answer`, so a
program written for the old form fails at once and does not half read it.

What a caller sets beside the answer, such as `drive`, `store`, `component`,
`channel`, `build` or `serving`, stays beside it: it names the row or the
document, not the error.

An error that an answer names beside its value takes the form too, in place
of `{"unreadable": {…}}`: `because` of a layout that `timber sync` kept, and
`unread`, `why` and `visibility` of what `timber publish` says of a version's
causes. Each holds `{"error": {…}}`.

*Not taken:* an `error` at the top of a document only, with the old form
inside. Then one document would hold two forms.

### 2. The reason's members stay, flat in `error`

`Absent`, `Refusal` and `Unreadable` serialize into `error` with their own
names: `source`, `what`, `why`, `said`, `unrecorded`. None is `kind`,
`message` or `next`. The rule lets an error hold more members. With only
three words of `kind`, `why` is how a program tells `not_landed` from
`not_approver`, since it never reads `message`.

*Not taken:* `message` alone. The person who reads loses nothing, but a
program would have to parse words.

### 3. `message` is one text, made in one place

`SeamError::message()` in `timber-seams` gives timber's reason, then the
source's words on a new line, byte for byte, then where there is one the
line on an unrecorded refusal. `render::not`
(`crates/timber-command/src/render.rs`) prints that same text with its
indent, so text and JSON cannot differ.
`Display` keeps its form, `…; it said: …`, for the places that need one
line.

Two commands word a refusal themselves: `timber init actions` for a file
left as it is, and `timber check` for a broken rule. There `message` is
those words alone, not `it refused` before them.

### 4. `next` comes from what the error already holds

`SeamError::next()` in `timber-seams` gives:

| Error | `next` |
|---|---|
| absent, from the policy seam as the core names it (`BOUND`): a channel or an installation that the policy does not declare | `timber policy` |
| refused for `not_approver`, `no_member`, `no_team_member`, `counts_for_no_channel` or `signed_other` | `timber policy`, which says who may sign and what |
| refused for `channel_at`, `not_head`, `never_held` or `desired` | `timber status` |
| any other | none |

`timber init actions` adds the command that writes over a file left as it is,
and its words name the same one: `timber init actions --force`, or `timber
init actions --branch=<name> --force` where another branch than `main` was
asked for, its name quoted for a shell where it needs that. The equals sign
is there for every such branch, since timber reads a name that starts with a
dash as an option where it stands after a space. `--branch` is the one option
that changes which file timber writes, so the command writes the file that
was asked for.

The other commands take no argument, since the error does not know the component,
the branch or the drive that was asked. The policy file's own absence comes
from the profile `policy file`, not from `BOUND`, so `timber policy` never
sends a person back to itself for a missing file. A component that the policy
does not declare is absent from the local history (`publish.rs`, `verify.rs`,
`notes.rs`), beside a tag that is not there, so its `next` is empty.

*Not taken:* a list by hand at each place that makes an error. Some 100
places make one, and most know no command.

### 5. What a command adds to an error goes into `error`

`file`, `entry` and `claim` (`crates/timber-command/src/commands/check.rs`)
and `left` (`crates/timber-command/src/commands/init.rs`) stood beside the
old `refused`. They describe the error, as `submitter` describes
sluice's `claimed`, so they move into it.

### 6. The socket's protocol becomes 10

The page `integrations/surfaces` promises that an answer to a question loses
and changes no field within a protocol. The form of an error and of a time
changes, so `PROTOCOL`
(`crates/timber-command/src/profiles/drive_store/drive/protocol.rs`) becomes
10. 9 is the `hello` that says which timber runs, who started it, its `tree`
and its `built_by`, and the ask to take over. The forms of those and of the
last line stay in 10, so a newer timber of 10 has a process of 9 end and is
answered by its own, as `serving-process` says. A process of 8 or before
takes no such ask, and a command finds it unreadable until it starts again. The commands' own asks keep their form of a refusal, and their answers
hold the times of decision 9.

### 7. The plugin shows `message`, and drops its own words for `why`

`words.jq` leads with `kind`, then the lines of `message`, then `next: ` and
each command. `why_words`, `plain` and `source_words` go where nothing else
uses them (`source_words` still names a version's store). The pane then says
what the command line says. `status.sh:48` takes a document with a text
`answer` or with an object `error`.

### 8. The page

`site/src/content/docs/reference/errors.mdx`, under a new group `Reference`
in `site/astro.config.mjs`. It holds the example above with neutral names,
the members, the table of kinds with their exit codes, the table of codes,
and that a command line timber cannot read prints its usage as text and
exits 2.

| code | means |
|---|---|
| 0 | an answer |
| 1 | refused |
| 2 | the command line does not read |
| 3 | unreadable |
| 4 | absent |

The exit code is the worst of the answers to what was asked, such as each
component, each entry or the report of an apply: 3, then 1, then 4, then 0
(`render.rs`, `worst`). An `error` on a detail inside an answer does not
change it, such as what ran before a site's first deploy:
`a_site_deployed_exits_0_with_its_report_signed_and_is_not_deployed_again`
(`commands/apply.rs`) holds that one. The page gives this rule, and its table
keeps only the commands whose code does not follow from it. The tests that
hold them are in `commands/command_line.rs` where no file is named, and two
cases have none of their own:

| command | how its code differs | held by |
|---|---|---|
| `status` | 0 once it answers, whatever a part of it holds | `error_form_of_one_chain_unreadable_stands_inside_a_status` |
| `policy` | the same | `policy_as_text_shows_the_layout_absent_beside_the_channels_and_exits_0` |
| `sync` | an absent cache entry adds no 4 | `sync_with_one_entry_gone_prints_one_rendered_and_one_absent_and_exits_0` |
| `sync` | a pin that the store does not name adds no 4 | no test alone: `sync_with_a_version_refused_prints_the_cores_answer_and_exits_1` has such a pin beside a refused one, whose 1 is worse than a 4 |
| `sync` | a version judged for a range and refused adds no 1 where the range holds another | `a_range_holding_an_older_admitted_version_beside_a_refused_newer_one_exits_0`, and `a_range_holding_none_counts_the_refused_version_against_the_exit` for the range that holds none (`commands/sync.rs`) |
| `sync` | a layout left as it was, whose answer is `ok` with `kept`, adds the code of the `error` in its `because` | `sync_whose_layout_cannot_be_refreshed_prints_what_it_holds_and_the_stores_words_and_exits_3` |
| `push` | an absent archive adds no 4 | `push_with_one_archive_missing_prints_one_written_and_one_absent_and_exits_0` |
| `prune` | an entry gone between the store's list and its read adds no 4 | no test: `worst` in `commands/prune.rs` passes over it. An entry gone by its removal is the answer `gone_already`, and no error |
| `verify --export` | 1 where a store does not hold, with `"answer": "ok"` and no `error` | `verify_export_failed_head_exits_1_naming_it` |
| `init` | 1 where a key or a sign-in is missing, with `"answer": "ok"` | `a_key_or_a_sign_in_missing_exits_1` (`commands/init/setup/answer.rs`) |

The document of `--json` holds an answer or an error. `check` alone prints
two lists in their place, `refusals`, each entry with its `error`, and
`installations`, and the page shows them.

`integrations/surfaces.mdx` changes where it describes the one answer form,
the times, the table of `breaking` and the protocol's number.

### 9. A time is text where it is printed, and seconds everywhere else

The core and the seams count a time in whole seconds, and go on doing so.
`timber_seams::utc_text` is one serde module over `utc` and `utc_seconds`,
which write and read `YYYY-MM-DDTHH:MM:SSZ`. A type that is printed names it
at the field, with the name of the table above. So no command words a time
itself.

`Read`, `SyncFailure`, `PushRefusal` and `Why` also go over the socket between
a command and the serving process. They have one form for both, which reads
back to the same second. No record holds any of the four: a store keeps a
refusal's words, and the moment of the last read is a file of its own.

`Promotion` and `Reported` are the bodies of signed claims, and their serde
form is what is signed. It stays. Where the core prints one, it writes the
body with `at` taken out and the time under its new name. The `statement` that
`timber promote` hands a member to sign holds the signed bytes as text, and
they stay too, with their `at` in seconds. `LayoutRecord`, the host's record
of a layout, keeps its seconds.

*Not taken:* `at` for a promotion's own time, which the rule allows. The same
moment is `moved_at` in the versions question, and `at` is also the name of a
channel's place in status.

*Not taken:* a type of its own for a time in the core. Each comparison and
each sum of today would change with no gain to a reader.

## Risks / Trade-offs

- [An old timber-action runs this version: a step fails with "printed no
  answer"] → The order below. The step fails and passes nothing.
- [headwater reads `moved_at` as a number, and this version reaches a
  computer before a headwater that reads text] → Each lookup of a timber
  channel fails, with words that say so, and no pin moves. The order below.
- [A serving process of an earlier protocol still runs after the switch] → One
  of 9 ends for the newer timber's ask to take over. One of 8 or before leaves
  each command unreadable, naming what to do, until it ends or starts again
  with the switch.
- [The plugin and the running process are of two versions] → An older plugin
  over this process gives no line of an answer that holds an error anywhere
  in it, and shows a document that is itself an error as it came, as no answer
  of timber's. This plugin over an older process shows each line and an error whole,
  and a time as `null` or as a number of seconds. A computer takes the plugin
  and timber together, since Boomdrive's flake gives both from its one input
  `timber`, so the two differ only until the process starts again. Where a
  person installs the plugin with `herdr plugin install`, they update both.
- [`next` names a command that needs the publisher's checkout, and a
  follower reads it in the module's answer] → `kind` and `message` still
  say what is wrong, and a page may leave `next` out.
- [Other changes of this bolt add tests with the old form] → See below.

## Migration Plan

1. headwater reads both forms of an error, and `moved_at` as a number and as
   text, lands, and each computer takes it.
2. timber-action reads both forms of an error on its main. It is published as
   version 2, which is the first that runs this timber.
3. This change lands, and timber is published. Not before 1 and 2.
4. Each computer takes the new timber, its serving process starts again, and
   the plugin for herdr is updated with it.
5. headwater and timber-action drop the old forms, each by its own change,
   once no computer and no workflow runs an older timber.

No record changes, so the cloud in production has no step. To go back, a
computer takes the version before; both readers still read its form until 5.

Whether 1 and 2 are done is for whoever lands the bolt to check, not a task
of the build.

## Facts for the builder to check again

Each holds as written at the head that the Context names. Read each again
where the code has moved since:

1. `answer_json` is still the one place, and its callers: `grep -rn
   answer_json crates/*/src`. A caller that sets a member named `error`
   would clash; none did.
2. Nothing reads `answer_json`'s output back into a type: `grep -rn
   '"answer"' crates/*/src`. The `answer` of an export's links, which says
   `holds`, `fails` or `unproved` (`Answer` in
   `crates/timber-verify/src/export.rs`), is another thing and stays. So does
   the line that answers a command's ask, `{"answer": {"Ok": …}}`.
3. The number of `PROTOCOL`, 9 on main. 10 is the next.
4. The variants of `Why` in the table of decision 4, and that a channel that
   the policy lacks is absent from `Source::new(Seam::Policy, BOUND)`
   (`listed` in `crates/timber-verify/src/landed.rs`, and
   `crates/timber-core/src/status.rs`). The refusals of a channel's moves
   checked from their records, `NoSignedHead`, `RecordRun`, `RecordSigner`,
   `RecordRoots`, `NoPredecessor`, `OtherChannel` and `MoveRevision`, have an
   empty `next`: no command mends a record that is given.
5. The example answers that hold an error: under
   `crates/timber-verify/tests/exports/`, `sigstore-in-files` and
   `unreadable-document`, and seven under `tests/channels/`:
   `a-claim-missing`, `a-persons-move`, `a-policy-file-missing`,
   `a-policy-file-of-other-bytes`, `a-policy-record-missing`,
   `a-policy-record-of-another-branch` and `an-index-missing`.
6. What else prints an error through `answer_json`: a key that timber does not
   know, in `timber check` and wherever a policy is read; the lists `not` of
   `timber init --json`, each entry an object with `error`; and the module's
   `moves`. `unknown_keys`, the keys that an older policy was read without, is
   part of an answer and no error. None of these prints a time: a soak's `ran`
   is a length of time.
7. No new reader: search each repository again for `drive-store.sock`,
   `7420` and `timber` with `--json`.
8. No login command of timber has landed. If one has, its answer keeps
   weir-attach's form (`flume-host-attach-takes-json-and-exits-0-1-or-2`).
