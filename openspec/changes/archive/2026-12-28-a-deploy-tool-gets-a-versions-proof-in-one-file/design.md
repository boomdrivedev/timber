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
- `check::head` is the one judgment of a move, which an apply and a follower
  ask over `Checking`: a view of versions, chains, policy and signers.
- The change `each-signed-record-names-its-repository-and-component` lands
  first. It gives `Address`, and `names::ReadFor` with `tell_for`, by which
  each claim is held to the repository and the component that it is read for.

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
| `an-environment-that-waits-converges-only-by-a-promotion@7491cca5d7de` | the file has no list of approvals beside the moves |
| `each-claim-that-timber-signs-names-its-repository-and-its-component@073e6f40211d` | verify asks whom the claims are for |
| `a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record@8508690b9986` | what a file could leave out is never read as counted |
| `public-design-names-no-client@9af78a449ba8` | the guide's example names no client |

## Goals / Non-Goals

**Goals:**

- One form of signed records, which timber's check and a deploy tool both read.
- One place that gathers the proof, whatever the target and whatever tools are
  told.
- Bytes that a reader can hash: the index in the file has the digest in
  `TIMBER_INDEX`.

**Non-Goals:**

- A check of the proof inside an apply. The apply has judged the version
  already.
- A proof that nothing was left out of the file. Only a signed head of the
  publisher's store shows that.
- A placeholder `{{proof}}`. The rule names the variable alone, and a new
  placeholder would make a definition unreadable whose installations have a
  setting of that name.

## Decisions

### 1. The file says its form, and its members are those timber reads already

`timber-seams` gets a module `proof` with `Proof { format, indexes, claims,
moves }`, and with `Bytes` and the reading and writing of envelopes, which move
there from `timber-verify`'s `followed`. `followed::Records` uses them from
there, so its JSON stays byte for byte as it is, and one form exists once.

```json
{
  "format":  "timber-proof/1",
  "indexes": { "sha256:…": "<the index's bytes, base64>" },
  "claims":  ["<an envelope's canonical JSON, base64>"],
  "moves":   ["<an envelope's canonical JSON, base64>"]
}
```

The reader looks at `format` first, so a later form is refused by its name and
not by a member that it added. `Records` also names the repository, the
channel and the policy. These say whom to trust or what is read, so the proof
has none of them.

- Not taken: a member `approvals`. A person's yes is the move that they signed.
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
The proof takes them from the last move whose index is the one that `current`
answered, that move included, and all of them where `current` answered no
digest or one that no move names. Every envelope of the chain has to read as a
promotion to find that move; one that does not makes the proof unread.

A channel can come back to a version, so the last such move is the start. No
second read of the chain is made, so no move after the judged one gets in. If
the channel moves while a person decides, the apply starts a new round, which
gathers a new proof. A channel that is bound to another gives its own moves
alone, as the rule says "each move of the channel".

### 4. The claims are all that the store holds beside the version

`claims_of` gives the envelopes beside the index, and then those beside each
artifact in the index's order. All go in, each digest once, with no question of
kind, revision or signer. They are beside the version in the registry already,
so the file shows nothing that the store does not. A file whose build record is
missing adds none, and the reader's check refuses.

- Not taken: the claims that the publisher's policy asked for. The deploy tool
  judges by its own policy, which can ask for others.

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

### 7. `timber verify --proof` asks the one judgment, over the file

`timber-verify` gets a module `proof` with the check, beside `followed`. It
takes the `Proof`, the reader's `Parsed` policy, the anchors, Sigstore's root,
which is the public-good instance that the binary carries, and the moment. It
reads nothing itself. `timber-command` reads the two files and each root file,
whose path is taken from the policy file's own folder, and binds nothing, as
`--export` does.

1. The moves are ordered by their signed predecessors with `followed::order`,
   which refuses a fork, a gap and another channel's move. The first move's
   predecessor may lack. Its start is compared with `--from`.
2. The last move goes to `check::signed` and `check::head`, with the signers
   that `profiles::signer::following` gives and with `ReadFor` made of
   `--repository` and `--component`.
3. Each claim is told by `tell_for` against the signers of the policy.

The move before the last gives the place that the last one moves from. Where
the last move is also the proof's first, its predecessor is not in the file
unless it names none. A head that runs already is not applied, so this is a
file cut by hand, and it is refused naming the missing move.

- Not taken: `followed::moves`. It takes the policy from the publisher's own
  signed records and refuses every person's move. A deploy tool brings its own
  policy, which is where it says whose move it takes.

### 8. Only the last move is judged, and the earlier ones are told

The file holds one version's index and claims, so no earlier move's version can
be judged. An apply does not judge them either: it reads the one before the
head to see where the head moves from. So the answer names each earlier move
and its signer where the policy tells one, and they leave the exit alone. A
start that is always "not checked" would make every proof exit 1, and a key
that left the policy would stop each later deploy.

