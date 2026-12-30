# Proposal

## Why

A version's proof lies in the registry that the version was published to, and
that registry can be private. The GitHub release of the version holds its files
and their checksums and nothing that says who built them, so nobody outside can
check a program that they download. A checksum beside a file says only that the
two came together: whoever replaces the file replaces it too.

## What Changes

- `proof = true` in a release's table,
  `[integrations.github.releases.<component>]`, adds one file to each GitHub
  release: `timber-proof.json`, the version's proof in the one form that
  `timber verify --proof` reads (`timber-proof/1`). It is off where the table
  doesn't give it, since a copy that somebody took can't be called back.
- The file holds the kinds of record that the guide lists and no other, so it
  names no installation and no credential.
- Each later apply of a version writes the file again where those
  records or its channel's moves changed, so it ends with the channel's last
  move. That holds for an apply that finds the version running already, so the
  release of the version that runs takes the file once the table asks for it.
- An immutable release takes no new file. The apply leaves it, ends well, and
  says that its proof ends before the last move, or that it has none.
- On a release that a person published from an Action's draft, an apply writes
  `v<major>` and this file, and nothing else.
- `timber verify --proof` takes the files that a person downloaded, each by
  `--file`, and names the one that is refused and why.
- `timber verify --proof` takes `--signer` in place of a policy file: a
  workflow's identity, or the file of a public key. With neither, it checks
  nothing and tells who signed.
- The guide shows the whole check of a download, and lists what `proof = true`
  makes public.

```sh
gh release download v1.2.0 --repo acme/shop
timber verify --proof timber-proof.json --file shop-x86_64-linux.tar.gz \
  --signer https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main \
  --policy channel:beta --first \
  --repository https://github.com/acme/shop --component shop
```

## New names

| Name | Where | What it is |
|---|---|---|
| `proof` | the table of a GitHub release | whether its release carries the version's proof; false where it isn't given |
| `timber-proof.json` | the assets of a GitHub release | the version's proof |
| `--file` | `timber verify --proof` | a file that the reader has, any number of times |
| `--signer` | `timber verify --proof` | the one signer that the reader trusts, in place of a policy file |
| `given` | the JSON answer of `timber verify --proof` | each such file, with `matches` or `refused` and why |

## What a reader needs, and what the files alone can show

The reader says whom they trust, what they look for and which move they last
took (`what-a-proofs-reader-says-for-itself@862979a190e2`). The release holds no
policy, since whoever replaced a program would replace the policy beside it.
The project's own page gives the whole line to copy. Nothing else is needed: no
account, no registry, no checkout and no network but what fetched the files.

| who signed the build record and the last move | the reader gives | the answer |
|---|---|---|
| a workflow | `--signer <identity>` | counts, exit 0 |
| a key, on a computer or in AWS KMS | a policy file whose signer has `vouches_for_landing = true` | counts, exit 0 |
| a key | `--signer <file>` | the landing is `not checked`, exit 1 |
| a person the last move, as a way back | a policy file that lists their key | whether the key is a person's is `not checked`, exit 1 |
| a person the last move, by another key than the one given | `--signer` | the move is refused, exit 1 |

`--signer` is for a channel that each publish moves, such as `beta`. A channel that
takes its versions from another, or that people move, needs a policy file.

Each file's own line says in every case whether its bytes are the ones of the
proof.

## The packslip beside it

`a-github-release-carries-a-packslip-that-the-publish-signed@947e314dcde0` gives
a release another file, which nothing builds yet. The two lie side by side in
one release:

| | `timber-proof.json` | `packslip.sigstore.json` |
|---|---|---|
| for | `timber verify` | mise and other installers |
| holds | the version's listed records as their signers made them | one new signed list of the archives, their systems and programs |
| signed | by nobody: its records carry their own signatures | by the publish, in the repository's GitHub job alone |
| made | by the apply, wherever it runs, where the table asks for it | by the publish, as an artifact of the version |

Neither names, reads or needs the other, and their names differ. A packslip is
an artifact of the version, so its build record comes into `claims`, and its
manifest into `manifests`, as those of the version's notes do.

## The rules this rests on

- `a-github-release-is-made-only-for-its-versions-tag@21898b99ef52`: the names
  that an asset may have, `timber-proof.json` among them, and when an apply may
  and must write it.
- `a-github-release-target-runs-gh-with-a-token-read-at-use@6911c2c07610`:
  `proof = true`, a later apply, an immutable release and an Action's release.
- `what-a-proofs-reader-says-for-itself@862979a190e2`: `--signer`, no default,
  `--from` and `--first`, and a key's word for the merge.
- `a-bundle-is-verified-under-a-given-root-with-no-service@e2b1e1c9e6aa`: the
  check asks no service.
- `an-attestation-is-kept-only-beside-its-digest@8f1d60976e0d`: the registry
  keeps the records, and timber reads none from a release.
- `a-published-version-stays-where-it-was-published@34e1ca977684`: the version
  stays in its registry, and the release holds its files.
- `timber-signs-only-what-its-own-party-observed@291a3616c2e9`: nothing is signed
  for this, and there is no new kind of claim.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `github-release-target`: `proof = true`, the file and when it is written, and
  an Action's release that a person published.
- `installation-apply`: an apply hands over every move of the channel, and hands
  a version that runs already to a target that keeps its moves.
- `proof-verification`: the check takes the reader's files and one signer in
  place of a policy file; the guide shows the check of a download.
- `command-line`: the arguments, the exits and the answer of `timber verify --proof`.
- `seam-contracts` and `seam-fakes`: the target's two operations on the moves of
  what it runs, and the fake target that keeps them.
- `adapter-definitions`: a code answers for them, and says what it did not do.

## Impact

- `crates/timber-seams`, `crates/timber-core` and `crates/timber-fakes`: a verified version carries its
  channel's moves, and a target says whether it keeps them.
- `crates/timber-command`: the `github_release` target and `timber verify`.
- `crates/timber-verify`: the comparison of the files with the proof, and a
  reader's one signer. The published cases get more.
- `site/`, `README.md` and the skill `setting-up-timber`.
- A host's own `[adapters.github_release]` declares the setting `proof`, and its
  run `release` asks GitHub for `isImmutable` too, as timber's own does.

## Out of scope

- The packslip, which a change of its own builds.
- `proof = true` for timber's own release. The job that applies it runs a
  released timber, which refuses a setting that it doesn't know, and the file
  makes public who signed. It is turned on once a release has this change.
- A release on a forge other than GitHub, which has no target yet.
