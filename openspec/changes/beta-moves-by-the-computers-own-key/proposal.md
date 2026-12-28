# Proposal

## Why

A computer with no forge can build a version, sign it and publish it, and the
version can never reach `beta`: each check refuses its move as made in no run,
and its files as having no build record. So a small site cannot go live from
its owner's own computer. A channel's policy says which executors it trusts,
each by its signer, and no check asks where one runs
(`a-channels-policy-says-which-executors-it-trusts@776dbcef422a`).

## What Changes

- A move that the policy makes counts where one of the channel's promoters
  signed it: a computer's key or a key service's key by its listing alone, and
  a workflow by its identity in a run on the governed branch, as today.
- A version's build record counts by the same promoters: each file carries a
  provenance of the version's revision, which landed on the governed branch.
- Where the landing commit names a signed result for a check that makes files,
  a publish takes that result's file alone, keeps the result in the file's
  provenance, and each later check holds the file to it. timber reads the
  `Sluice-Signed-Result` trailer for that.
- An apply, `timber follow`, `timber verify` and a layout of the version's own
  repository count such a move alike, through one path for every executor.
- A layout in another repository, and a drive that follows, read no landing.
  Each counts a workflow's moves, whose signature proves the branch, and
  refuses a computer's, naming that the landing cannot be read there
  (`a-layout-counts-a-move-on-the-branch-its-sync-runs-for@e0e58a7fcc29`,
  `a-machine-that-the-policy-names-vouches-for-the-publishers-ledger@1d71ecc3cab2`).
- The record names the signer whose key made the move, as the policy's move and
  never as a person's.
- Each provenance, the notes' too, and each move that the policy makes states
  in its signed body which executor made it, by its signer's name, and that it
  was open. No check counts by the statement.
- A refusal, and each page of the site, says which executors a policy trusts,
  and no longer that only a workflow moves `beta`.
- A policy that names no key as a promoter counts and refuses what it does
  today, in the same words, wherever the landing names no signed result. Its
  new claims hold the executor's statement too.

Out of scope:

- Confinement: `confined` on a signer, a channel and `[layout]`, each check
  that asks for it, and a claim that states a confined executor. It is the
  change `a-channel-can-ask-for-a-sealed-machine`, right after this one, and
  the design says where it comes in.
- Naming a computer's key as a promoter in timber's own policy or in that of
  any tool of the family. That is a landing of its own.
- Taking a named result, or its files, for a check that no pass is recorded
  for at the landed revision. It waits on the change by which a publish reads
  the signed results from timber's store.
- A policy record by any signer but the repository's timber workflow. A
  repository with no workflow makes none, so a drive that follows it counts
  none of its moves
  (`a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it@771478ba4f4a`).
- A person's move, which a member alone signs.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `move-checks`: a promoter's key signs a move and makes a build record, a file
  is the one of its landing's named result, the words that say so, and that no
  claim counts by the executor that it states.
- `followed-moves`: a follower refuses a computer's move, since it reads no
  landing.
- `consumer-layouts`: a layout of the version's own repository admits a version
  by a listed key's move, and one in another repository refuses it.
- `policy-moves`: `timber follow` runs on any host that signs as a promoter, and
  each move states its executor.
- `channel-movement`: a key among a given channel's promoters signs for itself.
- `attestation-verification`: verify counts a computer's move as an apply does.
- `seam-contracts`: a signer says whether a listing names a key, landed names
  the landing commit's signed results, and one form states an executor.
- `seam-fakes`: the fakes script both.
- `sluice-landing`: the trailer, and the digest by which a result is known.
- `publishing`: the named result's file is taken, its provenance says so, and
  each provenance states its executor.

## Impact

- `crates/timber-seams`: the signer and landing seams, the refusals, the
  promotion's body.
- `crates/timber-verify`: the check of a move and of a build record, the
  provenance, the run's reader, the landed proof, the host key and key service.
- `crates/timber-core`: publish, the callers of the check, layouts.
- `crates/timber-command`: the sluice landing, the key service profile.
- `crates/timber-fakes`, `crates/timber-conformance`: both seams and the cases.
- `site/`, `README.md` and the Claude Code plugin's setup skill: their words.
- The policy file's form does not change. Each new
  provenance and each new `ci` promotion gains the member `executor`, and a
  provenance gains `made_by` where its landing commit names a signed result.
  A body written before reads as it did.
