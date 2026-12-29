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
- **BREAKING**: each claim is signed in its lasting form. A build record, a
  link, a test and a rebuild take the public catalogue's type and layout, and
  each kind of timber's own takes `https://timber.dev/claim/<kind>/v2`. A
  timber from before this change reads no claim of that type, so a channel
  that has moved under it needs the new timber on every host.
- **BREAKING**: each envelope is written in DSSE's own JSON form, so any DSSE,
  in-toto or Sigstore library opens it, and a computer's signature gives its
  key's fingerprint. An envelope written before keeps its bytes and its digest.
- Each time in a claim is signed as RFC 3339 text in UTC. A target whose time
  of convergence is no such text gets no signed report, and the answer says so.
- Each build record names the policy file that judged its version.
- timber reads all this in one release and signs it in the next, so a drive's
  hosts can be brought up one by one.
- The site says what each type of claim holds, at the addresses that the
  claims themselves give.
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

- The names of the annotations in a version's index. Another unit writes the
  lasting ones, in the same release as this change's signing.
- The times in timber's JSON answers, which stay numbers of seconds.
- Boomdrive Cloud's reader of moves, reports and signed policies, which must
  read `/v2` and an envelope in DSSE's form before a timber that signs them is
  released. That is a change of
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

- `seam-contracts`: each claim is signed under the type that stays, with its
  times as text, in an envelope of DSSE's own form that keeps its bytes; a claim of timber's own kind reads under its second version;
  the binding answers the repository's address, and the drive store
  answers which claims it took before the first that names a repository.
- `host-key-signer`: a signature gives its key's fingerprint as a hint.
- `registry-store`: the lasting media type holds an envelope in DSSE's form
  alone.
- `serving-process`: an envelope crosses the socket as its bytes.
- `publishing`: a build record follows SLSA's layout and names the policy that
  judged the version; a repeat publish takes as made only a claim that counts for
  the repository and the component.
- `version-notes`: the notes' record follows SLSA's layout.
- `installation-reports`: a report is signed only with a time of convergence.
- `site`: a page says what each claim holds, at each address that one gives.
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
  the release that reads the lasting form before any takes the one that signs
  it.
- The events of timber's store keep their schema, no store gains a field, and
  a person writes no new name in a file.
- The change needs nothing of the account's ledger. Its commits are to apply
  on a timber with that ledger and on one without it.
