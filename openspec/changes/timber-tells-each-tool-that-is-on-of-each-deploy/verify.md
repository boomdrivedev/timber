# Verification

The repository's checks and OpenSpec's pass, and the three findings of the
report at `34a584a10` are mended. One requirement that was added since is met
in part: a registry's credential can still be in an answer of the registry
store. So the change is not archived. The code read is that of `42e6896bf`.

## Found

### A body that the registry answers with 200 is told with no credential taken out

`registry-store` requires that "No answer of the registry store SHALL repeat
[...] a credential that the host's Docker configuration holds, for a read with
an end and for every other". `Answered::words` takes the credential out, and
so does the reading of a realm's token, by `asked.without(&e.to_string())`
(`crates/timber-command/src/profiles/store/registry/client.rs:464`). The other
readings of a body do not. Each puts the parser's own words in the answer, and
the parser quotes a string that it did not expect:

| In `registry/mod.rs` | What is read |
|---|---|
| `tag_at`, by `oci::cached` | the manifest of a tag |
| the referrers tag and `referrers_api`, by `Referrers::parse` | the referrers; its own words quote the `mediaType` too |
| `versions` and `cache_entries` | a page of tags |
| `namespace` and the versions of a package | GitHub's answers, asked with the credential's password as the token |

So a registry that asks for `Basic` and answers `200 OK` to `tags/list` with
the JSON text `"held-secret"`, where that is the password, gives an answer
that holds `held-secret`.

The test shows that the parser repeats it, and leaves this case out:
`a_credential_that_a_registry_repeats_is_not_in_its_words` holds the same body
from a realm to `(the credential)`, and passes over `Basic` with `200 OK` by a
`continue`.

`versions` quotes a tag that it cannot read, which is text of the registry's
in the same way.

The mend is that every word made from an answer's body goes through
`Answered::without`, with a test of a `200 OK` under `Basic` through one of
these reads. The two reads by digest need none, since their bytes are held to
the digest first.

The risk is small: the registry has the credential already, and has to send it
back in place of a list. It is a finding since the requirement says "no
answer", and since the run's output can be read by more people than the
registry's.

This is read in the code. No test was run to show it.

## What holds

- **A credential helper's words.** `unfound` names a helper that failed and
  nothing that it printed, for the lookup with an end and for the one with
  none. "credentials not found" still means no credential. The other errors of
  `docker_credential` 1.4.0 are fixed texts. The line of a tool that was told
  nothing is tested for it.
- **One reading of the Docker configuration.** `within` holds `credsStore` and
  `credHelpers` to the forms of the crate, and has the crate read `auths`
  before any helper is run. The order is the crate's: the registry's own
  helper, the file's entry, the helper of every registry. The test holds the
  wrong forms, another spelling, an identity token, an empty helper's name, an
  empty answer and a file that is no JSON.
- **A registry's refusal.** The words of a registry and of a realm that refuse
  a request hold neither the header's value, nor the password, nor an identity
  token, plain or as the form encodes it.
- **A short line of a key.** Decision 5, the requirement's title and the
  comment on `LINE` say that a line of seven characters or fewer stays, and
  why.
- **The findings before those.** Nothing that changed since `34a584a10`
  touches the telling, the limits or the core. Those parts were read again in
  `profiles/tools/mod.rs`, `program.rs` and `run.rs`, and hold as that report
  says.

## The checks

- `sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`,
  once with no command after it, on a clean tree at `42e6896bf`: exit 0,
  "passed: 28 tasks (23 replayed)". It left out the three `cli:dist-*`
  archives and `site:release`, which run only in the forge.
- The binary tier and the live test on GitHub were not run here. The tasks say
  that the binary tier's tests were run by hand.

## OpenSpec

- `openspec instructions apply --json`: 56 of 56 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.
