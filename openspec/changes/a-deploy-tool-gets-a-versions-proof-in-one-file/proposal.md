# Proposal

## Why

A deploy tool that an adapter runs has only timber's word that the version was
checked. A tool that holds a production account wants to check for itself,
offline and before it takes a version, who built it, what its checks said and
who moved the channel. timber holds the signed records that answer this, and
hands a run none of them
(`an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@7ae9f7b3580e`,
point 4).

## New names

| Name | Where | What it is |
|---|---|---|
| `TIMBER_PROOF` | the variables of an apply's runs, and of a program that tells a tool of a deploy | the path of the proof |
| proof | the guide and the specs | one JSON file with what was signed for the version |
| `format` | the proof | the file's own form, `timber-proof/1` |
| `indexes`, `claims`, `moves` | the proof | the version's index, every claim beside it and its files, and the channel's moves |
| `--proof` | `timber verify` | the proof to check in place of a version |
| `--policy-file` | `timber verify --proof` | the reader's own copy of a policy, in the form of `.config/timber.toml` |
| `--repository` | `timber verify --proof` | the address of the repository that the claims are to be for |
| `--from` | `timber verify --proof` | the index that the reader knows to run now |
| `not_checked` | the JSON answer of `timber verify --proof` | what the file can't show, apart from what is refused |

## The command

```sh
timber verify --proof "$TIMBER_PROOF" --policy-file trusted/timber.toml \
  --policy channel:stable --repository https://github.com/acme/shop \
  --component web --from sha256:<index>
```

## What Changes

- Each run of an apply sees `TIMBER_PROOF`, the path of one file with the
  version's index, every claim beside the index and beside each of its files,
  and the channel's moves. The moves begin with the one that brought the
  version that runs now. Where none runs, the file holds every move.
- Each record stands as its signer made it. A person's yes is the move that
  the person signed, so `moves` carries it.
- The file never says whom to trust. A deploy tool reads it with a policy of
  its own.
- `timber verify --proof` checks the file with that policy, and says what
  counts, what is refused and what no file can show. It reads no store, no
  checkout and no network. It counts no claim for another repository or
  component than the reader names.
- A program that tells a tool of a deploy sees the same file at `started`,
  `succeeded` and `failed`. At `inactive` it sees none.
- A store answers the exact bytes that it holds under a digest, so that the
  index in the proof has the digest in `TIMBER_INDEX`.

## Out of scope

- What proves that a file leaves nothing out: a soak, a failed check, a newer
  move. It waits on the change that gives a follower the signed head of the
  publisher's store
  (`a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record@8508690b9986`).
- Where a person's yes comes from. It is the work of the unit
  `a-channel-moves-on-its-approvers-signed-yes`; its signed move needs no
  change of the file.
- The pool on AWS CodeBuild, whose publishing project can hand the proof to an
  account's own check
  (`one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project@a3e3b420ec17`).
  It is work of the repository `boomdrive`.

## Capabilities

### New Capabilities

- `version-proof`: what one file holds of the signed records of a version, in
  which form, and what it leaves for its reader to decide.
- `proof-verification`: what the check of a proof is given, what it counts,
  refuses and can't check, and how it says so.

### Modified Capabilities

- `installation-apply`: an apply gathers the proof and hands it over with the
  verified version.
- `adapter-definitions`: an apply's runs see `TIMBER_PROOF`, and its file is
  removed after the apply.
- `alchemy-adapter`: the deploy sees `TIMBER_PROOF`.
- `deploy-telling`: a tool's program sees `TIMBER_PROOF` at each state but
  `inactive`.
- `seam-contracts`: a store answers the bytes that it holds under a digest.
- `command-line`: `timber verify` takes a proof, and its exit.
- `conformance-suite`: the store's group holds a store to those bytes, and the
  core's group for apply holds the proof that is handed over.

## Impact

- The first commit makes the file, and needs nothing else: `timber-seams`,
  `timber-core`, `timber-fakes`, `timber-conformance`, and in `timber-command`
  the stores, the adapter's runs and the program of a tell.
- The second commit is `timber verify --proof`, in `timber-verify` and
  `timber-command`. It stands on the change
  `each-signed-record-names-its-repository-and-component`, which lands first
  and gives the address and the check of a claim's names.
- Neither touches a file of the account's ledger or calls a function that only
  the ledger brings, so both apply on a timber without it.
- The guide `guides/integrations/targets.mdx`, the page `how-it-works.mdx` and
  the plugin's skill `setting-up-timber`.
- No new dependency, no new setting, and no change to what timber signs or
  stores.
