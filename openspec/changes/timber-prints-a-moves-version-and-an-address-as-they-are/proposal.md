# Proposal

## Why

Whoever reads timber's output must be able to trust each word of it, and a
release must stop only for a reason that is its own. Three small faults break
that. `timber status` prints a move's version raw, so a version that holds a
line's end or a CI job's command starts a line of its own. An address such as
`https://[::1]:5000` is changed when a reason names it, so the reader cannot
copy it. And one signer's ref that points at no commit refuses the publish of
a landing that has no result at all, which timber would build itself.

## What Changes

- `timber status` prints each version of a move, and the version that an
  installation reports it runs, on one line, with what would end the line or
  begin a CI job's command escaped.
- A name or a reason that timber prints keeps each `::` but one that begins
  it. A CI job reads a `::` only at the beginning of a line, so an address
  prints as it is and no name becomes a command.
- A landing says of each record that it could not read whether it found the
  record under the revision asked for. A signer's ref that points at no commit
  holds nothing under any revision.
- A publish of a landing with no verdict, where every record that could not be
  read is such a ref, builds as it does for a landing with no result, and the
  command still names the ref.

Out of scope, and waiting on no later change:

- A file under the tested commit that cannot be read still refuses a publish
  where no pass counts, since it could be that pass.
- A check that a channel requires stays unreadable where a record under the
  name of its signer cannot be read, a ref that points at no commit among them.
- A `##` in a name is still escaped wherever it stands, since a CI job reads
  its older form of a command within a line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-line`: a printed name or reason keeps each `::` but one that begins
  it, so an address in it is printed as it is.
- `channel-status`: status prints a move's version and a reported version as
  every other name from outside.
- `sluice-landing`: a signer's ref that points at no commit is answered as
  found under no revision.
- `publishing`: such a ref alone stops no build of a landing with no verdict.

## Impact

- `timber-seams`: `printable`, and one new member of `UnreadRecord`.
- `timber-command`: the text of `timber status`, sluice's landing profile, and
  the tests that hold the escaped form of a `::` within a line.
- `timber-core`: a publish's choice between building and restoring.
- `timber-verify`: one test of a printed line.
- The guide of the signers, on the site.
- No document that `--json` prints changes its form, and no dependency moves.
