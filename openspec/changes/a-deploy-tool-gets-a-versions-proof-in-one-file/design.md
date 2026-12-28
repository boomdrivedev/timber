# Design

## Context

An apply judges the head of a channel's chain, asks the target what it runs,
and hands the target a `Verified`: the index's digest, the version, its tag,
its store and its issues. The same value is in the `Deploy` that each tool is
told of. The adapter opens the store for the version's files, writes them to a
folder, and sets `TIMBER_*` for its runs. A tell's program does the same.

What the code gives:

- `followed::Records` in `timber-verify` holds the signed records that timber's
  check of a channel reads, on a host and in the page's WebAssembly. An index
  is its bytes in base64 by digest. An envelope is its canonical JSON in
  base64, as an export of a drive writes one.
- `Store::claims_of` answers each envelope beside a digest as attached, and
  `promotion::held` answers the channel's chain, oldest first.
- `Store::read` answers an index parsed. No operation answers its bytes.

Rules that bind this work, beside
`an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@7ae9f7b3580e`:

| Rule | What it asks here |
|---|---|
| `a-reconciler-verifies-before-every-apply@3687b81533e0` | the proof is handed over after the judgment, and stands in for no part of it |
| `timber-signs-only-what-its-own-party-observed@291a3616c2e9` | timber signs neither the file nor a word that somebody approved |
| `a-carried-act-counts-only-by-its-makers-own-signature@3ae4a3155196` | each envelope goes in unaltered |
| `a-yes-that-moves-a-channel-is-the-members-signed-ask@7023970a0092` | a person's move is that person's approval |
| `a-bundle-is-verified-under-a-given-root-with-no-service@e2b1e1c9e6aa` | the reader brings its own roots, and the file names none |
| `a-channels-head-is-read-from-its-chain@089cadb3cdd6` | the moves come from the chain that the head was read from |
| `absent-refused-and-unreadable-are-three-answers@828b967a760f` | a proof that lacks a part is never handed over as whole |
| `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44` | the proof is whole in memory before the drive store is let go |
| `the-core-names-no-outside-system@1db04bfcca10`, `each-seam-is-reached-through-one-interface@6415200913b4` | the core gathers through the seams, and names neither a variable nor a file |
| `timber-meets-each-system-through-an-adapter@bf91dc200fd8` | the variable is the adapter's, for every definition alike |
| `timber-keeps-no-credential@9f1fbdd83602` | the file holds no credential |
| `public-design-names-no-client@9af78a449ba8` | the guide's example names no client |

## Goals / Non-Goals

**Goals:**

- One form of signed records, which timber's check and a deploy tool both read.
- One place that gathers the proof, whatever the target and whatever tools are
  told.
- Bytes that a reader can hash: the index in the file has the digest in
  `TIMBER_INDEX`.

**Non-Goals:**

- A check of the proof inside timber. The apply has judged the version already.
- A placeholder `{{proof}}`. The rule names the variable alone, and a new
  placeholder would make a definition unreadable whose installations have a
  setting of that name.

## Decisions

### 1. The file is three members of the records that timber's check reads

`timber-seams` gets a module `proof` with `Proof { indexes, claims, moves }`,
and with `Bytes` and the reading and writing of envelopes, which move there
from `timber-verify`'s `followed`. `followed::Records` uses them from there, so
its JSON stays byte for byte as it is, and one form exists once. `Proof`
refuses a member that it does not know, as `Records` does.

```json
{
  "indexes": { "sha256:…": "<the index's bytes, base64>" },
  "claims":  ["<an envelope's canonical JSON, base64>"],
  "moves":   ["<an envelope's canonical JSON, base64>"]
}
```

`Records` also names the repository, the branch, the channel and the policy.
These say whom to trust or whose records are read, so the proof has none of
them.

- Not taken: the whole of `Records`. It holds the policy, by which a careless
  reader would trust whom the file names.
- Not taken: the documents of a drive's export. An export proves whole logs,
  and the store of versions is not in it, so it holds no index.

