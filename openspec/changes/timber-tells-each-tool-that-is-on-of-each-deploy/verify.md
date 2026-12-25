# Verification

The repository's checks and OpenSpec's pass, and both findings of the report
at `74fe91042` are mended. A second reading of the code changed since then
finds three points open, the first of them a secret that can be printed, so
the change is not archived. The code read is that of `be695e03a`.

## Found

### 1. What a credential helper printed reaches the run's output

`Client::credential` (`crates/timber-command/src/profiles/store/registry/client.rs`)
turns each error of the lookup but two into the answer's words with
`e.to_string()`. The words of `HelperFailure` are the helper's whole standard
output and standard error. So a helper that prints a secret and exits with
another code than 0 has it shown:

- in the line on standard error of a tool that was told nothing, since
  `Program::ready` puts the store's words after "the version's files were not
  read:". `without` takes out the tool's key alone, and this is the
  registry's;
- in the answer of every command that reads a registry, since the lookup with
  no end ends in the same match. This was so before the change.

It breaks `timber-keeps-no-credential` and
`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`. `helped` fills
`HelperFailure` with both outputs, which the match needs to know "credentials
not found", so the mend is where the words are made: the helper's name and
how it ended, and none of its output, for both lookups. No test has a helper
that fails with words of its own.

The other ends hold none of it. A helper ended at its limit is told by a fixed
text, and an answer that is not readable by "Credential helper response
malformed", with neither the output nor the parser's words.

### 2. A configuration of a wrong form is read otherwise under an end

`within` takes `credHelpers` and `credsStore` out of the file before
`docker_credential` reads it, so their form is held by nothing:

| The file | The crate | `within` |
|---|---|---|
| `credsStore` that is no text, as `5` | unreadable | no credential, so the registry is asked with none |
| `credHelpers` that is no table, or with a value that is no text | unreadable | passed over |
| `auths` of a wrong form, beside the registry's own helper | unreadable | the helper is asked |

The apply's own reads, which have no end, then answer one thing and a tool's
another for the same file.

Two ends differ and need no mend. A helper that is not there is unreadable in
both, in other words. One that answers without reading its input can be an
error in the crate, and is taken here.

The rest is the same by the code of both: the registry's own helper first and
an empty name of one passed over, then the file's identity token, `auth` and
the user with a password, and then the helper of every registry; an entry
under another spelling, which the crate itself still finds; `<token>` as an
identity token; an empty answer, which is malformed; and a file that is no
JSON, which is unreadable. The tests hold the two helpers, an `auth` in the
file, `<token>` and no entry, and not the other spelling, an identity token in
the file, the empty answer or the file that is no JSON.

### 3. The design says that a short line says no key, and one can

Decision 5 says "A shorter line is in words that say no key". The last line of
a private key in base64 can have fewer than eight characters, and
`untold_words_hold_no_line_of_a_key_of_three_lines` shows that such a line
stays. What follows is not said: where a program prints that line alone, up to
seven characters of the key are in the run's output. The design is to say so,
and why it is taken: a part so short is found in common words. The comment on
`LINE` in `profiles/tools/mod.rs` says the same as the design, and the
requirement's title, "No line of a tool's key is in the run's output", says
more than its text.

## What holds

- **A pipe held after the exit.** `fed_within` waits for the output on a
  channel, to the limit and no longer. At the limit the group is ended before
  its leader is reaped, so the process that holds the pipe ends, and the
  reading threads with it. The input is written on a thread of its own, so a
  helper that reads nothing holds nothing, and the write ends with it. A tool's
  key is never fed: it is in a variable or a file. A process that left the
  group is not ended, and its thread is not waited for.
- **One end for one read.** `End` holds a moment. Each request, a token's, a
  second page and a second try among them, asks what is left until it. A
  redirect is followed inside one request, and `ureq` 3.5.0 keeps the start of
  its global limit over each redirect and the body. Only the opener that
  `Bound::here` makes sets an end, so an apply's own reads have none.
- **The bound of four minutes.** The files and the tool have a limit each, and
  `tries` begins no wait that would pass it and hands each try what is left. A
  tool that fails at once is given up after about 31 seconds. Files kept from
  a state before cost nothing, so the bound for that state is one minute for
  each tool.
- **A key's longer lines** are taken out, the longest first, and the whole key
  whatever its length.
- **The findings of the report before.** An address is looked at before a key
  is read, and the version's files have a minute of their own.

## The checks

- `sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`,
  once with no command after it, on a clean tree at `be695e03a`: exit 0,
  "passed: 28 tasks (23 replayed)". It left out the three `cli:dist-*`
  archives and `site:release`, which run only in the forge. No code changed
  since, so it was not run again.
- The findings are read in the code, and no test was run to show them.
- The binary tier and the live test on GitHub were not run here.

## OpenSpec

- `openspec instructions apply --json`: 49 of 49 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.
