# Verification

A second reading of what changed since `34a584a10`, in the code of
`42e6896bf`. A failed credential helper's words reach no answer. Two points
are open, so the change is not archived: one Docker configuration can still
answer two things, and a credential that a registry repeats in JSON's escapes
stays in its words. Both were shown by a throwaway test, which is not kept.

## Found

### 1. A Docker configuration with a member given twice is read otherwise under an end

`within` (`crates/timber-command/src/profiles/store/registry/client.rs`)
reads `auths` into a `Value` and writes it out again for the crate. A `Value`
keeps the last of two members with one name, so the crate never sees the
first. The crate's own reading of the file refuses it:

| `auths` in the file | With no end | With an end |
|---|---|---|
| an entry with `auth` twice | "Unable to read config" | the second `auth`'s credential |
| the registry's entry twice, the first with `auth` as `5` | "Unable to read config" | the second entry's credential |

`registry-store` says that the store "SHALL find the same credential in the
host's Docker configuration whether or not the read has an end", and that a
configuration of a wrong form "SHALL be unreadable in both". So the mend has
the crate read the text of `auths` as the file holds it, or holds each entry
to the crate's form, and the table of
`a_docker_configuration_is_read_alike_with_and_without_an_end` gets both rows.

The code shows one more difference, which no test was run for. Where
`DOCKER_CONFIG` is set and empty, `credential` takes the file under `HOME`,
and `within` reads that one. The crate takes the empty value as a folder, and
so reads `config.json` where timber runs. The two answers then come from two
files.

### 2. A credential that a registry repeats in JSON's escapes stays in its words

`Answered::without` looks for the credential as it was sent. A registry's
error is JSON, which writes some characters otherwise, so a password that holds
one of them is not found:

| The password | The registry's body | The answer's words |
|---|---|---|
| `p"q&secret` | `{"errors":[{"message":"denied for p\"q&secret"}]}` | unchanged |
| `p<q-secret` | `{"errors":[{"message":"denied for p\u003cq-secret"}]}` | unchanged |

The scenario "A registry that repeats the credential" wants it taken out. The
mend looks for the form that JSON gives the credential too, `\u003c`, `\u003e`
and `\u0026` for `<`, `>` and `&` among them, with a row for each in
`a_credential_that_a_registry_repeats_is_not_in_its_words`.

In the same function, each form is replaced in the text that the one before
left, so a short password is replaced inside the words "(the credential)" that
were just put in. For the password `e`, the words become
`(th(the credential) cr(the credential)d(the credential)ntial)`. No secret is
left by it, but the line cannot be read. One pass over the registry's own
text, the longest form first, mends it.

## What holds

- **A failed helper's words.** `client.rs` alone uses `docker_credential`, in
  two calls, both in `credential`, and its errors become words in `unfound`
  alone. `unfound` names the helper and nothing that it printed, and every
  other error of the crate is a fixed text. A helper that was ended, or that
  did not start, is told by a fixed text or the system's. No log line and no
  written form of the error for debugging is made of it.
- **The rest of the reading.** Both lookups answered the same for
  `credsStore` given twice, `auths` given twice, an entry given twice with both
  of a right form, `credsStore` and `auths` as null, `https://` before the
  host with and without a path, an entry for the host with a port, an entry
  with a user and no password, and an empty `auth`. By the code, an empty
  `credsStore` runs `docker-credential-` in both, a helper under
  `https://` or another port is passed over in both, and an entry with a user
  alone goes on to the helper of every registry in both.
- **Two forms of which one holds the other.** The header's value is taken out
  before the password, and the encoded identity token before the plain one, so
  no part of the longer is left. Words that hold no credential are unchanged.
- **No verdict from changed words.** The registry store decides by an answer's
  status, headers and body, and never by its words. "credentials not found" is
  looked for in the helper's own output.
- **Decision 5** and the comment on `LINE` say what `without` of a tool's key
  does. The requirement on a helper's words is met. The two on a repeated
  credential and on one reading are met but for what is found above.

Two things are known and are mended apart from this change, so they are not
findings: a realm that answers 200 with no `token` has its body shown, and a
parse error can quote one value of an answer of a wrong form.

## The checks

- The checks that the repository names passed at `42e6896bf`: exit 0, 28
  tasks, 23 of them replayed. The three `cli:dist-*` archives and
  `site:release` run only in the forge. No code changed since.
- The binary tier's `registry_store` tests, run once by hand: 7 passed.
- The live test on GitHub was not run.

## OpenSpec

- `openspec instructions apply --json`: 56 of 56 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.
