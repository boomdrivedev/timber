# Verification

A reading of the change at `10e3f6a07`, with most care for what changed since
`42e6896bf`. The checks pass, and the two points of the last report are
mended. Two others in `registry-store` are open, so the change is not
archived. Both were shown by a throwaway test, which is not kept.

## Found

### 1. A realm whose whole answer is a JSON string has it shown

The scenario "A realm that answers no token" says that where the realm answers
200 with neither `token` nor `access_token`, "the answer says that it holds no
token, and gives no value of it". `authorize`
(`crates/timber-command/src/profiles/store/registry/client.rs`) says so only
where the body parses as `Token`. Where it does not, the words are the
parser's, and they quote a value:

| The realm's 200 | The answer's words |
|---|---|
| `"tok-value"` | ``invalid type: string "tok-value", expected struct Token at line 1 column 11`` |
| `{"token":424242}` | ``invalid type: integer `424242`, expected a string at line 1 column 15`` |

The first row breaks the scenario as written: a realm that answers its token
as a bare string has the token printed. The second has a `token`, so the
scenario does not name it, but the design's reason, that what a realm answered
can be a token, holds for it too. `withheld` finds neither, since the value is
not the credential that was sent.

The mend tells every 200 of a realm that gives no usable token by its status
alone, with no word of the parser's. A row for each body goes into
`a_credential_that_a_registry_repeats_is_not_in_its_words`.

### 2. A credential that a registry repeats in a header is shown in an address

`withheld` looks in the body alone. The store follows the `Link` header of a
page, and names that address in the answer where the next request fails. A
registry that took the password `held-secret` and answered a page of tags with
`link: </v2/x?last=held-secret>; rel="next"`, and then 500, gave:

```text
could not read http://127.0.0.1:10003/v2/x?last=held-secret; it said: down
```

The requirement says that "No answer of the registry store SHALL repeat" a
credential that the host's Docker configuration holds. By the code, the same
holds for each other address that a registry gives, for which no test was run:
the `Location` of an upload and of a declined mount (`upload_to`), and the
`realm` of a challenge.

This needs a registry that behaves oddly, and none is known that does. The
requirement is written with no exception, so either the headers that timber
takes an address from are held to it too, or its text says which part of an
answer it is of.

## What holds

- **The last report's points.** Both lookups are handed one text of one file,
  and a member given twice is unreadable in both. An answer that repeats the
  credential in its body, plain or in JSON's escapes, is told by its status.
  The body is private to the client, and each reader of it takes a type.
- **When an apply tells.** `converge` holds every step after the judging, and
  its one caller tells how each ended: `succeeded` once the report is
  recorded, `failed` with a step and an end from a closed list, and nothing
  where the version ran already. The tools come from the landed head's policy.
- **The key.** It is read apart from the deploy's keys, and only once the
  binding knows that it tells the tool. The report and the target get none of
  it.
- **The minutes.** The files and the tool each have a minute, the tools are
  told in turn, and a run that is over its time is ended with its group.
- **GitHub.** One deployment for each deploy, its statuses, the earlier ones
  made inactive, others' left, and an address judged by its host before a key
  is asked for.
- **Setup and the workflow.** The job's token is named once for GitHub, and
  another tool's key is in the installation's place.

These rest on a reading of the core's apply, telling, workflow and setup code
and of the command's telling code. Of their tests, only the names were read,
beside the checks' result. The policy's reader, the conformance groups, the
fakes, the site's pages and the plugin's skill were not read again, so the
next verification reads them before it archives.

## The checks

- The checks that the repository names passed at `10e3f6a07`: exit 0, 28
  tasks, 23 of them replayed.
- The binary tier and the live test on GitHub were not run for this report.

## OpenSpec

- `openspec instructions apply --json`: 61 of 61 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.
