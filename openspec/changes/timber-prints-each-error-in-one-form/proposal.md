# Proposal

## New names

- `error`: the object that timber prints with `--json` in place of an
  answer, where there is none.
- `kind`: the fixed word in `error` that names the error for a program:
  `absent`, `refused` or `unreadable`.
- `message`: the reason in `error`, for a person to read.
- `next`: the commands in `error` that help, an empty list where none does.
- "Errors and exit codes": the page of timber's site, at
  `/reference/errors/`, that lists the words of `kind` and the exit codes.

The first four are the names of the accepted rule
`every-tool-prints-an-error-in-one-json-form@964c1dff6018`.

## Why

A program that runs timber learns a form of error that no other tool of the
family prints: `answer` names the kind, and the reason stands under a key of
that same name. The accepted rule gives every tool one form. It has to
change before an account outside our own reads it, since each later change
costs a version.

## What Changes

- **BREAKING: an error has one form.** Wherever timber printed
  `{"answer": "refused", "refused": {…}}`, or the same with `absent` or
  `unreadable`, it prints
  `{"error": {"kind": "refused", "message": "…", "next": […], …}}`. This
  holds for a whole document and for each part, row or entry inside one.
- **The three answers stay three** words of `kind`: `absent`, `refused` and
  `unreadable`.
- **`message` holds the source's own words**, unchanged, after timber's
  reason.
- **What a program reads today stays**, as further members of `error`:
  `source`, `what`, `why`, `said` and `unrecorded`, each with its name and
  its form. What `timber check` and `timber init actions` add to a refusal
  moves into `error` too.
- **BREAKING: the serving process's socket speaks protocol 9**, since the
  answer to a versions question holds errors in the new form.
- **timber's plugin for herdr reads the new form**, and shows `message` and
  each command of `next`.
- **The site gains a reference page** with the words of `kind` and the exit
  codes.

What does not change: an answer that is one stays
`{"answer": "ok", "value": …}`, the exit codes stay, the text without
`--json` stays, and a command line that timber does not understand prints
its usage as text, with `--json` too.

Out of scope:

- **headwater and timber-action.** Each reads both forms before this version
  reaches it, by its own change in its own repository. This change's version
  waits on both.
- **A login's answer**, which keeps the one form of weir-attach. timber has
  no login command yet, and the change that adds it holds to that.
- **An error of npm's or Cargo's own protocol**, which their clients read.
- **`next` in the text without `--json`.** No rule asks for it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-line`: the form of an error with `--json`, what `message`, `next`
  and further members hold, and the usage as text.
- `versions-question`: the answer's errors take the form, under protocol 9.
- `herdr-plugin`: the pane shows an error's message and its commands.
- `site`: the reference page of errors and exit codes.

## Impact

- **Code**: the one function that gives each answer its JSON, in
  `timber-seams`; the commands that add a member to it; the socket's
  protocol number; the tests and the example answers that hold an error.
- **Everything that renders through that function changes with it**: every
  command's `--json`, the serving process's `status.json` documents, the
  versions question and the WebAssembly module of the export's check.
- **Not touched**: what a store records, what is signed or pushed, and the
  asks between a command and the serving process, which carry a refusal in
  another form.
- **A host's serving process** has to start again at the new version, as at
  each earlier protocol.
