# Design

## Context

See proposal.md for why. The facts below were read on 24 December 2026 at
`origin/main` b037dae9b, unless a line says otherwise. The bolt stood at
5ed68543a, before main's followed channels.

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
a versions question on `drive-store.sock`, and the module of the export's
check.

| Reader | Where | What an unchanged reader does with the new form |
|---|---|---|
| timber-action (c77a558a8) | `action/src/timber.ts:38` the four kinds, `:134-138` `kindOf`, `:141-159` `reasonWords`, `:162-186` `answered` and `parse`; each later `kindOf` and `reasonWords` of that file; `action/src/cache-push.ts:90-94` a `kindOf` of its own, `:102-132` | Takes a whole error as "printed no answer" and an inner one as unreadable, with no reason. The step still fails, by the exit code |
| headwater (53b672178) | `crates/headwater-lookups/src/timber.rs:279-285` notes, `:308`, `:312`, `:336` the three `ok` tests, `:342-352` `refused` | Still reads each as not `ok`, and prints the whole JSON as the reason |
| timber's plugin for herdr, here | `plugins/herdr/lib/words.jq:52-83` `why_words`, `not_lines` and `installations_lines`, and each `.answer` below them; `plugins/herdr/bin/status.sh:48` | Shows a whole error as no answer of timber's |

A search of `origin/main` found no reader in Boom, Boomdrive, Boomdrive
Cloud, crew, eddy, Flume, millpond, Rollway, sluice, sluice-action, weir,
plugin-boomdrive or the two staging repositories: no program there asks
`drive-store.sock`, port 7420 or a `timber … --json`. Boomdrive Cloud's test
drives hold timber's events, not its answers. No module for Nix and no page
reads the form. The `result` output of timber-action hands timber's JSON on
as printed, so a workflow of a person's own may read it; no workflow of ours
does.

Tests in other repositories that hold the old form, for their own changes:
headwater's `crates/headwater-lookups/tests/lookups.rs:214` and `:267`, and
`crates/headwater-lookups/tests/answers/timber-status-chain.json:119`,
`:134` and `:161`.

## Goals / Non-Goals

**Goals:**

- One form of error wherever `--json`, a page's JSON, the socket's question
  or the module gives one.
- No loss: each fact that a program reads from an error today, it still can.

**Non-Goals:**

- A new form for an answer that is one, or a `format` member on it.
- A finer word of `kind` for each refusal. The rule fixes timber's three.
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
line on an unrecorded refusal. `render::not` (`crates/timber/src/render.rs`)
prints that same text with its indent, so text and JSON cannot differ.
`Display` keeps its form, `…; it said: …`, for the places that need one
line.

Two commands word a refusal themselves: `timber init actions` for a file
left as it is, and `timber check` for a broken rule. There `message` is
those words alone, not `it refused` before them.

### 4. `next` comes from what the error already holds

`SeamError::next()` in `timber-seams` gives:

| Error | `next` |
|---|---|
| absent, from the policy seam as the core names it (`BOUND`): a channel, a component or an installation that the policy does not declare | `timber policy` |
| refused for `not_approver`, `no_member`, `no_team_member`, `counts_for_no_channel` or `signed_other` | `timber policy`, which says who may sign and what |
| refused for `channel_at`, `not_head`, `never_held` or `desired` | `timber status` |
| any other | none |

`timber init actions` adds `timber init actions --force` for a file left as
it is, which its words name today.

The commands take no argument, since the error does not know the component,
the branch or the drive that was asked. The policy file's own absence comes
from the profile `policy file`, not from `BOUND`, so `timber policy` never
sends a person back to itself for a missing file.

*Not taken:* a list by hand at each place that makes an error. Some 100
places make one, and most know no command.

### 5. What a command adds to an error goes into `error`

