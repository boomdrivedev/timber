# Design

## Context

Two functions of `crates/timber-verify/src/check.rs` hold what stops a
computer today. `ran` refuses a `ci` move whose signature names no run, and
`unbuilt`, under `build_record`, refuses a provenance that names none. Every
surface reaches them: an apply and a follower through `check::head`,
`timber follow` and a recorded move through `timber-core`'s `promotion.rs`,
verify and status through `counted::move_counts`, and a layout through
`render::judge`. Who may sign is asked before, in `check::signed`, through the
promoters that the channel's policy names.

That the policy counts a computer's signed check result is there already. The
landing commit's `Sluice-Signed-Result` trailer is read nowhere.

The rules that bind this change, in Boom:

- `a-channels-policy-says-which-executors-it-trusts@776dbcef422a`
- `a-policys-move-counts-only-for-a-version-that-landed-on-its-branch@fe8a6b73b460`
- `a-layout-counts-a-move-on-the-branch-its-sync-runs-for@e0e58a7fcc29`
- `a-machine-that-the-policy-names-vouches-for-the-publishers-ledger@1d71ecc3cab2`
- `timbers-claims-move-to-the-catalogued-kinds@97eec1b4b961`
- `a-channel-move-is-signed-by-whoever-makes-it@b5fb78dd77cf`
- `offering-is-never-trusting@21dac087abd3`
- `only-the-gate-accepts-or-promotes@75f8b849953e`
- `each-apply-checks-the-whole-move-it-runs@9a2226cdd430`
- `a-moves-kind-names-the-list-its-signer-counts-through@df300824ca72`
- `a-promotion-is-asked-only-through-the-gate@5bd0b8c12f74`
- `a-signers-name-names-one-key-and-never-moves@5a406da09a24`
- `a-hosts-identity-is-a-key-pair-made-on-the-host@aaea7d8eb019`: this change
  makes no key and sends none. It uses the signing key that the host's
  `[signing]` names already.

## Goals / Non-Goals

**Goals:**

- One path judges every executor. What differs is only how each proves itself.
- A mistake in a signer profile refuses a move and never counts one.
- A site can go live by `timber publish`, `timber follow` and `timber apply` on
  one computer, with no forge.

**Non-Goals:**

- To prove that an artifact's bytes were packed from the file that its
  provenance names. No check of a move reads an artifact's bytes.

## Decisions

### 1. The signer seam says whether a listing names a key

`Signer::lists_a_key(&self, listing: &NamedSigner) -> bool` answers `false` by
default. The host key and the key service, in both their halves, answer it as
they answer `reads`, and never for a listing under a root.
A small function of `check.rs`, `by_key(bound, listings, signer)`, finds the
signer's listing and asks the bound profiles.

The other way is to read a signature with no run as a key's. A workflow's
certificate that names no revision gives no run either, so that way counts a
workflow's move from no known branch. The default `false` keeps it refused.

### 2. `ran` and `unbuilt` take a key's signature with no run

`check::ran` is given the bound signers and the listings that the move was told
through. A `ci` move by a signer that `by_key` finds counts with no run; one by
a workflow counts by its run's branch as now; anything else is
`Why::MoveRun`, in the words of now. In `unbuilt`, a provenance of the
version's revision by a promoter listed by a key is a build record; a
workflow's is asked for its branch and revision as now. A member is no
promoter, and one that signs a `ci` move is refused as now.

Both ask it only of a check that reads the landing (decision 7). An apply's
revision is landed before either is asked: `check::Gathered`
reads it through `Landed::check`, which this change does not touch.

### 3. The refusal's words follow the promoters

`Unbuilt::NoProvenance` keeps its words, and is answered where no promoter is
listed by a key. `Unbuilt::NoPromotersProvenance` is answered where one is.
`Why::BuildRecord` writes "has no build record made in a run on `<branch>` at
`<revision>`" for the variants of now, and "has no build record of
`<revision>`, which landed on `<branch>`" for the new ones. So a policy that
names no key reads as it did, and one that names a key is told nothing untrue.

`ci` stays the recorded name of the policy's kind of move, since signed
claims hold it. It names the kind and no machine.

### 4. The landing seam names the commit's signed results

`IsLanded` and `Landed` gain `results: Vec<NamedResult>`, each a check, a
system and a digest. The sluice landing reads them in `commit.rs` beside
`Sluice-Judged-At`, with git's trailer rules: `<check>@<system>` is cut at its
last `@`. `none`, `later-entry` and no trailer give none, and a value of any
other form is unreadable. The plain branch's landing gives none.

The digest is of the whole signed result as sluice wrote it. `dsse::write`
gives those bytes back from the seams' envelope, so it moves from the sluice
landing to `timber-verify`'s `run` module as `run::written`, beside
`run::digest`, and a check reads the digest from the envelope that a provenance
carries. The envelope's own `digest()` is of timber's form of it, with the
name it was found under, and is not that digest.

### 5. A provenance says what its file came from

`Provenance` gains `made_by: Option<MadeBy>`: the check, and, where the commit
names a result for it, the digest of the result and of the file. It is written
only where the commit names any result. Both layouts read it: timber's own, and SLSA's under
`internalParameters`.

A publish filters an output's passes to those that the commit names for its
check, then asks of them what it asks now. It takes `find`'s digest as the
file. Verdicts carry the result whole already.

### 6. A build record is held to the named result

`Found` and `Judging` carry the landing's results, `None` where the check has
no landing to read, and the landing's own where a layout read it. In `unbuilt`, a provenance that counts by its maker is then
held to them:

