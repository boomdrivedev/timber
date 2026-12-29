# Proposal

## Why

A version's proof lies in the registry that the version was published to, and
that registry can be private. The GitHub release of the version holds its files
and their checksums and nothing that says who built them, so nobody outside can
check a program that they download. A checksum beside a file says only that the
two came together: whoever replaces the file replaces it too.

## What Changes

- Each GitHub release that carries files carries one more, `timber-proof.json`:
  the version's proof, in the one form that `timber verify --proof` reads
  (`timber-proof/1`). There is no setting for it. It holds for every project
  whose policy has a GitHub release, and for a release that a person applies
  from their own computer as for one that a job makes.
- The next apply of a release that lacks the file adds it, and an apply that
  stopped half way goes on.
- `timber verify --proof` takes the files that a person downloaded, each by
  `--file`. It compares each one's SHA-256 with the one that the proof gives,
  and a refusal names the file and says why.
- The guide and the README show the whole check of a download.
- What people see: a public repository's releases then show the signed records
  of each version, with the names of the signers in them. The guide says so.

```sh
gh release download v1.2.0 --repo acme/shop
timber verify --proof timber-proof.json --file shop-x86_64-linux.tar.gz \
  --policy-file shop-policy.toml --policy channel:stable \
  --repository https://github.com/acme/shop --component shop
```

## New names

| Name | Where | What it is |
|---|---|---|
| `timber-proof.json` | the assets of a GitHub release | the version's proof |
| `--file` | `timber verify --proof` | a file that the reader has, any number of times |
| `given` | the JSON answer of `timber verify --proof` | each such file, with `matches` or `refused` and why |

## What a reader needs, and what the files alone can show

The reader gives the root that they trust, as
`a-bundle-is-verified-under-a-given-root-with-no-service@e2b1e1c9e6aa` asks: a
policy file of a few lines that names the project's workflow, which the guide
gives to copy. The release holds no policy, since whoever replaced a program
would replace the policy beside it. Nothing else is needed: no account, no
registry, no checkout and no network but what fetched the files.

The check answers yes, exit 0, where a workflow signed the build records and
the last move, and the reader's policy asks for no more than the files show. It
answers `not checked`, exit 1, with the reason, where a project publishes from a
computer with a listed key, or where a person signed the last move: no file
shows that what a key signed landed, or that a key is a person's
(`proof-verification`, "What no file can show is not checked and never
counts"). Such a release carries its proof all the same, and each file's own
line still says whether its bytes are the ones of the proof.

## The packslip beside it

`a-github-release-carries-a-packslip-that-the-publish-signed@947e314dcde0` gives
a release another file, which nothing builds yet. The two lie side by side in
one release:

| | `timber-proof.json` | `packslip.sigstore.json` |
|---|---|---|
| for | `timber verify` | mise and other installers |
| holds | the version's signed records as their signers made them | one new signed list of the archives, their systems and programs |
| signed | by nobody: its records carry their own signatures | by the publish, in the repository's GitHub job alone |
| made | by the apply, wherever it runs | by the publish, as an artifact of the version |
| in a release that a person makes | always | only where the publish made one |

Neither names, reads or needs the other, and their names differ. A packslip is
an artifact of the version, so its build record comes into `claims`, and its
manifest into `manifests`, as those of the version's notes do. So the packslip
comes in later with no change to the proof's form, its name or this check.

## The rules this rests on

- `a-github-release-is-made-only-for-its-versions-tag@f4c9879ba44a` lists the
  names that an asset may have, and `timber-proof.json` is not among them. This
  change departs from that list by the one name. The version `109095d27328` of
  the claim, which adds the name, is proposed. So is the version `8008758837cd` of
  `a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46`, whose
  text lists the assets too. The build starts once a person accepted both.
- `an-attestation-is-kept-only-beside-its-digest@8f1d60976e0d`: the records lie
  beside the files that they are about, and stay in the registry too. A release
  whose files lie there without them is the fault that this change ends.
- `a-published-version-stays-where-it-was-published@34e1ca977684` and the term
  `github-release@a9ae98176f79`: the version stays in its registry, and the
  release holds its files.
- `every-claim-takes-the-catalogued-kind-for-what-it-says@ef63e524ead4` and
  `timber-signs-only-what-its-own-party-observed@291a3616c2e9`: no new kind of
  claim, and nothing is signed for this.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `github-release-target`: a release that carries files carries the version's
  proof, with every move of its channel; its name is refused in `files`.
- `proof-verification`: the check takes the reader's files, and each refusal
  names the file; the guide shows the check of a download.

## Impact

- `crates/timber-seams` and `crates/timber-core`: a verified version carries its
  channel's moves from the first.
- `crates/timber-command`: the `github_release` target and `timber verify`.
- `crates/timber-verify`: the comparison of the files with the proof.
- `site/` and `README.md`: the check of a download.
- It builds on the proof's form with `manifests`, which gives each file's own
  SHA-256 (commit 9a100edbc6). The build starts once that form is in the bolt.

## Out of scope

- The packslip, which its own accepted decision holds and a change of its own
  builds.
- A yes from files alone for a version that a computer's key published or that a
  person's key moved. It waits on a way to show a landing, or a person's key, in
  a file, which would be a rule of its own.
- A release on a forge other than GitHub, which has no target yet.
