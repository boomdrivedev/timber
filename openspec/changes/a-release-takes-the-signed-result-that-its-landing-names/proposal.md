# Proposal

## Why

A release on GitHub's machine cannot read the signed results of the
checks that let a commit land: they are in sluice's store on a host. So a
landing commit names each such result by its hash, and the run's push
writes the result to the registry beside its files. timber has to
take its half of that now: sluice switches only after a timber that reads
both forms is released.

## What Changes

- **The push ends with the signed result.** `timber push <folder>` takes
  the file `signed-result.json` beside the files of a run. It stops at the
  first file that fails, reads each file back, and writes the result last,
  under the hash of its bytes. Bytes that are there already get a new push
  moment, so their keeping time starts again.
- **The landing says which results it names.** timber reads each
  `Sluice-Signed-Result` line of the landing commit: a check, a system and
  a hash, or `none` where no required check makes files.
- **The release takes each result by its hash.** It asks the registry for
  the bytes, and takes them only where they give the hash, a signer that
  the policy names made them, and they say that the check passed on the
  system. It takes each output by the digest in the result, and builds
  nothing.
- **A lost result or file refuses the release**, with the whole command
  that makes both again: `sluice check <commit> --check <name> --again`,
  with `--branch` where the branch is not the default one. The next
  landing carries the commit's changes, where it comes within 7 days of
  that run.
- **A landing with no line at all is refused** where an earlier landing of
  the branch has one: an older sluice made it. A landing from before the
  first line is read as today, from `refs/sluice/runs`.
- **A renamed or moved repository** publishes from the root that it left:
  the publish copies each result that its landing names, with its files.
- **A signed run no longer has to say whether it pushed.** The signature
  now comes before the push. Runs of both forms read.
- **`timber check` refuses two policies**: one that asks for the verdict
  of a landing's check that makes no file, and one that keeps cache
  entries for less than 14 days.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cache-push`: a folder's push stops at the first failure and writes the
  signed result last; bytes held already get a new push moment.
- `command-line`: what `timber push <folder>` writes, says and exits with.
- `seam-contracts`: the landing answers the results that a landing names,
  reads one, and gives the command that makes it again; the result's name;
  the two refusals.
- `sluice-landing`: the line of the landing commit, a stored result, and a
  run that says nothing of its push.
- `branch-landing`: a plain branch names no result.
- `publishing`: a release from named results, and its refusals.
- `cache-entries`: a sync takes the passes that a landing names.
- `cache-keeping`: prune and a move of the store read a newest landing's
  entries from its results.
- `registry-store`: a signed result is in `cache/runs`.
- `host-bindings`: the store of a root left reads its cache entries and its
  signed results, and an older root's store reads past its mark.
- `layout-store`: a signed result is listed as no build's entry, and an
  entry named again gets a new moment.
- `policy-check`: the two refusals.
- `seam-fakes`: the fake landing names results.
- `conformance-suite`: the landing and store groups hold both.

## Out of scope

- sluice's half: the line in the landing commit, the copy of a line, the
  signing before the push, `--again`, and which result a line names. It
  waits for a timber release with this change. This change is tried on
  signed results made in the form that sluice writes.
- Any rule in Boom. The path is tried in the playground first.
- The bundle before the push in sluice-action's sign job: that action's
  next version.
- How long prune keeps a signed result, the files of a landing of the last
  30 days, and prune's refusal of a partial clone: `timber-prune-keeps-each-result-that-a-landing-names`,
  after this change. Until then prune lists no signed result, so it removes
  none.
- The credential of the push:
  `timber-push-signs-in-for-cache-entries-alone`. It has to cover
  `cache/runs` too.
- The policy of Boomdrive Cloud's repository, which asks for the verdict of
  a check that makes no file. It is mended there before its switch.
- `timber push <revision>` and `--left`, which write no signed result and
  renew no moment.

## Impact

- `crates/timber-seams`: `landing.rs`, `store.rs`, `error.rs`.
- `crates/timber-core`: a new `results.rs`; `push.rs`, `publish.rs`,
  `cache.rs`, `named.rs`, `moved.rs`, `prune.rs`.
- `crates/timber-command`: `profiles/landing/{sluice,branch}`,
  `profiles/store/{registry,layout}`, `commands/{push,sync,check}`.
- `crates/timber-fakes`, `crates/timber-conformance`.
- The site's pages `how-it-works`, `landings`, `stores` and
  `self-hosting`, and the plugin's skill `setting-up-timber`.
- No new crate, and no new dependency between crates.
