# Proposal

## Why

A following drive must count a followed move only where the publisher's
own check would
(`a-follower-counts-a-followed-move-only-where-the-publishers-check-would`),
and it has no checkout of the publisher's repository. timber's check of a
move reads git, the store and the drive store, so today neither headwater
nor timber's page can run it.

## What Changes

- timber-verify checks the moves of one channel from signed records
  alone: the moves, the repository's policy records, the policy and root
  files that those records name by digest, and each version's index and
  claims. It reads no git, no cloud, no registry, no file and no clock.
- The check of a move lives in timber-verify, once. timber's apply,
  promote, record, follow and layouts run it over what git and the bound
  seams answer, and a follower runs it over the records it holds. So do
  the reading of the policy file and the telling of a member's passkey.
- timber gains the claim kind `policy_landing`: the record of a policy's
  landing that the timber workflow signs
  (`a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it`). It
  names the policy file and each root file by digest, and the record
  before it.
- A move that the policy makes counts where its signer, its run, its
  predecessor and its version's claims satisfy the policy of the newest
  policy record.
- A person's move is refused, naming the signed head that it lacks. So is
  a move whose policy asks a soak, since no signature covers a failed
  apply.
- Each refusal names, by digest, the record or the file that is missing
  or wrong.
- Every check of a move also refuses one whose claim names another
  revision than its version's.
- The WebAssembly module exports the check as `moves(records, sigstore,
  at)`, held to example channels in both builds.

Out of scope, and what each waits on:

- Signing and writing policy records:
  `timbers-workflow-records-each-policy-change`, which takes this change's
  form of the record.
- Storing the records and carrying them in the follow read:
  `timbers-store-holds-a-signed-record-of-each-policy-change` and
  `a-follow-read-carries-the-policy-records`.
- headwater's call of the check:
  `headwater-reads-each-follow-its-source-names`.
- Counting a person's move, or a soak, under a signed head of the
  publisher's store and ledger: the second half of the design
  (`a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record`,
  `a-machine-that-the-policy-names-vouches-for-the-publishers-ledger`).

## Capabilities

### New Capabilities

- `followed-moves`: the check of one channel's moves from signed records
  alone, what it is given, what it counts, and what each refusal names.

### Modified Capabilities

- `move-checks`: the check of a move is one, whoever gathers its records,
  and a move names its version's revision.
- `seam-contracts`: `policy_landing` is a kind of claim.
- `policy-file`: `policy_landing` is no kind that a signer claims or a
  require names.
- `verify-module`: the module checks a channel's moves.

## Impact

- `crates/timber-verify` takes the check of a move, the policy file's
  reading, the passkey signer and the reading of a version's index. It
  gains `semver`, `coset`, `passkey-types` and `x509-cert`, each of which
  builds for `wasm32-unknown-unknown`, and takes no git and no network.
- `crates/timber-core` keeps the gathering: git, the landing, the drive
  store, and the counted approvers.
- `crates/timber` keeps git's half of the policy file profile.
- `crates/timber-seams` gains the claim kind and its refusals.
- headwater, timber's page and boomdrive-cloud take the module's new
  function and the record's form.