What concerns their chain still refuses: a gap, a fork, another channel,
repository or component. An earlier move that names no repository is told so and
leaves the exit alone, since the first move of the first proof after the names
came is such a one.

### 9. What no file shows is taken out of the judgment by name

The judgment stops at the first thing that fails, and a refusal must not hide
behind a soak. So the check takes each soak and each required check out of the
policy's `Required` before it asks `check::head`, and answers the bound
channel's question with yes, and notes each of the three as not checked. What
only the judgment itself meets, it answers as a refusal that the check knows:
a landing that a key's record rests on, a key service's key, a person's key
that the file does not hold, and a claim that names no repository. Those become
"not checked" too, each with its words. A move with any note never counts.

A policy lists a person by their principal's id, and the ledger of the trust
domain holds their keys. So a person's move never counts from a file alone.
Where a key that the policy lists for a move signed it, the answer names that
signer and notes that nothing shows the key to be a person's.

The JSON has `counts`, `refused` and `not_checked` as values of `answer`. A
`SeamError` gains no fourth kind: the three values are this check's own type.

- Not taken: "not checked" as a refusal with its own reason, as a follower has
  it. The two then look alike to a script that reads `answer`.

### 10. The words of the answer

```text
proof of 1.2.0, index sha256:4b1c…, for web of https://github.com/acme/shop
  starts at the move to 1.1.0, as given
  worker   provenance by ci          counts
  worker   verdict cli:test by ci    counts
  move to 1.1.0 by ci                before the last, not judged
  move to 1.2.0 by ci                counts; no person's signature
as of 2026-12-28T20:14:03Z
```

Without `--from` the second line ends `start not compared`. That is a word to
the reader and changes no exit, since the reader left the question out.

### 11. The example and the cases are the site's own files

A deploy tool in another language is built against files, so timber gives some:
a proof at its simplest, one of a whole version, and cases that are right or
wrong in one thing alone. They stand in `site/public/examples/version-proof`,
so each version of the site gives them, and the tests of `timber-verify` read
the same files. A test makes each again and compares the bytes: the keys are
made of fixed bytes that anyone can read, and an Ed25519 signature of one text
is always the same.

Each record stands in the form that stays, since deploy tools are built against
it: the public catalogue's types, `https://timber.dev/claim/<kind>/v2`, the
index's names `dev.timber.…`, and times as RFC 3339 text
(`timber-signs-under-the-public-catalogue-of-claim-kinds`,
`a-recorded-time-is-rfc-3339-in-a-field-named-at`). The fakes write that form,
and the example adds the names at their places. The guide says beside it what the
released timber writes instead.

`cases.json` says of each case what its reader gives and what is wrong. The
answer of `timber verify --proof` stands at `timber`. With keys alone it is never
`counts`, since a build record by a key rests on the landing (decision 9), so
one case more is signed by a workflow's identity, under the root of a stand-in
that the case names at `sigstore`. The command takes no root from its caller, so
the tests of `timber-command` alone give it that one.

- Not taken: an asset of timber's GitHub release. It needs an output of its own
  in main's gate and in the policy, and the guide that explains the files is the
  site's.
- Not taken: a workflow's identity in every file. Its certificate and its log
  entry differ at each making, so no file could be compared with the one made.

### 12. Two commits, on either base

The first commit makes the file: sections 1 to 6, and 11 but its answers. The second is `timber verify`
on it: sections 7 to 10. It needs the names' change and nothing of the first
but `Proof`. Neither touches `ledger.rs`, `keys.rs`, `domain.rs`, `person.rs`
or another file that only a timber with the ledger has. The judgment's `Bound`
is a view of its own on `main` and a part of `Chains` on this branch's base.
The second commit is written on whichever the bolt then has, and that one
implementation is its only line that differs.

## Risks / Trade-offs

- [A deploy tool counts a move because timber handed it over] → The guide says
  first that the file never says whom to trust, and `timber verify --proof`
  starts only with the reader's own policy and address.
- [A file with a move or a claim taken out] → A gap in the chain is refused. A
  claim that lacks can only make a check fail. A newer move cannot be seen, so
  the answer says `as of`, and never "the newest".
- [A publisher's own policy, copied, asks for a soak, so each proof exits 1] →
  The guide says to leave out of the copy what no file shows, and what the
  reader then no longer asks.
- [A version from before the names is not checked] → It is published again, or
  the reader decides without this command.
- [A provenance carries the signed results of its checks, and every claim goes
  in, so the file can be large for a version of many files or a long channel] → It is a file and no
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
definition that ignores `TIMBER_PROOF` runs as before, and so does each other
form of `timber verify`.
