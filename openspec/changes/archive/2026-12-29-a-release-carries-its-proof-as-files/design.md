# Design

## Context

The core gathers a version's proof before each apply
(`crates/timber-core/src/proof.rs`) and hands it to the target on the
`Verified` version. The adapter stops an apply whose proof cannot be read before
it runs its code (`crates/timber-command/src/profiles/target/adapter/proof.rs`).
The `github_release` code uploads its assets by digest and passes over the ones
that the release holds. So the file exists where the release is made.

## Goals / Non-Goals

**Goals:**

- One form of the proof, one reader of it, and no second writer.
- The same bytes for the same move and the same listed records, whoever applies it.
- The release's proof ends with the channel's last move, or the apply says so.

**Non-Goals:**

- A new judgment of a move. The check of a move stays the one that an apply uses.
- A default for whom a reader trusts.

## Decisions

### 1. `proof = true`, one file, `timber-proof.json`

`proof` is a boolean of the table, false where it isn't given, read at the
landed head as `draft` is. A version's index names all of its files, so one
proof covers every program of the release. A table with `proof = true` and no
`files` gets the proof too. A table that names `timber-proof.json` in `files` is
refused, whatever `proof` says.

- Not taken: a proof beside each file. Each would hold the same index and moves.
- Not taken: `proof.json`, the name in `TIMBER_PROOF`'s folder. Other tools of a
  project can well have a file of that name.
- Not taken: a checksum file of the proof. Its records are signed.

### 2. The release's proof holds every move of the channel

The proof that an apply hands over begins at the version that runs, so a first
apply and a second one would write different bytes. A reader of a release has
last taken any version at all, and `--from` needs that move in the file.

So the core puts the judged chain, which it holds already, on `Verified` beside
the proof, as `moves`, and the code writes the carried proof with these moves in
place of its own. They begin at the first move under the repository's present
address, as every proof does, since a reader refuses a move of an earlier one.
`TIMBER_PROOF` stays as it is.

- Not taken: the whole chain for every target. It changes what a deploy tool is
  told of the version that runs.

Of the proof's claims the code takes a list of kinds: a build record, with the
results that it carries, a second build's result, and a test's result that names no
installation. These are what the decision and the guide list, and what a reader's
policy can ask of the file. A kind that is not on the list is not in the file, so a
new kind of claim is published only once somebody adds it here and in the guide. No
report is among them: it names an installation and its credentials, the check asks
the file for none, and each apply signs one after it wrote the file. A move of
another channel is not among them either.

- Not taken: a list of the kinds to leave out. A new kind would then be published by
  itself.

The file grows by one move for each version, an envelope with its certificate.
The bytes are `canonical` JSON, as `TIMBER_PROOF`'s are.

### 3. The order of the upload

The proof goes in the same `gh release upload --clobber` as the files, while the
release is a draft. So the latest release never lacks it, and an apply that
stopped finds what the draft lacks and goes on.

### 4. A version that runs already

Where `current` answers the head, the core asks no apply. A release whose table
turned `proof = true` on, or whose channel moved and came back with no apply
between, would then keep no proof or an old one in silence, which the rule on the
release forbids. So the seam gets two methods, each with a default:

- `keeps_moves(installation)`: whether the target keeps the version's moves
  beside what it runs. No, by default.
- `keep_moves(installation, version, given)`: these moves brought up to date. It
  puts no version live.

The core gathers the proof for a version that runs already only where the target
says yes. `github_release` says yes for `proof = true`, reads the release, and
uploads the one file where it lacks these bytes. It writes no text, title or
mark. Where that fails, its answer stands in the report's place: the apply ends
as unread, signs no report, and tells no tool that a deploy failed, since none
started.

- Not taken: `current` unread where the release lacks its proof. The version runs,
  and an immutable release would be applied again without end.
- Not taken: the whole apply again. It would write the text of an Action's draft
  over a person's edits at each landing.

### 5. An immutable release

`gh release view --json isImmutable` says it. The code then uploads no proof,
goes on, and gives one line, which `timber apply` prints under what runs and
holds as `note` in its JSON: the release's proof ends before the channel's last
move or lacks a newer record, or it has none. The words name both reasons for
old bytes, since the code compares digests and downloads nothing. A file of the
table that the release lacks is uploaded as before, and GitHub's refusal is the
answer. A way back still marks an immutable release latest, which GitHub allows.

The code answers the line from its apply, and the adapter adds it to the report
of the same version that follows.

### 6. An Action's release that a person published

With `draft = true`, a release that is no draft any more gets no file but the
proof, and no title or text. `v<major>` is set as before.

### 7. `--file`, compared by name and by bytes

`timber verify --proof` takes `--file <path>` any number of times. The command
reads each file and computes its SHA-256; `timber-verify` compares names and
digests, with no file read there
(`timbers-verify-crate-takes-no-git-sqlite-runtime-network-or-cloud-sdk`), and
answers in `Checked::given`. A file is looked up by the last part of its path.
The bytes alone would pass one system's program under another's name.

A file's answer is `matches` or `refused`, and never `counts`: that word is for
records and moves. `holds` and the exit take both. So where `--file` is given,
`last.answer` can be `counts` and the exit 1, and a program reads `holds`.

- Not taken: every file of the folder. A download of one program would then need
  a word for each file that is not there.

### 8. `--signer`

`--signer` takes a workflow's identity, `https://…@refs/heads/…`, as the
certificate has it, or the path of a public key's file: a P-256 key in PEM, or an
SSH key in one line, as a `.pub` file holds it. The command makes of it the
policy that lists this one signer for build records and moves, and asks for a
build record by it. It goes through the policy's one reader, so nothing is judged
apart. The channel that the reader names is one that each publish moves, so a
person's move by another key is refused, and so is one that a channel made once a
version of another met its requirements: who follows such a channel writes a policy
file. Where the signer given made a person's move, whether its key is a person's is
`not checked`, as under a policy file. A key given so vouches for no landing. Results of checks are not asked for;
who wants them writes a policy file.

With neither a policy file nor a signer, the command reads the proof, checks
nothing, tells on standard error who signed each kind of record as the records
name it, and exits 2, as for any argument that is lacking.

- Not taken: a trust of `.github/workflows/timber.yml` of the named repository.
  timber would then choose whom the reader trusts.

### 9. The published cases

The cases of a proof get the release's: its file after a way back, each form of
`--signer`, and downloaded files, right and changed. The separate reader in
`crates/timber-verify/tests/verify/proofs/mod.rs`, made from the guide's words,
reads each. A test of the target hands it the records of the kept case, and holds
the asset that it uploads to the case's bytes. So that reader judges the very
file that a release carries.

## Risks / Trade-offs

- [A copy of the proof can't be called back] → It is off by default, the guide
  lists what it makes public, and the file holds the listed kinds of record alone.
- [GitHub replaces an asset by removing the old one first, so a release has no proof
  for a few seconds of a later apply] → The guide says so.
- [An immutable release keeps the file that it was published with, so a reader
  who took a later move is refused after a way back] → The apply says so, and the
  guide does.
- [A host's own definition of `github_release` lacks the setting] → It is refused
  naming `proof`, as for any setting that the code reads.
- [Each apply of a release with `proof = true` reads the version's records, though
  nothing changed] → Only such tables pay it.

## Migration Plan

Nothing is moved. A release takes the proof at the next apply after its table
says `proof = true`. Releases of versions that a channel left stay without one.
