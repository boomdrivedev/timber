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
- A publish carries every verdict of an output's build in the provenance,
  whether or not it counts. The check of the move refuses.

## Goals / Non-Goals

**Goals:**

- One place decides which signing name an envelope is told in, and it is not
  the envelope.
- The proof runs through the real host key profile, sluice's real form of a
  record and the one check of a move.

**Non-Goals:**

- Holding a carried verdict's check to the name that the signed statement
  inside gives. The provenance's signer says it, as today.
- A line in the answer of a follow that waits for a check. A wait is no
  refusal, and `timber promote` gives the line.

## Decisions

### 1. The caller says what the envelope is told as

The signer seam's `verify` takes a third argument, `SignedAs`: `Claim`, a
claim of timber's, or `Result`, a merge queue's result. `tell_run` gives
`Result` where it is asked of a verdict together with its check, which is
how a landing's result and a verdict carried in a provenance are told, and
`Claim` for everything else. The export's check gives `Claim`.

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

`SignerEntries` gains `judging(names, envelope)`: the requirement's own
entries, where the head is another revision and no move counted the envelope,
and none otherwise. A function `tell_result` beside `tell` tells a result by
the head's entry, as today, and where `judging` gives entries, by those too.
It counts only where both count it through a signer of one id. The check of
a move and `timber verify` both call it, so they agree.

Under it, one function, `result_by`, answers who may sign a result and in
which signing name, from the listed signers, the check and the envelope.
Every reader of a result asks it: a move, a required check, a publish, a
layout and `verify`. The caller hands in the signers of the revision it
judges by, and the function reads no policy, so a release that takes the
results that its landing names can ask it too.

- Dropping or narrowing a signer at the head still stops each new move at
  once, as the accepted claim says.
- A landing that gives a listed signer a new key, or a listed key a new
  check, has none of its own results counted by it. Landings after it do.
- The two are compared by what they tell and not by their text, so a landing
  that writes the same identity another way stops nothing.
- A result that a move counted keeps counting by that move's entry.
- A channel's own requirements are read at the head, where the two policies
  are one, so nothing changes for them.

This adds to `each-check-of-a-move-works-out-the-acceptance` and departs from
none of it: the head's entry is still read and still decides. It covers
results alone, since the brief is of results, and a provenance is signed
after the landing by the publisher that the head lists.

### 4. Why a result does not count, and the line that would name it

A new `Uncounted` in `crates/timber-verify/src/told.rs` holds the signer
under whose name the landing recorded the result, the check, the revision of
the policy that lacks it, `because`, and `lines`, each a table's header and
the line under it. One function, `uncounted`, works it out from the bound
signers, all the signers that the policy names at a revision, and the
requirement, if there is one:

| `because` | when | lines |
|---|---|---|
| `signing_name` | the signature is in timber's own name | none, and the words say in which name a result counts |
| `key` | no entry lists what made it | `[signers.<name>]` with `ssh`, `kinds` and `checks`, or `ssh` alone where the table is there with another key |
| `kind` | its entry may claim no verdict | `kinds`, with `verdict` added |
| `check` | its entry lacks the check | `checks`, with the check added |
| `requirement` | the requirement does not name it | the requirement, with the signer added to `signers` |

Where the requirement does not name the signer either, its line is given
beside the first. The policy asked is the one the requirement was read at.
Where that one would count the result, the head's is asked; a head that
lists no such signer keeps today's `Unlisted` answer.

An example, for a check built on a computer whose key is not listed:

```text
the artifact sha256:9f2c… lacks verdict of cli:dist-aarch64-darwin: the
result by studio does not count: the policy at 4f2a9c1 lists no key that
made it. To name it, write under [signers.studio]:
ssh = "ssh-ed25519 AAAA…", kinds = ["verdict"],
checks = ["cli:dist-aarch64-darwin"]; and under [acceptance]:
{ kind = "verdict", check = "cli:dist-aarch64-darwin", signers = ["forge", "studio"] }.
It counts for the landings after the one that writes it.
```

The key's public half is in the SSH signature. The signer seam gains
`listing_of(envelope, SignedAs)`, which answers the listing that would name
the key of a signature that is good in that name, and none by default. The
host key's profile alone answers one. A signature that does not verify gives
no line, so a forged record never proposes a key.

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

`uncounted` runs on a refusal's path alone, so an answer that counts asks
nothing more. Where the policy answers absent for the revision, the answer is
`Missing`, as today.

### 6. No claim is proposed to Boom

`a-claim-counts-only-through-a-signer-the-policy-names` holds the rule, and
the signing names are how one profile keeps it, so they stay in the specs.

## Risks / Trade-offs

- [A landing that rotates a computer's key has a version that no channel
  takes, since the old key's result fails the head and the new key's fails
  the judging policy] → it is so today for the old key. List the new key as
  a signer of its own first, and drop the old one in a later landing. The
  guide says so.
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
results answers as before, but for decision 3. To go back, release the
version before.
