# Design

## Context

- sluice signs a computer's run record as an SSH signature over the DSSE
  pre-authentication encoding, in the name `sluice-run`
  (`crates/sluice/src/signing/ssh.rs` at the revision timber pins). A
  pool's record is a Sigstore bundle, which has no signing name.
- `crates/timber-verify/src/profiles/signer/host_key.rs` refuses each SSH
  signature that is not in `timber-claim`.
- `tell_run` in `crates/timber-verify/src/told.rs` is the one telling of a
  claim. verify, a layout, a publish's files, a channel's required check and
  each check of a move ask it. It knows the kind that the envelope is judged
  as, and hands the signer seam the envelope and the signers alone.
- The export's check (`crates/timber-verify/src/export.rs`) asks the signer
  seam itself, of timber's own steps alone.
- A check of a new move reads `[acceptance]` at the judging revision, and
  each signer's entry at the landed head
  (`each-check-of-a-move-works-out-the-acceptance`).
- A publish carries the verdicts of an output's build in the provenance,
  whether or not each counts. The check of the move refuses.

## Goals / Non-Goals

**Goals:**

- One place decides which signing name an envelope is told in, and it is not
  the envelope.
- The proof runs through the real host key profile, sluice's real form of a
  record and the one check of a move.

**Non-Goals:**

- Holding a result to its repository. The merge queue's statement names none
  today. The guide says to list a computer's key only where you trust every
  repository that it signs for.
- Refusing a policy that asks a verdict and lists no signer for a
  provenance. Such a policy counts as today.
- A line in the answer of a follow that waits for a check. A wait is no
  refusal, and `timber promote` gives the line.

## Decisions

### 1. The caller says what the envelope is told as

The signer seam's `verify` takes a third argument, `SignedAs`: `Claim`, a
claim of timber's, or `Result`, a merge queue's result. `result_by` alone
gives `Result`: a landing's result and one carried in a provenance are told
by it. `tell` and `tell_run` give `Claim`, for every attached claim, and so
does the export's check.

Not taken: reading the name from the payload's predicate type. It is what
the claim says of itself, which never counts
(`a-claim-counts-only-through-a-signer-the-policy-names`). A timber
promotion placed in a provenance as a carried verdict would then be told in
timber's name and count as a result.

Not taken: trying both names. A key listed for both kinds would let a
signature for one stand for the other.

### 2. The host key profile holds both names, and tells one

`host_key.rs` keeps `NAMESPACE`, `timber-claim`, and gains `RESULT_NAMESPACE`,
`sluice-run`. `verify` reads and checks the signature in the name that
`SignedAs` picks. The refusal's words name the name it was made in and the
one asked. `sign` signs in `timber-claim` alone, so timber can sign no
result. A dev test holds the constant to sluice's own signed example
(`fixtures/run-with-files`), so a change of sluice's name fails here.

The key service's, the workflow identity's and the passkey's profiles take
the argument and ignore it: their signatures carry no name. Their claims are
kept apart by `kinds`, and a workflow's by its own file.

### 3. A result must count under both policies

`SignerEntries::judging(names)` answers the requirement's own entries where
the head is another revision, and none otherwise. `tell_carried`, in
`told.rs`, tells a carried result by the head's entry, or by the move's for
one that the move counted, and where `judging` gives entries, by those too. It
counts only where both count it through a signer of one id. Every check of a
move and `timber verify` call it, so they agree.

What a move names as counted picks between the entry at the head and the one
at the move's revision. The judging policy is asked in either case.

- Dropping or narrowing a signer at the head still stops each new move at
  once, as the accepted claim says.
- A landing that gives a listed signer a new key, or a listed key a new
  check, has none of its own results counted by it. Landings after it do.
- The two are compared by what they tell and not by their text, so a landing
  that writes the same identity another way stops nothing.
- An expired signer's result that a move counted keeps counting
  (`a-lapsed-signers-signature-is-made-and-expired`).
- A channel's own requirements are read at the head, where the two policies
  are one, so nothing changes for them.
- A version whose landing names no judging revision is judged by its own
  policy, as the accepted claim says
  (`the-policy-is-read-from-a-landed-revision`).

This adds to `each-check-of-a-move-works-out-the-acceptance` and departs from
none of it: the head's entry is still read and still decides. It covers
results alone, since a provenance is signed after the landing by the publisher
that the head lists.

### 4. Why a result does not count, and the line that would name it

`Uncounted` in `crates/timber-verify/src/told.rs` holds the name the landing
recorded the result under, the check, the revision of the policy that lacks
it, `because`, the fingerprints `made_with` and `listed_with`, and `lines`,
each a table's header and the line under it. One function, `uncounted`, works
it out from the bound signers, all the signers that the policy names at a
revision, and the requirement, if there is one:

