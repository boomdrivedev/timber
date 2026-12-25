# Design

## Context

See proposal.md for why. The code of the target,
`crates/timber-command/src/profiles/target/github_release/mod.rs`, already
uploads a list of `Attachment`s: a name, the path of its bytes and their
digest. `attach` compares each with the assets that the release holds, and
uploads those that it lacks in one run of `gh release upload --clobber`.
Today `apply` makes one attachment for each output that `files` names.

`gh` uploads a file under the file's own name, so a checksum file must lie
on disk as `<file>.sha256`. The adapter writes every file artifact of the
version into one folder, `applied.files`, whether `files` names it or not.

## Goals / Non-Goals

**Goals:**

- A checksum file is one more `Attachment`, so the comparison, the upload
  and the failures stay those of any asset.

**Non-Goals:**

- No change to the runs of `gh`, to the definition or to its settings.
- No one file of every checksum, such as `SHA256SUMS`: the claim names a
  file beside each.

## Decisions

1. **The line is made from the digest that apply compares by.**
   `Attachment::read` takes the `Digest` of the bytes in the file that `gh`
   then uploads. The line is `format!("{}  {}\n", digest.hex(), name)`. So
   the line and the asset name the same bytes, and no second read or hash
   can differ. Not taken: to run `shasum`, a program that a job's setup may
   lack. Not taken: the hash alone, which `shasum -a 256 -c` does not read.
   An asset's name holds only letters, digits, `.`, `-` and `_`, so
   `shasum` would escape none of it.
2. **The checksum files lie in a folder of their own.** apply makes a
   temporary folder, removed when it ends, and writes each
   `<file>.sha256` there. Not taken: `applied.files`, where an output of
   the version with that name, which `files` does not name, would be
   overwritten. A folder or a file that cannot be written is unreadable,
   naming the file and the reason, as `Attachment::read` answers.
   This happens before the first run of `gh`.
3. **The order is each file, then its checksum file**, in the order of
   `files`, in the one upload. A new release is a draft until both are
   there. Where an apply replaces assets of a published release and stops
   midway, the next apply finds each that differs by its digest.
4. **Two assets of one name are refused as the code reads its settings.**
   `GithubRelease::settings` is read first by current, apply and report,
   before any run. It answers unreadable naming the installation, `files`
   and both names. Not taken: a check in the adapter's one reader of
   tables, which knows no code's own names. desired reads the table
   through that reader alone, and still answers the head. Not taken: to
   upload the output's own bytes as the checksum file, since timber cannot
   say that they are the right line.
5. **No setting.** The claim gives every release its checksum files. A
   setting to leave them out would have no reader.
6. **A second apply still writes the release's text and title and marks
   it latest**, with the values that it holds already, as the spec has it
   today and as a move back needs. It uploads nothing, so the release
   holds what it held.

The rules are the accepted claims
`a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46` and
`a-github-release-is-made-only-for-its-versions-tag@f4c9879ba44a`. The
choices above are this change's own, and none is proposed to Boom.

## Risks / Trade-offs

- [A repository that already builds `<file>.sha256` as an output and names
  both in `files` is refused after it takes this version] → The words name
  both files, and the site says to take the second from `files`.
- [A release made before this change has no checksum file until its version
  is applied again] → `timber apply` of the installation adds them and
  uploads nothing else.
- [A person's file on the release named `<file>.sha256` is replaced] → The
  claim allows a replacement of an asset of that name, and the line is of
  the bytes beside it.
