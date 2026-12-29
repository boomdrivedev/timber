# Design

## Context

`parts::length` works out the length of each part from the answer to the opened
upload, and `Registry::upload_to` sends the file by it. A put and a declined
mount both go through `upload_to`. The store's tests of parts put 10 bytes to a
stub that names a largest part of 4, which the new rule refuses. See
proposal.md for the reason.

## Goals / Non-Goals

**Goals:**

- One place decides between one request, parts and a refusal.
- The rule's tests use the lengths that the program uses, against the stub
  registry in the test's own process.

**Non-Goals:**

- A setting for the least length. The rule gives one number for every registry.

## Decisions

**`parts` gives one of three answers.** `parts::length` answers one request,
parts of a length, or a largest part that is too small, with that length. It
stays a pure function of the file's size and the two lengths that the registry
named. `upload_to` turns the third answer into the refusal, since it knows the
registry, the digest and the size. A check in `upload_to` beside `parts` would
put the rule in two places.

**The refusal compares the largest part that the registry names, and not the
last part's length.** The last part of a file can hold less than 1 MiB, and is
sent. A largest part of 1 MiB exactly is taken.

**The refusal is `SeamError::refused` with `Why::Said`,** as the store's other
refusals of its own are. Its words name the largest part in bytes, the file's
digest and its size in bytes, and that timber sends no part under 1 MiB. The
error's source, `OCI registry <root>`, names the registry. The store is given
bytes and no path, so the digest and the size are what names a file here. A new
`Why` would add a form to each reader of the JSON for one case that nothing acts
on.

**The opened upload is left open.** timber learns the length only from the
answer that opens the upload. An upload that a refused part ends is left open
too, and no put goes on with an earlier one. A `DELETE` of the upload would add a
request that can fail in place of the refusal.

**The tests keep their shape and take a unit of 256 KiB.** The file of the tests
holds 10 units, 2.5 MiB, and the parts 4, 5 and 9 units, so each table of ranges
stays as it is and `in_parts` multiplies. A least length that the tests could set
lower would test a rule that the program doesn't have. A check of such a file's
bytes is an `assert!` with a message, so a failure prints no megabytes.

**A least part over 64 MiB stays as it is.** The claim's outcome holds each part
to 64 MiB and also to the registry's least length, which can't both hold where
that least length is more. The tree sends parts of the least length there, and
the spec says so. This departs from the 64 MiB in that one case, because the
registry takes no shorter part.

## Risks / Trade-offs

- [A registry that names a largest part under 1 MiB took large files in many
  parts, and now takes none] → The rule accepts this. The refusal says which
  length the registry named, so its operator can raise it.
- [Each refused put leaves an open upload at the registry] → It holds no bytes,
  and registries end uploads that are not gone on with.
