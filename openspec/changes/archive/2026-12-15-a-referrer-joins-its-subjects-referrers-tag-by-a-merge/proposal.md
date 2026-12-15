# Proposal

## Why

Two releases published to one registry at once, and one was refused.
At 2026-12-15T04:03Z, crew's release (run 49459598481, `850f8370`) and
Boomdrive's publish (run 49459931486, `b6f8f1a7`) ran together against
`ghcr.io/boomdrivedev/timber`. Boomdrive's ended with exit 3, the store
seam answering the component `flake` unreadable: "the referrers tag
sha256-a10f1edd… no longer lists sha256:54919138… once it was pushed:
another writer pushed over it". No version was recorded, because the
index comes last.

A registry with no referrers API keeps a subject's referrers in one
tag, `sha256-<subject hex>`, an image index that lists each referrer.
Two writers that list a referrer of one subject at once each read the
index, add an entry and put it, so the later put drops the earlier
writer's entry. `tag_referrer` reported that as a lost race and never
retried, citing `a-name-moves-only-from-the-digest-it-is-expected-at`.
That claim governs a name, a tag that points at one digest, where a
second put replaces the other writer's move. A referrers tag is a list:
a put of the list read again, with timber's entry added, keeps every
entry the other writer put, so it undoes nothing.

The person accepted the ruling in Boom at entry 5308,
`a-referrer-joins-its-subjects-referrers-tag-by-a-merge@c1c3a0ce7d76`:
timber lists a referrer by a merge that keeps every other writer's
entries, and when another writer's put drops the entry it reads the tag
again and merges again, for up to the registry profile's bound of 30
seconds. The fix proves the merge with a forced order of two writers
(`code-behaves-correctly-under-load@7802bfe8bd6c`).

## What Changes

- attach lists a referrer in its subject's referrers tag by a merge: it
  reads the tag, keeps every entry, adds its own, puts the index and
  reads it back. Where the read back lacks the entry, it reads the tag
  again and merges again, at growing intervals on the store's pace, the
  first wait 250 ms and each after it twice the one before, for up to
  the profile's bound of 30 seconds from the first read back that lacked
  it. Once the bound has passed it is answered unreadable in the words it
  gives now.
- `tag_referrer` cites
  `a-referrer-joins-its-subjects-referrers-tag-by-a-merge` in place of
  the claim on a name's move.
- A name's move is unchanged: it still moves only from the digest it is
  expected at, and a refused move is never retried
  (`a-name-moves-only-from-the-digest-it-is-expected-at@50ec192ba878`).
- The registry profile's unit tests force the order of two writers, the
  second's put dropping the first's entry and the first listing it
  again, and run the merges to the bound. The binary tier's test of a
  referrers tag put over before the read back expects the merge again.
- The site's page on stores says how attach lists a referrer.

Out of scope:

- A registry with a referrers API, where the registry keeps the list and
  timber puts no tag; it is unchanged.
- A lock on the referrers tag, which a stopped writer would leave held;
  the ruling's Options set it aside, and no later change waits on it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- The registry profile's spec: the referrers tag is written by a merge,
  merged again while another writer puts over it, up to the profile's
  bound.

## Impact

- `crates/timber/src/profiles/store/registry/mod.rs`: `tag_referrer`, the
  bound's doc and the unit tests.
- The binary tier's test of a referrers tag put over before the read
  back, `a_referrers_tag_put_over_before_the_read_back_is_merged_again`
  in `crates/timber/tests/end_to_end/`.
- `site/src/content/docs/guides/integrations/stores.mdx`.