| `because` | when | lines |
|---|---|---|
| `signing_name` | the signature is in timber's own name | none, and the words say in which name a result counts |
| `key` | the policy lists nobody of that name, and no entry lists what made it | `[signers.<name>]` with `ssh`, `kinds` and `checks` |
| `other_key` | the policy lists that name with another key | none, and the words give both fingerprints |
| `statement` | the signed statement does not say what is written around it | none |
| `kind` | the entry that lists its maker may claim no verdict | `kinds`, with `verdict` added |
| `check` | that entry lacks the check | `checks`, with the check added |
| `requirement` | the requirement does not name it | the requirement, with the signer added to `signers` |
| `replay` | an earlier pass, and no listed signer signed its replay | none |

The name is proved by nothing, so the words say "a result recorded under the
name studio" and never that studio signed it. A key is given with its
fingerprint and "compare it on that computer first", and never where the
policy lists a key for that name: the line would take a real key's place.

Where the requirement does not name the signer either, its line is given
beside the first. The policy asked is the one the requirement was read at.
Where that one would count the result, the head's is asked; a head that
lists no such signer keeps today's `Unlisted` answer.

An example, for a check built on a computer whose key is not listed:

```text
the artifact sha256:9f2c… of 1.4.0 lacks verdict of cli:dist-aarch64-darwin:
a result recorded under the name studio does not count: the policy at 4f2a9c1
lists no key that made it. It was made with SHA256:pV3m…: compare it on that
computer first. To name it, write under [signers.studio]:
ssh = "ssh-ed25519 AAAA…", kinds = ["verdict"],
checks = ["cli:dist-aarch64-darwin"]; and under [acceptance]:
{ kind = "verdict", check = "cli:dist-aarch64-darwin", signers = ["forge", "studio"] }.
It counts for the landings after the one that writes it.
```

The key's public half is in the SSH signature. The signer seam gains
`listing_of(envelope, SignedAs)`, which answers the listing that would name
the key of a signature that is good in that name, and `fingerprint_of(listing)`,
both none by default. The host key's profile answers both. The workflow
identity's gives the identity of a run on a branch as its listing, and the words
say to read that workflow first. A signature
that does not verify gives no line, so a forged record never proposes a key.

The names and checks come from a ref and a record, so they are written as
TOML keys and strings are, quoted and escaped.

### 5. Where the words go

- `WhyWanting` gains `Uncounted(Uncounted)`, after an expired signer and
  before `Unlisted` and `Missing`. `wanting_words` says it.
- `Checks`, `Count::ChecksWanting` and `Lacks::Checks` carry the
  `Uncounted` of each missing check. `Lacks::refused` puts them in the
  refusal's `said`, and `Why::ChecksWanting` keeps its shape, since a
  refusal is recorded.
- A publish refused `Why::NotInStore` puts them in `said` where a pass of
  that build names files and does not count.
- A publish that no pass of an output's task counts for is refused
  `Why::Said`, with the output, the task, the judging revision and the words
  of each pass. A refusal is recorded, so its shape gains no new kind.
- Every refusal over a wanting claim names the version, beside its artifact.

`uncounted` runs on a refusal's path alone, so an answer that counts asks
nothing more. Where the policy answers absent for the revision, the answer is
`Missing`, as today.

### 6. What happened is read from the signed statement alone

`timber_verify::run` is the one reader of the merge queue's signed statement.
`Run::ran(check, build)` says whether the check ran on that build and passed,
and `Run::replayed(check, build)` whether it was replayed. The landing's
reader, a publish, a required check, a move, a layout and `verify` all ask it
through `result_by`. The check, the build and the outcome that a verdict or a
provenance writes beside the statement decide nothing. Where one differs, the
result does not count.

A pass's commit and repository are not compared: a replay is of another commit
by its nature, and the statement names no repository.

### 7. The key belongs to this version

- Where records are read, by a publish and a required check, the landing
  answers those of the tested commit. A pass of another commit is answered
  with the replays that brought it, `Verdict.replays`, and `result_by` asks
  that a signer whom the policy lets claim a verdict of the check signed one,
  with the same check, key and system
  (`a-replay-counts-only-through-a-trusted-pass-for-its-key`). The system is
  compared between the two statements, never with the artifact. The replay's
  signer is asked of every signer that the policy lists, whomever the check
  names, by the policy that tells the pass itself.