`file`, `entry` and `claim` (`crates/timber/src/commands/check.rs:126-136`)
and `left` (`crates/timber/src/commands/init.rs:233-250`) stand beside the
old `refused` today. They describe the error, as `submitter` describes
sluice's `claimed`, so they move into it.

### 6. The socket's protocol becomes 9

The page `integrations/surfaces` promises that an answer to a question loses
and changes no field within a protocol. An error's form changes, so `PROTOCOL`
(`crates/timber/src/profiles/drive_store/drive/protocol.rs:45`) becomes 9.
A command speaks its own version alone, so a command of this version finds a
serving process of version 8 unreadable until that process starts again, as
at each bump before. The commands' own asks keep their form.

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

Where a command gives several answers, its code is the worst of them: 3,
then 1, then 4, then 0 (`render.rs`, `worst`). `status` and `policy` exit 0
once they answer, whatever a part of theirs holds.

`integrations/surfaces.mdx` changes where it describes the one answer form,
the table of `breaking` and the protocol's number.

## Risks / Trade-offs

- [An old timber-action runs this version: a step fails with "printed no
  answer"] → The order below. The step fails and passes nothing.
- [A serving process of protocol 8 still runs after the switch] → Each
  command is unreadable and names what the process said. The process starts
  again with the switch.
- [The plugin and the running process are of two versions, since herdr
  installs the plugin from the repository] → Answers show as before. An
  error of the other form is shown whole, as an answer of no known form.
- [`next` names a command that needs the publisher's checkout, and a
  follower reads it in the module's answer] → `kind` and `message` still
  say what is wrong, and a page may leave `next` out.
- [Other changes of this bolt add tests with the old form] → See below.

## Migration Plan

1. headwater reads both forms, lands, and each computer takes it.
2. timber-action reads both forms and is published, and the tag that
   workflows name, `v1` today, moves to it.
3. This change lands, and timber is published. Not before 1 and 2.
4. Each computer takes the new timber, its serving process starts again, and
   the plugin for herdr is updated with it.
5. headwater and timber-action drop the old form, each by its own change,
   once no computer and no workflow runs an older timber.

No record changes, so the cloud in production has no step. To go back, a
computer takes the version before; both readers still read its form until 5.

Whether 1 and 2 are done is for whoever lands the bolt to check, not a task
of the build.

## Facts for the builder to check again

The build waits, and other changes land first. Before the first task:

1. `answer_json` is still the one place, and its callers: `grep -rn
   answer_json crates/*/src`. A caller that sets a member named `error`
   would clash; none did.
2. Nothing reads `answer_json`'s output back into a type: `grep -rn
   '"answer"' crates/*/src`. The `answer` of an export's links, which says
   `holds`, `fails` or `unproved` (`crates/timber-verify/src/export.rs:214`),
   is another thing and stays.
3. The number of `PROTOCOL`. Take the next free one if it is no longer 8,
   and correct the versions-question spec to it.
4. The variants of `Why` in the table of decision 4, and that a channel that
   the policy lacks is absent from `Source::new(Seam::Policy, BOUND)`
   (`crates/timber-verify/src/landed.rs:138`, `status.rs:1059`).
5. The example answers that hold an error: under
   `crates/timber-verify/tests/exports/`, `sigstore-in-files` and
   `unreadable-document`. On main also seven under `tests/channels/`:
   `a-claim-missing`, `a-persons-move`, `a-policy-file-missing`,
   `a-policy-file-of-other-bytes`, `a-policy-record-missing`,
   `a-policy-record-of-another-branch` and `an-index-missing`. The bolt has
   them once it takes main.
6. `timber-refuses-a-key-that-it-does-not-know` adds refusals to `timber
   check` and tests of their JSON. Whichever lands second gives those tests
   the new form.
7. No new reader: search each repository again for `drive-store.sock`,
   `7420` and `timber` with `--json`.
8. No login command of timber has landed. If one has, its answer keeps
   weir-attach's form (`flume-host-attach-takes-json-and-exits-0-1-or-2`).
