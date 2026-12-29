# Design

## Context

The core gathers a version's proof before each apply
(`crates/timber-core/src/proof.rs`) and hands it to the target on the
`Verified` version. The adapter already stops an apply whose proof cannot be
read, before it runs its code
(`crates/timber-command/src/profiles/target/adapter/proof.rs`). The
`github_release` code uploads its assets by digest and passes over the ones that
the release holds. So the file exists where the release is made. Three things
are missing: the upload, moves that do not depend on what ran before, and a
check that takes the downloaded file.

The proof's form is the corrected one, with `manifests`, by which `timber verify`
gives each file's own SHA-256 (`Checked::files`). The names below are of that
form.

## Goals / Non-Goals

**Goals:**

- One form of the proof, one reader of it, and no second writer.
- The same bytes for the same move, whoever applies it.

**Non-Goals:**

- A new judgment of a move. The check of a move stays the one that an apply uses.
- A default for whom a reader trusts.

## Decisions

### 1. One file for the release, `timber-proof.json`

A version's index names all of its files, so one proof covers every program of
the release. The name says whose form it is and cannot meet an output's by
chance; a table that names it in `files` is refused.

- Not taken: a proof beside each file. Each would hold the same index and moves.
- Not taken: `proof.json`, the name in `TIMBER_PROOF`'s folder. Other tools of a
  project can well have a file of that name.
- Not taken: a checksum file of the proof. The proof's records are signed, and a
  checksum beside it adds nothing.
- Not taken: a setting that turns it on. A release whose files lie there without
  their records is the fault that the change ends.

### 2. The release's proof holds the channel's whole chain

The proof that an apply hands over begins at the version that runs. For a
release that start is wrong in two ways. The first apply and a second one would
write different bytes, so the second would upload again. And `timber verify`
refuses a proof of one move that names a move before it, which is what an apply
over the same version gives. A reader of a release has also last taken any
version at all, and `--from` needs that move in the file.

So the core puts the judged chain, which it holds already, on `Verified` beside
the proof, as `moves`, and the `github_release` code writes
`Proof::new(indexes, manifests, claims, moves)` with the carried proof's other
members. `TIMBER_PROOF` stays as it is.

- Not taken: the whole chain for every target. It changes what a deploy tool is
  told of the version that runs.
- Not taken: the last two moves. A reader who skipped a version would be refused
  with `--from`.

The file's size grows by one move for each version. A move is an envelope with
its certificate, about 10 KB as an estimate, so 100 moves make about 1 MB.

The bytes are `canonical` JSON, as `TIMBER_PROOF`'s are. A record that was added
beside the version since gives other bytes, and the apply replaces the asset, as
it replaces any of its assets with other bytes.

### 3. The order of the upload

The proof goes in the same `gh release upload --clobber` as the files, while the
release is a draft. So the latest release never lacks it, and an apply that
stopped finds what the draft lacks by digest and state and goes on. No step is
new, and no run is added to the definition: a host's own `[adapters.github_release]`
works unchanged.

### 4. `--file`, compared by name and by bytes

`timber verify --proof` takes `--file <path>` any number of times. The command
reads each file and computes its SHA-256; `timber-verify` compares names and
digests, with no file read there
(`timbers-verify-crate-takes-no-git-sqlite-runtime-network-or-cloud-sdk`), and
answers in `Checked::given`. A file is looked up by its own name, the last part
of the path. The bytes alone would pass one system's program under another's
name, which the installer then takes for what the name says.

A file's answer is `matches` or `refused`, and never `counts`: that word is for
records and moves, and a file can match a proof that does not count. `holds` and
the exit take both.

- Not taken: file names after the command with no flag. `verify` takes a version
  there.
- Not taken: every file of the folder. A download of one program would then need
  a word for each file that is not there.

### 5. The reader gives the policy, and the guide gives it to copy

The rule asks for a root that is given
(`a-bundle-is-verified-under-a-given-root-with-no-service@e2b1e1c9e6aa`). So
`--policy-file` stays required. A policy among the release's assets would be
given by whoever gave the program. A project's README or site gives the few
lines, a place that a changed release does not change:

```toml
[[component]]
name = "shop"
outputs = ["shop-x86_64-linux.tar.gz"]
paths = ["**"]
prefix = "v"

[signers.publish]
workflow = "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[acceptance]
require = [{ kind = "provenance", signers = ["publish"] }]
```

- Not taken: a trust of `.github/workflows/timber.yml` of the named repository
  where no policy is given. timber would then choose whom the reader trusts.

### 6. The claim that lists a release's assets

`a-github-release-is-made-only-for-its-versions-tag@f4c9879ba44a` breaks on an
asset of any other name. Its proposed version adds `timber-proof.json`, and says
the same in the decision on the target. Nothing in this change's code is right
before a person accepts them, so task 1.1 asks for that first.

## Risks / Trade-offs

- [The records of a private registry become public with a public release, and a
  taken copy cannot be called back] → The guide says so where it shows the
  release, and the commit that adds the asset says it for the version's notes.
- [A version by a computer's key, or a move by a person, gives `not checked`] →
  The answer names the reason, each file is told apart, and the guide says which
  projects get a yes.
- [A repository with immutable releases takes no asset once a release is
  published, so an apply after a new record fails in GitHub's words] → The
  release stays as it was, with the proof that it was published with.
- [Main's specs of the proof change before this is built] → The deltas here add
  requirements to `proof-verification` and change none of it, so they apply to
  either text.

## Migration Plan

Nothing is moved. The release of the version that a channel holds takes the
proof at its next apply. Releases of earlier versions stay without one.
