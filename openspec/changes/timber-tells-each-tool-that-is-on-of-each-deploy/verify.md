# Verification

A second reading of what changed since `3e2e4a518`, in the code of
`10e3f6a07`. One point is open, so the change is not archived: a cache listing
that was read before is refused now where the registry's password is a text
that the page of tags holds. A throwaway test showed it, and is not kept.

## Found

### A cache listing is refused for a password that its page holds by chance

`cache_entries` (`crates/timber-command/src/profiles/store/registry/mod.rs`)
asks `withheld` of each page of tags that it read with a 200. A page always
holds the repository's name and its tags, so a short or common password is
found in it though the registry repeats nothing. The test took the cache of
`acme/site`, and a page that names `acme/store/acme/site/cache/moon`:

| The page's tags | Password `held-secret` | Password `site` |
|---|---|---|
| `b7e1`, and `v1_FOREIGN`, which this store could not have written | both entries are listed | the whole listing is unreadable |
| `b7e1`, and `gone`, whose manifest answers 404 | `gone` is absent | `gone` is unreadable, told as a 200 that repeats the credential |

At `3e2e4a518` the code answered both rows for `site` as for `held-secret`.
Two things follow:

- `timber prune` stops at the first row with nothing removed, since it takes
  the listing's answer as its own. One tag of another tool is enough.
- In the second row an absent entry is told as unreadable, and any other
  error of an entry loses its own words, though the answer that it came from
  may repeat nothing.

The requirement in `registry-store` is on the words of an answer. It gives no
reason to refuse a listing that was read, and neither it nor the design says
that one is.

The mend holds back words and refuses no read: each entry is listed as before,
and only an error whose own text holds the credential is told by the status,
with its kind kept, absent among them. The table of
`each_read_of_an_answer_that_repeats_the_credential_is_told_by_its_status`
has a row, "an entry's tag", that expects the refusal, so it changes too. Both
rows above get a test with a short password.

`versions` asks the same of a page, but only where a tag names no version,
which was an error before as well. There only the words differ.

## What holds

- **No way round for a body's words.** `body` is read in `client.rs` alone.
  `words`, `json`, `cached`, `cache_pushed` and `referrers` each go through
  `told`. `digest` gives a digest alone, and `bytes_of` the bytes once they
  are those of the digest asked for. In `mod.rs`, the words made of a value
  that was read, an account's type and a tag that names no version, are held
  back too.
- **Answers with no credential in them.** Where `withheld` finds none, the
  words are those of before, a realm that answers no token apart, which the
  spec changes. But for the cache listing, no read under a 200 is refused: a
  short password in an account's or a package's answer changes no value.
- **One text, read once.** `credential_at` reads the file once and hands its
  text to either lookup. By the crate's own source, members that it does not
  know are passed over in both, and an entry with none of the four members
  gives no credential in both, so the helper of every registry is asked next.
- **The spec and the design** say what the code does, but for the listing.

Two things are known and are written down for another change, so they are not
findings: an address that a registry gives in a header is named in an error as
it was asked, and a realm that answers 200 with a bare JSON string has that
string quoted by the parser.

## The checks

- The checks that the repository names passed at `10e3f6a07`: exit 0, 28
  tasks, 23 of them replayed. No code changed since.
- The binary tier and the live test on GitHub were not run for this report.

## OpenSpec

- `openspec instructions apply --json`: 61 of 61 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.
