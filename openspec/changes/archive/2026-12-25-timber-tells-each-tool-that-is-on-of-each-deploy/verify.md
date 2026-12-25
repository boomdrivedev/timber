# Verification

The work holds at `dcadebdc7`. This is a second reading of what changed since
`9aac5bc00`, in the code. What earlier reports held before that was not read
again for it. One limit of the design is written down below.

## The checks

- `sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`, once
  on `dcadebdc7` with no command: exit 0, 28 tasks passed, 18 of them replayed.
  The tests and the lint of `timber-command` and of the program ran anew.
- The binary tier and the live test on GitHub are no part of those checks, and
  were not run for this report. The binary tests of the registry store last ran
  before `dcadebdc7`.

## OpenSpec

- `openspec instructions apply --json`: 68 of 68 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.

## What was read

- **No address goes round the client's name for it.** The text of an `Address`
  is read in three places: to ask it, to add a query to it and to part it for
  its name. Of the errors of the HTTP library in the version that is pinned,
  three quote an address: one that cannot be asked, the `Location` of a
  redirect that cannot be read, and a refusal of plain HTTP, which timber does
  not turn on. The first two are written again. Those of a proxy and of a time
  limit quote none, and neither do the client's own. Each address is asked with
  the text that it was given in.
- **A realm's token is taken as before.** A throwaway test, not kept, took a
  token from seven tables: `token` and `access_token` together, one of them
  null, other members beside them, and an `expires_in` that is a number, a
  text, a table, given twice, or too large for a number. A list was read as a
  token before, by its order, and is none now, as the requirement says.
- **A listing is as before.** Against `3e2e4a518`, the entries have the same
  order, build identities and kinds of answer, and `timber prune` removes or
  keeps each by the same rule. An entry whose tag holds the credential is
  removed by its own tag, and only the words of its error change.
- **The three new requirements and the design** say what the code does.

## Mended in this stage

A manifest that names no media type takes that of the `Content-Type` header,
and the error for a type that is not known quoted it. Where the header's text
holds the credential, the error now says that the type is not shown. Any other
type is quoted as before, and what is read is the same. Its test failed first,
over both readers of such a manifest. The requirement on answers that repeat
the credential says so.

## A limit that stands

An address is named by its scheme, host and port even where one of those holds
the credential, as the requirement on addresses says. So a realm of
`held-secret://far/x` is named in full to a client that sent `held-secret`: the
throwaway test showed it, and showed the same for a host. The requirement that
no answer repeats the credential is wider than that. The host is needed to say
which server failed. A scheme other than `http` or `https` is never asked, so
it could be left out at no cost.