### 2. The core gathers it, and `Verified` carries it as it carries the issues

`timber-core` gets a module `proof`. In `converge`, after `current` answered
and only where the version runs not already, it gathers the proof, before the
person is asked and before `told.started()`. `Verified::with_proof` takes the
proof or the answer given in its place. `Verified::proof` gives it, and absent
where none was gathered. The member is left out of the JSON where there is
none, so a `Verified` without one reads and writes as today. `Told` takes the
version with its proof before it opens a tool.

An unread proof is an answer that the version carries, as its issues are. Dash0
and a Nix fleet need no proof, so a second read of the store that fails must
not stop their apply. An adapter's run is promised the file, so the adapter
answers unreadable.

- Not taken: the adapter and the program each gather it. Neither has the chain,
  and two gatherers could answer differently for one deploy.
- Not taken: an argument of `Target::apply`. Every target would change, and the
  tools would need it by another way.

### 3. The moves are cut from the chain that the head was judged from

`head_of` reads the chain once and keeps its envelopes beside the head's move.
The proof takes those after the last move whose index is the one that `current`
answered, and all of them where `current` answered no digest or one that no
move names. Every envelope of the chain has to read as a promotion to find that
last move; one that does not makes the proof unread.

A channel can come back to a version, so the last such move is the start. No
second read of the chain is made, so no move after the judged one gets in. If
the channel moves while a person decides, the apply starts a new round, which
gathers a new proof.

A channel that is bound to another gives its own moves alone, as the rule says
"each move of the channel".

### 4. The build records are the provenances of the version's revision

For each artifact in the index's order, `claims_of` gives the envelopes beside
it. Those that read as a provenance of the version's revision go in, as
`shown::built_by` picks them, but with no question of who signed, and with the
notes' own provenance too. A file whose provenance is missing adds none: the
deploy tool sees that and refuses.

- Not taken: the claims that timber's check counted alone. The file would then
  carry timber's judgment of whom to trust.

### 5. The store answers bytes

`Store` gets `bytes_of(digest)`: the bytes held under the digest, of a manifest
as of a blob, absent or refused as the other reads are. A layout answers its
blob. A registry answers the manifest that it was sent, or the blob, in the
order of repositories in which `read` looks. The fake answers the canonical
JSON over which it computes a manifest's digest. The operation has no default,
as `put_copy` has none, so a store that passes its operations on passes this
one too.

- Not taken: write the parsed index again until its digest agrees, as
  `put_copy` does. It fails for an index with an annotation that this timber
  does not know, which a later timber may write.

### 6. The adapter and the tell each write one file

`Adapter::apply` makes a folder `timber-proof-…` as it makes those of the files
and the notes, writes `proof.json` in it, and gives its path to `Applying`.
`Operation::environment` sets `TIMBER_PROOF` where `Applying` is given, so runs
by role see it, and a read and an install do not. The host's `TIMBER_*` is
dropped already. The file is not in `{{files}}`, where a program copies every
file to its host.

A tell's program writes its own copy once, for each state but `inactive`, with
no read of the store. An unread proof leaves the variable unset and is said
once, as unread issues are: a tracker is told of a deploy whether or not it
could check it.

## Risks / Trade-offs

- [A deploy tool counts a move because timber handed it over] → The guide says
  first that the file never says whom to trust, and shows the list that the
  tool must bring.
- [A provenance carries the signed results of its checks, so the file can be
  large for a version of many files or a long channel] → It is a file and no
  variable's text. The moves are those since the version that runs.
- [Each apply that deploys reads the index's bytes and the claims beside each
  file once more] → They are the reads that the judgment made, one for each
  file.
- [An adapter whose read fails gets every move] → The rule asks for every move
  where none runs, and more records mislead nobody: each names its predecessor.
- [`Store` gains an operation, so each stand-in of a store in the tests
  changes] → Each passes it on in one line, in the task that adds it.

## Migration Plan

Nothing to migrate. No setting, no signed form and no stored byte changes. A
definition that ignores `TIMBER_PROOF` runs as before.