- Where a provenance carries the result, in a move, an apply, a layout and
  `verify`, `Carrier` asks that the provenance is about the artifact and the
  version's revision, and that a signer who may vouch for it made it (9). The
  publish that made it carries no replay: `Listed::carried` leaves out each
  pass of another commit that stands by no replay of a signer listed at the
  judging revision, so every pass that it carries is the landing's own or
  stands for it. Every other verdict is carried, counted or not. A policy that
  lists no signer of results lists none that signed a replay, so there too no
  pass of another commit is carried, though a publish may take its build (8). A
  signer that the landing itself lists signs no replay that brings one.
- One key under two names counts by any entry that may claim the check.

Not taken: carrying the replays in the provenance for each reader to ask. A
reader passes over a member it does not know
(`a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know`), so an
older timber would count the pass, and a member that changes a decision takes a
new version of the claim's type. The cost is that a move's refusal says that the
check is lacking, and not that an earlier pass was left out.

Not taken: asking the provenance's signer only for the checks that make an
output. A test's verdict is carried in the same way and is worth as much.

### 8. A publish takes the build of a pass that counts

`Listed::first_counted` answers the first pass of an output's task that counts
by the judging revision's policy, and its build is the one published. Where the
policy lists no signer of results, or there is none, the first pass is taken.

Not taken: publishing by an uncounted pass and leaving the refusal to the
move. The version's name would then be spent on a build that no channel takes.

A pass of another check on that build chooses nothing. `find` takes the files
of the output's own task alone. A build is one task's, so where two outputs'
tasks give one build other files, the publish refuses.

A pass that counts and names no file leaves the build's own name to say where
the bytes are, as before. No record that sluice has signed for a repository of
the family names a file as of 2026-12-26, so a refusal there would stop each
release. It can be added once sluice's records name them.

### 9. A provenance vouches, and every claim counts, by what is signed

- Only a signer that `[acceptance]`'s own provenance requirement names, read at
  the judging revision, vouches for a result (`SignerEntries::vouchers`), so a
  landing adds nobody. It is told by its entry at the head, or at the revision
  of the move that counted the claim, since a provenance is made after the
  landing by the workflow file that the landing brought. Not taken: asking both
  policies' entries, as for a result. A landing that renames its publishing
  workflow would have a version that no channel takes. Where `[acceptance]`
  requires no provenance, each signer that the policy lists for one vouches.
- `tell_run` counts a claim only on the digest that its statement names, so
  every check of an attached claim asks it.
- The policy that a move names is of its version's landing or later on the
  first-parent line (`check::policy_of_move`), so an entry that a move is told by
  is never one from before the version. A move is made at the head of its day,
  so no rightful move is lost.
- A follower with no copy of the repository has no judging revision or line to
  read. `a-follower-judges-a-version-by-the-policy-that-judged-it` is its piece.

### 10. A record that cannot be read is never answered as none

The landing answers each such record of the revision's own beside the verdicts,
with the name of its ref (`Verdicts.unread`). It could be a failure, so it stops
a publish and a sync where the policy lists that name for results, and leaves a
required check unreadable where the check names it. Any other stops nothing. For a
replay only a pass of another commit is sought, so a record there is passed over.
The ref proves no maker, and is used here only to refuse.

The landing keeps each one (`Landing::passed_over`), and `main` prints it on
standard error after the command's answer. Not taken: carrying them in each
command's answer, which would change every answer's form for a line that no
reader acts on.

### 11. No claim is proposed to Boom

`a-claim-counts-only-through-a-signer-the-policy-names` holds the rule, and
the signing names are how one profile keeps it, so they stay in the specs.

## Risks / Trade-offs

- [A landing that rotates a computer's key has a version that no channel
  takes, since the old key's result fails the head and the new key's fails
  the judging policy] → it is so today for the old key. List the new key as
  a signer of its own first, and drop the old one in a later landing. The
  guide says so.
- [A policy that lists a signer of results, and none for an output's own task,
  publishes no more] → the refusal names the task and gives the line to write.
  A repository that lacks one needs two landings: the one that lists the
  signer, and the next, which is released.
- [A policy that lists a publisher which `[acceptance]` does not name has its
  results vouched for by nobody] → the refusal names those that may, and the
  revision. Name it in the requirement, which counts for later landings.
- [Whoever may write a listed signer's ref can stop a publish with a broken
  file] → they can record a failure there as well, and the refusal names it.
- [A changed seam signature touches every test signer] → the compiler names
  each one, and one task changes them all with no change of behaviour.
- [Tests that sign a verdict in timber's name now fail] → they are wrong
  about sluice's form; the task that moves the telling signs them in
  sluice's name.
- [A follower with an older timber refuses a version whose result a computer
  signed] → it says that no signer made it. It takes the version once it
  updates.

## Migration Plan

No file or store changes form. A policy that lists no `ssh` signer for
results publishes as before. A version whose provenance no listed signer made
is refused by its results. To go back, release the
version before.
