# Proposal

## New names

- `format`: the member of each document of a drive's export that names the
  form that the document is in.
- `boomdrive-export/1`: the value of `format` for the form that timber reads
  today; the number after the slash goes up when the form changes.

Both are the names of the accepted rule
`a-drives-export-is-a-folder-of-one-json-document-for-each-store@17c901da9b8e`.
In timber's own code and tests, the change adds two more:

- `Format`: the Rust type of the member.
- `newer-format`: the example export with a document in a later form.

## Why

A customer keeps a drive's export for years, and it says nothing of the form
that it is in. `timber verify` refuses a member that it does not know, so an
older timber answers a later export with "unknown field", as if the file were
damaged. No export has been written yet, so the member can be required from
the first one.

## What Changes

- **BREAKING: each document names its format.** `format` is
  `boomdrive-export/1`, and a document without it does not read. No export
  exists that this refuses: nothing writes one yet.
- **`timber verify` reads `format` first**, before it looks at any other
  member.
- **A later format is answered by its name.** The answer names the format of
  the document and the one that this timber reads, and says that a newer
  timber is needed. Any other value, and a document with no `format`, is
  answered with the line that the document must hold.
- **The WebAssembly module answers the same**, since it runs the same check.
- **Each example export names its format**, and a new example holds a
  document of a later format, which the crate's tests, the module's test and
  the command line's test each replay.
- **The site** says what `format` is and what a later one answers.

Out of scope:

- **The class in a signed head's origin**, `boomdrive.dev/<class>/<store id>`.
  It stays.
- **Reading more than one format.** timber reads the newest alone
  (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`).
- **The writer of an export.** It is the cloud's, in
  `a-customer-exports-and-verifies-their-drive-offline`, which waits. design.md
  says what it must write.
- **Members for the signers' keys and the anchors.** They wait on a new
  version of the accepted rule, and take the next format.
- **The JSON form of an error.** An unreadable document is answered in the
  one form of an error. This change gives the words in `said` alone.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `export-verification`: a document names its format, which is read first, and
  a format that timber does not read is answered by its name.
- `verify-module`: the module gives the same answer for a later format as the
  command line does.

## Impact

- `crates/timber-verify`: `src/export.rs`, the tests of `src/module.rs`, the
  example exports and the test that writes them.
- `crates/timber-command`: the tests of `verify --export` in
  `src/commands/command_line.rs`. The command's own code stays.
- `site/src/content/docs/how-it-works.mdx`.
- No other repository has a line to change today.
- No new dependency.