| the commit's results | the provenance | answer |
|---|---|---|
| unknown, or none named | names no result | counts |
| some named | is of the notes | counts |
| some named | names no check | refused |
| some named, none for its check | names that check | counts |
| some for its check | names one of them, carries it, and its file is one that the result pushed for the build | counts |
| some for its check | anything else | refused, naming the check, the digests named and what the provenance names |
| unknown | names a result | carries it, and the file is one of its files, or refused |
| unknown | is by a key | refused, since the landing cannot be read (decision 7) |

The test is one for every promoter, a workflow's build too, as the rule says.
It adds nothing for a landing that names no result, which is each landing
before sluice writes the trailer.

### 7. A key counts only where the check reads the landing

A workflow's certificate proves the branch of its run. A computer's key proves
no branch, so its signature says nothing that a check can hold a landing to. A
key's move and a key's provenance therefore count only where the check reads
the landing of the version's revision from history that it holds:

| the check | reads the landing from | a key's signature |
|---|---|---|
| an apply, `timber follow`, `timber verify`, `timber status` | the repository's own history | counts |
| a layout of the version's own repository | the same history | counts |
| a layout in another repository | nothing | refused |
| a drive that follows another's channel | nothing | refused |

The last two count a workflow's moves as they do now
(`a-layout-counts-a-move-on-the-branch-its-sync-runs-for@e0e58a7fcc29`,
`a-machine-that-the-policy-names-vouches-for-the-publishers-ledger@1d71ecc3cab2`).
Each refusal names the signer and the branch, and says that the landing cannot
be read there: `Why::LandingUnread` for a move, `Unbuilt::LandingUnread` for a
provenance.

`ran` is told what the check reads, `Reads::Landings` or
`Reads::SignaturesAlone`, and `unbuilt` knows it by the landing's results,
`None` where no landing was read. A follower's landed head comes from a policy
record, which knows no results, so `check::head` asks nothing new of its
callers.

A layout does not know whether a version is of its own repository. It judges a
`ci` promotion by the signatures first. Only where a key's signature stands in
the way does it ask its landing seam for the revision that the promotion names,
and judge again with what that landing names. So a layout of workflows' moves
asks no landing, which can be a fetch for each version. A revision that its
branch has not landed, as one of another repository, leaves the refusal, with
the landing's words. A landing that cannot be read is unreadable, and no
refusal.

### 8. Each provenance and each policy's move states its executor

`timber-seams` gains `Executor { name: SignerId, confined: bool }`.
`Promotion` and `Provenance` each gain `executor: Option<Executor>`, left out
where none. In timber's own body, the notes' too, it is the member `executor`:

```json
"executor": { "name": "studio", "confined": false }
```

A provenance in SLSA's layout follows SLSA. Its page on build provenance,
version 1.2, asks under Extension fields for names of the form
`<vendor>_<fieldname>`, so there the same two members stand in
`runDetails.builder`, which says who ran the build:

```json
"builder": {
  "id": "https://timber.dev/publish/v1",
  "timber_executor": { "name": "studio", "confined": false }
}
```

Written now, the member spares the sealed half a second form of both records.
An unknown member beside the two is passed over, as the rest of both bodies
does.

- **The name is the signer's**, the one identity that a policy trusts an
  executor by. The body names no host and no kind of machine: a registry can
  be public, and no check may ask either. A workflow's certificate names its
  run already.
- **`confined` is `false` from a constructor, `Executor::open(signer)`**, the
  one that timber's writers call. No setting, flag or variable changes it, so
  no host can claim what no policy can yet let it claim.
- **It is a statement and no proof.** A check goes by the signature. It does
  not hold `name` to the signer either: a consumer's file may list the same key
  under a name of its own, and that would refuse an honest claim.
- **A body with none reads as an open executor's**, as the rule says, and is
  written back as it was, so each claim of before keeps its digest.
- **A person's move states none.** A member signs it on their own device, and
  the rule asks the statement of the policy's moves alone.

The other way is a statement that says `open` or `sealed` in one word. Two
words for one yes or no is a form that the policy's `confined = true` would
then have to be read against.

### 9. Where the sealed half comes in

The change `a-channel-can-ask-for-a-sealed-machine` adds `confined = true` on
`[signers.<name>]`, on a channel's table and on `[layout]`, and the way by
which a sealed executor writes `"confined": true`. Its test stands beside
`by_key` in `ran` and `unbuilt`: where the channel asks, the claim states a
confined executor and its signer may claim one. It reads the member that this
change writes, and changes the form of neither record. Until then a stated
`true` counts for no more than `false`, and no key is said to be sealed.

## Risks / Trade-offs

- [Whatever runs as the computer's user can use its key, and move each channel
  that the policy moves on its own to any landed version] → The accepted
  decision takes this. The signers' guide says it beside the example, with the
  channel that waits on a person as the way out until the sealed half lands.
- [A policy that lists a key with `promotion` today sees its moves refused, and
  counted after this change] → The policy names that key to promote. The guide
  says that `promotion` on a key lets it move each auto channel.
- [A promoter's key can state the right file in a provenance over other bytes]
  → The check holds the signed words to the landing, and no more. A rebuild by
  a second signer is the policy's way to ask for the bytes.
- [A version published by an older timber from a landing that names a result has
  no `made_by`, and its move is refused] → No landing names one until sluice
  writes the trailer. The refusal says what is missing, and the next version
  has it. This timber lands first.
- [A workflow's version is refused where its file is not the named result's] →
  The publish takes only that file, so a version published by this timber
  passes.

## Migration Plan

Nothing migrates. An older timber reads the new bodies and passes over
`executor` and `made_by`, and refuses a computer's move as before, so each host that applies
takes the release before its policy names a key. To go back, take the key's
`promotion` out of the policy and land that.
