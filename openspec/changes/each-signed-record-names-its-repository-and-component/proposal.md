# Proposal

## Why

One key can sign for many repositories: a computer's key does, and so does
a pool's. Two repositories can each have a component `web` with a channel
`beta`. A claim that timber signs today names neither its repository nor,
in a build record, its component, so a true signature made for one project
can be shown for another
(`each-claim-that-timber-signs-names-its-repository-and-its-component@073e6f40211d`).

## What Changes

- Each claim that timber signs names its repository's address, or says that
  it has none: a build record, the notes' record, a link, a move, a report,
  a layout policy, a signed policy, a policy's landing and a fetch. Each
  names its component where it is about one.
- A build record gives the address where SLSA has its place for the source,
  beside the commit, and the component among the external parameters.
- The host that signs reads the address from its own checkout, from the
  landing's remote. It holds no user, token or path of a computer's disk.
- **BREAKING**: timber's own kinds are signed under a new version of their
  type, `https://timber.dev/claim/<kind>/v2`. A timber from before this
  change reads no claim of that type, so a channel that has moved under it
  needs the new timber on every host.
- timber counts no claim that names another repository or another component
  than the one it is read for: in the policy's move, a person's move, an
  apply, a report, a soak, a signed policy, a layout, a follower,
  `timber verify` and the check of an export. The refusal names both.
- A repository with a new address keeps its claims: one that names an
  earlier address counts where timber's store holds a claim that named it.
- **BREAKING**: a claim without these names counts only where timber's store
  took it before the first claim of its kind that has them. A version that
  was published before, and that no store of the drive holds, is published
  again before a channel or a layout takes it.
- **BREAKING**: no channel takes a version whose build record says that its
  repository has no address. Such a version is still published, for a trial.
- The guides show the names, and say what each new refusal means.

Out of scope:

- Signing the catalogued kinds in SLSA's and in-toto's own layouts, and each
  time as text. It waits on the change
  `timber-signs-each-claim-under-a-type-that-stays`. This change puts
  the names at the same places in either layout, so either can land first.
- Boomdrive Cloud's reader of moves, reports and signed policies, which must
  read `/v2` before a timber that signs it is released. That is a change of
  the cloud's repository, for the planner to place before the release.
- Proof for a follower of an earlier address and of what the publisher's
  store took first. Both wait on the change that gives a follower the signed
  head of that store
  (`a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record`);
  until then a follower refuses what it can't prove.
- A result of the merge queue's, which is sluice's claim. timber carries it
  as it was made.

## Capabilities

### New Capabilities

- `claim-names`: what repository and component each claim that timber signs
  names, how the address is read and written, and which claims count for the
  repository and component that a check reads for.

### Modified Capabilities

- `seam-contracts`: a claim of timber's own kind reads under its second
  version, the binding answers the repository's address, and the drive store
  answers which claims it took before the first that names a repository.
- `publishing`: a repeat publish takes as made only a claim that counts for
  the repository and the component.
- `attestation-verification`: the two forms count alike where each names its
  repository or was taken before the names, and verify says why a claim that
  names another counts for nothing.
- `followed-moves`: a follower holds each claim to the repository and the
  component that its reader follows.
- `export-verification`: a step's claim names the repository of its event.
- `consumer-layouts`: a layout holds a version's claims to the repository
  that its index names, and to one component.

## Impact

- Code: `timber-seams` (the claim, its types, the address, the drive store's
  and the binding's contracts, the refusals), `timber-verify` (the one place
  a claim is told, the check of a move, the follower, the export),
  `timber-core` (publish, moves, apply, reports, counted policies, layouts,
  verify), `timber-command` (the binding, the drive store's profiles),
  `timber-fakes`, `timber-conformance`, and `site`.
- Every host of a drive, and the action's commit that a workflow pins, take
  the release that holds this change before a channel moves under it.
- The events of timber's store keep their schema, no store gains a field, and
  a person writes no new name in a file.
- The change needs nothing of the account's ledger. Its commits are to apply
  on a timber with that ledger and on one without it.
