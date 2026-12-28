# Proposal

## Why

A deploy tool that an adapter runs has only timber's word that the version was
checked. A tool that holds a production account wants to check for itself,
before it takes a version, who built it and who moved the channel. timber holds
the signed records that answer this, and hands a run none of them
(`an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@7ae9f7b3580e`,
point 4).

## New names

| Name | Where | What it is |
|---|---|---|
| `TIMBER_PROOF` | the variables of an apply's runs, and of a program that tells a tool of a deploy | the path of the proof |
| proof | the guide and the specs | one JSON file with what was signed for the version |
| `indexes`, `claims`, `moves` | the proof | the version's index, each file's build record, and the channel's moves |

The three members have the names and the forms that the check of a followed
channel reads already (`followed-moves`).

## What Changes

- Each run of an apply sees `TIMBER_PROOF`, the path of one file with the
  version's index, the build record of each file, and each move of the channel
  since the version that runs there now. Where none runs there, the file holds
  every move.
- Each record stands as its signer made it. A person's move carries that
  person's own signature, which is the approval.
- The file never says whom to trust. A deploy tool reads it with a list of its
  own: the keys that it trusts, and what each may deploy.
- A program that tells a tool of a deploy sees the same file at `started`,
  `succeeded` and `failed`. At `inactive` it sees none.
- A read, and the install of packages, see no proof.
- A store answers the exact bytes that it holds under a digest, so that the
  index in the proof has the digest in `TIMBER_INDEX`.
- The guide says what the file holds and how a deploy tool checks it.

## Out of scope

- A list of trusted keys for a deploy tool, and a program that reads the proof
  with one. Both are the deploy tool's own, and wait on no change of timber.
- A mode of `timber verify` that takes the proof. The claim asks for the form
  that it reads, and no more.
- The pool on AWS CodeBuild, whose publishing project can hand the proof to an
  account's own check
  (`one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project@a3e3b420ec17`).
  It is work of the repository `boomdrive`.

## Capabilities

### New Capabilities

- `version-proof`: what one file holds of the signed records of a version, in
  which form, and what it leaves for its reader to decide.

### Modified Capabilities

- `installation-apply`: an apply gathers the proof and hands it over with the
  verified version.
- `adapter-definitions`: an apply's runs see `TIMBER_PROOF`, and its file is
  removed after the apply.
- `alchemy-adapter`: the deploy sees `TIMBER_PROOF`.
- `deploy-telling`: a tool's program sees `TIMBER_PROOF` at each state but
  `inactive`.
- `seam-contracts`: a store answers the bytes that it holds under a digest.
- `conformance-suite`: the store's group holds a store to those bytes, and the
  core's group for apply holds the proof that is handed over.

## Impact

- `timber-seams`: the type of the proof, `Verified`, and one operation of
  `Store`, which each store and each stand-in of one gains.
- `timber-verify`: `followed` takes the form of its records from
  `timber-seams`. What it reads and answers stays as it is.
- `timber-core`: `apply` and `telling`.
- `timber-fakes`, `timber-conformance`: the store's operation and the scenarios.
- `timber-command`: the stores, the adapter's runs, and the program of a tell.
- The guide `guides/integrations/targets.mdx` and the plugin's skill
  `setting-up-timber`.
- No new dependency, no new setting, and no change to what timber signs.
