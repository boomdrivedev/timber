# Design

## Context

See proposal.md for why. What stands today:

- The judgment of a move is `timber-core/src/check.rs` and `soak.rs`, over
  `&Seams`. Its order is step 4 of `apply.rs`. Git enters at two places
  alone: `check::locate`, which finds the revision of a version's tag, and
  the policy file profile's `PolicyFile`.
- The policy file's reading is already apart from git: `AtRevision::new`
  takes the file's bytes and a function from a path to a root's bytes.
- timber-core depends on timber-verify, which holds the check of an export
  and the verify half of three signers, builds for WebAssembly, and takes
  no git, network or runtime (`check-dependencies.sh`).
- No record of a policy's landing exists yet. The changes that write,
  store and carry it take its form from here.

## Goals / Non-Goals

**Goals:**

- One judgment of a move, so a follower's answer cannot drift from the
  publisher's.
- Every fact counted by its maker's signature, under anchors that the
  reader holds apart from the cloud: the repository, the branch, the
  channel and Sigstore's root
  (`a-follower-counts-only-what-a-signature-or-an-anchored-head-proves`).

**Non-Goals:**

- The counted approvers from records, and the store's and ledger's signed
  heads. The publisher's counted approvers stay in `counted.rs`, over git
  (`timber-works-out-the-counted-policy-at-each-check`).
- Any change to when timber's own checks read a seam, or in what order.

## Decisions

### 1. The judgment moves into timber-verify, over a narrow view

`timber-verify/src/check.rs` and `soak.rs` hold what timber-core's files
of those names hold today, with what they stand on: `tell`, `tell_run`,
`merged`, `Told`, `Provenance`, `Reported`, `kept_reports`,
`acted_reports`, `by_version`, `promotion_of` and `Landed`. They take a
borrowed view in place of `&Seams`:

```rust
pub struct Checking<'a> {
    pub versions: &'a dyn Versions,   // index(digest), claims_of(digest)
    pub chains: &'a dyn Chains,       // chain, reports, refusals, read
    pub policy: &'a dyn Policy,       // the seam: it only reads
    pub signers: &'a [Box<dyn Signer>],
}
```

`Versions` and `Chains` are read-only traits of timber-verify. timber-core
implements them over a version's store and the drive store. A view is
read lazily, call by call, so the seams are asked what they are asked now,
in the same order.

One function, `check::head(checking, &Head) -> SeamResult<Counted>`, runs
step 4 of an apply for a move whose signer is told: `ran`, `moves_from`,
`held_by`, the version found and the move's revision held to its, the
version read, `built_for`, then `judge` under `for_cause`. The version is
found only once the check comes to it, so the seams are asked in the order
they are asked now. `apply.rs` and the follower both call it.
A layout's admission, `render::judge`, asks the same revision check of
each promotion after its run, over the revision that the version's index
names, and names one that fails it beside its refusal.
timber-core keeps `locate`, which gives the version's revision from the
tag, and `counted.rs`, which tells a person's signer.

`Landed` keeps its one rule, that nothing makes one but a yes. It gains a
second maker, private to timber-verify: a policy record that counted.

*Alternatives.* The follower building a whole `Seams` with stand-ins for
the seams it lacks: each stand-in is a write that must refuse, and a check
could come to call one. All data gathered before the judgment: timber's
own checks would read claims that a refusal today never reaches. A second
check in timber-verify: a copy that drifts.

### 2. The policy file's reading moves into timber-verify

`timber-verify/src/policy/` takes `AtRevision`, `File`, `declarations.rs`,
`givens.toml`, and their tests, wrong cases and snapshots. `PolicyFile`
stays in the binary with git alone: `commit`, `blob`, `at` and
`first_counted`. The crate takes `glob`, `semver` and `url` with it, which
the file's paths, first version and addresses are read by, and each builds
for WebAssembly. The renderer of the wrong cases, `wrong.rs`, moves to
timber-fakes, which both crates test with.

The givens are those of the timber-verify that the reader runs. A
publisher whose timber is of another version may hold other givens; the
risk below says what that costs.

### 3. The passkey signer and the index's reading move too

The policy may ask a member's review of a version. The passkey profile
tells a member's claim offline under the root file, so it moves to
`timber-verify/src/profiles/signer/passkey.rs`. The follower asks the host
key, the workflow identity, the passkey and then the key service. The key
service's profile reaches none, so it answers unreadable for any P-256
signature where the policy lists a key of its kind. Asked last, it answers
only for a claim that no other signer made. The passkey's crates, `coset`, `passkey-types` and
`x509-cert`, build for `wasm32-unknown-unknown`: a scratch crate that takes
them was checked for that target on 2026-12-22.

The reading of an index manifest, `oci::read` for an image index with its
annotations, moves to `timber-verify/src/index.rs`. A store names an index
by the SHA-256 of these bytes, so the follower holds the bytes to the
move's `to.index`.

### 4. The record of a policy's landing

```json
{
  "subject": "sha256:<the policy file>",
  "kind": "policy_landing",
  "revision": "<the landed revision>",
  "body": {
    "roots": [{ "name": "acme", "path": "...", "digest": "sha256:..." }],
    "predecessor": "sha256:<the envelope of the record before>"
  }
}
```

