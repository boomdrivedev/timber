# Proposal

## Why

sluice's later signers will name, beside each check, the digest of each
file that the check made, and will say whether the run pushed those files
(`a-pass-names-the-digest-of-each-file-its-check-made@57ec1c98b5a8`,
`a-run-ends-with-the-push-of-its-cache-entries@ee8b1cb91132`, point 4).
timber refuses such a signed run whole today, because its subjects are
more than its results. A publish would stop at the first one, so every
timber that publishes has to read the form before any signer writes it.

## What Changes

- The sluice landing reads a signed run whose results name their files
  and which says in `pushed` whether it pushed them, from a host's
  envelope and from a pool's bundle.
- The landing refuses what sluice's reader refuses, by the same points of
  the form. Such a run is unreadable, naming the record and the point.
- A run with no `files` and no `pushed` reads as it does today.
- Neither changes a publish. A landing whose runs name their files gives
  the version that it gives over the same runs without them, whatever
  `pushed` says.
- The site's landings guide says what a signed run may name.

## The form

sluice owns the form, and fixes it in its change
`sluice-reads-a-signed-run-that-names-its-files` at commit 905d7231a, in
`proposal.md` under "The form of a signed run that names its files".
timber reads it by these five points, numbered as sluice numbers them:

1. A result may hold `files`, an object that gives each file's name the
   SHA-256 of its bytes in 64 lowercase hex digits. Only a result that
   ran and passed names files.
2. A file's name is the result's key, alone or followed by `.` and an
   ending, all in ASCII letters, digits, `.`, `_` and `-`. A run names a
   file once.
3. A file's subject has the file's name, and its digest as `sha256`.
4. The subjects are one for each result, in the order of `results`, each
   followed by one for each of its files, in the byte order of their
   names, and no other.
5. The predicate holds `pushed`, `true` or `false`, where a result names
   a file, and only there.

sluice's example of the form is `example/signed-run.json`, the envelope as
a signer's ref holds it, and `example/statement.json`, its statement
decoded. Both are copied byte for byte from that commit's `example/`, and
stay in sluice at `crates/sluice/tests/signing/run-with-files/`. The first
task moves them to timber's fixtures. The signer's public key is:

```
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKsPoRE1n3H/52LTPidFwYDcHGgPs2xXBYxBVWai5Qp6
```

## Out of scope

- Requiring a digest, taking a file by the digest that its pass names,
  and counting a pass by `pushed`: timber's later change
  `timber-takes-only-trusted-passes-and-each-file-by-its-digest`, which
  waits on this one. Until then a publish takes each file by its build
  identity, as it does today.
- Writing the form: sluice's later change, which waits until each timber
  and each sluice that reads the records reads it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sluice-landing`: a signed run may name the files that its checks made
  and say whether it pushed them. It is held to sluice's form, and its
  verdicts are those of the same run without them.

## Impact

- `crates/timber/src/profiles/landing/sluice/`: the reader of a record,
  its fixtures and its tests. No seam type, no core code, no command's
  output and no event changes.
- `site/src/content/docs/guides/integrations/landings.mdx`.