It is a kind of its own and not `policy_change`, since a member's
signature over a policy and the workflow's witness of its landing count
for different things, and a reader must never take one for the other. The
predecessor is an envelope's digest, as a promotion's is, and is left out
of the first record's body. It gives the records an order that is signed,
which neither the cloud's order nor a time gives, and lets a refusal name
a missing record (`a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record`:
"Each record names the record of its subject before it").

The follower tells it through one listing of its own making, never the
policy's: `https://github.com/<owner>/<repo>/.github/workflows/timber.yml@refs/heads/<branch>`.
It then requires the certificate's run to be on that branch. It does not
hold the claim's revision to the run's, since a repository's first record
names an older policy than the landing whose run signs it.

The identity ends in the ref of the run, so the repository's workflow run
on `dev` signs as another identity and that listing refuses it. The record
is then told once more by the identity its own certificate names, only
where that is the same workflow file, and only so the refusal can name the
run (`RecordRun`). It counts for nothing either way.

### 5. What the check is given and answers

`timber-verify/src/followed.rs`:

```rust
pub struct Records {
    pub repository: String,           // "<owner>/<repo>"
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub channel: ChannelName,
    pub moves: Vec<Envelope>,         // the channel's, and those it is bound to
    pub policies: Vec<Envelope>,
    pub files: BTreeMap<Digest, Bytes>,
    pub indexes: BTreeMap<Digest, Bytes>,
    pub claims: Vec<Envelope>,
}
pub fn moves(records: &Records, root: &Root, at: i64) -> SeamResult<Followed>;
```

As JSON, `Bytes` is base64 and an envelope is written as an export writes
it. `Followed` holds the policy record's digest and revision, the policy
file's digest, and one entry for each move of the channel, oldest first,
then each move given that is none of the channel's: its digest, its
version and index where it reads, and its answer in timber's one form.

- `files` and `indexes` are keyed by the digest asked, so wrong bytes are
  told from missing ones.
- `claims` is one list. Each is filed under the subject that its own
  payload names, so where the cloud put it decides nothing.
- A fault of the policy records or files, or a fork of the moves, is the
  whole answer, as the publisher's drive store refuses a fork. Every other
  fault is one move's.

The first four fields are the reader's own configuration. The module's
documentation says that a caller takes them from its follow and never from
the answer that carried the records.

### 6. The checks of one move

In order: its kind (a `person` move refused here); its predecessor given;
its signer (`check::signed`); then `check::head`. The version's revision
is the one its index names, whose digest the signed move names, or, for an
index published before indexes named one, the one that the move's claim
names. The publisher's side has the tag, which names the same revision as
the index, so the shared check refuses a move whose claim names another
for the same reason on each side.

A bound channel's move is judged by the same function, once for each
index, and a version counts as held only where one counted. The policy
file refuses a binding that comes back to itself, so this ends.

`Chains` over records answers no report, and answers `refusals` with the
refusal of a missing signed head. `soak::judged` asks both before it
decides, so a soak is refused with no rule of its own in the judgment.

### 7. The refusals

New reasons in `timber-seams`, each with its words:

| reason | names |
|---|---|
| `NoSignedHead { what }` | the person's move by digest, or the installation of a soak |
| `RecordRun { record, branch, ran }` | a policy record made on another branch or in no run |
| `RecordSigner { record, workflow }` | a policy record that the workflow did not sign |
| `RecordRoots { record, root }` | a root on which the record and the file differ |
| `NoPredecessor { of, missing }` | a move or record, and the one before it |
| `OtherChannel { claim, names, asked }` | a move of a channel not asked |
| `MoveRevision { named, revision }` | a move's revision and its version's |

`OtherBytes`, `Fork`, `NeverHeld` and the reasons of `move-checks` serve
as they are.

### 8. The examples

A bundle under Sigstore's public-good instance cannot be made in a test,
so the module takes the trusted root's text. The binary crate's keyless
stand-in signs the example channels as a GitHub job on its own root, and
a test of `tests/profiles` writes them under
`crates/timber-verify/tests/channels/<case>/` when asked with
`TIMBER_VERIFY_CHANNELS=write`, as the example exports are written. The
stand-in's keys are never written (`no-credential-in-the-repository`).

That the two gatherings agree is held in timber-core's test program, with
the fakes: each case is checked by an apply and from its records.

## Risks / Trade-offs

- [The cloud withholds the newest policy record] → The follower judges
  under an older policy, and is behind as the publisher's installations
  were at that head. The answer names the record, so a reader can hold it
  against the last one it took. The second half's signed index closes it.
- [The publisher's timber holds other givens than the reader's] → Only a
  channel that the policy file does not write can differ. The answer is
  that of the reader's timber.
- [The policy asks a key service's claim, or a soak] → The follower
  refuses what the publisher counts, which
  `a-follower-counts-a-followed-move-only-where-the-publishers-check-would`
  allows, and says why.
- [A large move of code between crates] → Each move is a task of its own
  with no change of behaviour, held by the tests that move with it.
- [The module grows] → It is built for size, and the policy file's parser
  is already in it for the trusted root.
- [A move recorded with another revision than its tag's] → timber signs
  each move with the tag's revision, so none is known.

## Migration Plan

Nothing stored changes, and no released reader meets the new kind until a
workflow signs it. A rollback is a revert.
