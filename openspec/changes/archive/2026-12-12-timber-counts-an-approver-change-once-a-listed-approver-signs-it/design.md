# Design

## Context

See proposal.md for why. The design builds on the accepted decision
`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it@1452dbd57da6`,
points 1 to 4. Point 5, the page, is boomdrive-cloud's.

What stands on the branch (main at `8fd95c4b`):

- A person's move is a member's Sigstore bundle that `timber promote`
  asks for and `timber promote --signed` records. `check::signed` tells it
  through `Required::Channel.approvers`, read at the landed head by
  `policy_at`. `check::member` refuses a signature from no member.
  `check::members_for` refuses an ask that no member may sign
  (`crates/timber-core/src/check.rs`).
- The four callers that count a person's move read the approvers from the
  landed head: the ask (`ledger.rs`, `asking`), the record
  (`ledger.rs`, `recording`), the walk of an attached chain (`ledger.rs`,
  the walk of `Kept`) and each apply (`apply.rs`, step 4). A layout counts
  a promotion through its own layout policy's signers (`render.rs`).
- `NamedSigner.root` carries a member's root, by its name and its file's
  bytes. The policy file profile reads each file with `git ls-tree` and
  `git cat-file` at the revision (`profiles/policy/file/mod.rs`). Only that
  profile names `.config/timber.toml`.
- The keeper is timber's store for a drive. Its events are in
  `schema/v1/`, the generated Rust is in
  `profiles/ledger/drive/events/`, there is one table per event, and the
  serving process's protocol is version 4.
- `timber verify --export` checks the steps of `v1.Promoted`,
  `v1.Reported` and linked `v1.Published` (`timber-verify/src/export.rs`).
  Its trusted root names no `[roots]`, so it tells no member's signature
  yet.
- `History` (`timber-core/src/history.rs`) is the core's own reading of
  git, by `git2`.

## Goals / Non-Goals

**Goals:**

- Each check of a person's move counts the move through the channel's
  counted approvers, which the policy seam, the keeper and the signer seam
  give. No service is called.
- A member signs a change of the policy once, and that signature counts
  for each channel whose counted approvers include the member.
- The statement to sign is the same for one head, so the cloud's page and
  timber agree on it.

**Non-Goals:**

- Recording a change that waits in timber's store for the cloud's page.
- Telling a member's signature in an export.
- A layout's admission through the counted approvers.
- A warning for a channel with fewer than two approvers who can sign.

## Decisions

### 1. The counted policy is worked out at each check, from the repository and the keeper

`timber-core/src/counted.rs` answers, for a channel at the landed head:

```rust
pub struct Counted {
    pub revision: Revision,     // the counted policy's revision for the channel
    pub approvers: Approvers,   // its approvers of the channel, as read there
    pub waits: Option<Waits>,   // the head's change, where it differs
}
pub struct Waits {
    pub revision: Revision,     // the head
    pub over: SignedOver,       // the policy's and the roots' digests there
    pub adds: Vec<SignerId>,
    pub removes: Vec<SignerId>,
    pub changes: Vec<SignerId>, // listed by another member, or under another root file
    pub may_sign: Vec<SignerId>,
    pub statement: Statement,   // the policy_change statement over the head
}
```

How the counted policy is worked out:

```
first = policy.first_counted(head)
if first is none: counted = the head's approvers, no change waits
Landed::check(first); S = approvers(channel, first); R = first
for each signed policy the keeper holds, in the order recorded:
    pass it over unless: its revision is landed, History says R reaches it
      and it is not R, and the head reaches it
    S' = approvers(channel, its revision); pass over where S' == S
    pass over unless its claim is policy_change, and its subject and roots
      are policy.signed_over(its revision)
    tell its envelope through S, each listing let claim policy_change,
      with check::member: pass over unless a member among S made it
    S = S'; R = its revision
H = approvers(channel, head)
H == S: Counted { head, H, None }; else Counted { R, S, Some(change at head) }
```

`approvers(channel, r)` is `policy_for(r, Channel(channel)).approvers()`.
Where the policy at `r` does not declare the channel (absent), it is
`Approvers::NoneNamed(signed_over(r).members)`. Two lists are equal where
they hold the same set of `(id, verified_by, root name, SHA-256 of root
bytes)`. Kinds and checks are not compared, since `check::signed` lets
every listed approver claim a promotion.

Each check calls `counted` and hands `check::signed` a `Required::Channel`
whose `approvers` are the counted ones (`Counted::required`). The
promoters, the claims and the binding stay the head's. The four callers
are the ask (`members_for`), the record, the walk and the apply. Each of
their answers (`Asked`, `Promoted`, `Applied`) gains `waits`, written only
where set. `Why::NotApprover` gains `waits: Option<Revision>`, written
only where set and named only where the refused signer is among the head's
approvers. A refusal recorded before this change reads back as it was.

History gains `reaches(later, earlier) -> SeamResult<bool>`, which uses
`git2`'s `graph_descendant_of` or equality.

A later revision whose approvers are the counted ones counts as it lands,
but the check compares the counted approvers with the head's alone. It
cannot tell a signed policy recorded while its revision was the head,
which a later revision naming the first approvers again leaves counted,
from one recorded after that revision landed, which is over a revision
before the counted one. Passing the second over at the check would pass
the first over too, and a commit that names the first policy's approvers
again would undo a change that a counted approver signed. So each check
takes each held signed policy as of its record, and the record refuses a
signed policy over a revision before one that counted as it landed
(Decision 7). History gains `line_after(later, earlier)` for that
record: the revisions on `later`'s first-parent line that reach
`earlier` and are not it, from `later` back.

Alternatives:

- Walk each landed revision that changes the policy, from the first policy
  to the head. This reads the policy at every such revision for each
  check, and the core would need the policy file's history, which only the
  profile names.
- Keep the counted approvers themselves in the store, one record per
  channel. The store would then hold content that the repository holds, in
  a record no member signs, and a record forged on one host would widen
  who signs.
- Cache the counted policy on the host. A cache is one more state to keep
  true, and the cost is small (Risks).

### 2. The repository's first policy is the first one that lets a member claim a promotion

The decision says "A repository's first policy is counted as it lands". It
also defines the counted policy as "the policy whose signers timber counts
for a person's move". A policy that lets no member claim a promotion has
no such signers. So the first policy is the oldest revision on the head's
first-parent line whose policy lets a member claim a promotion. The
first-parent line is the branch's own line of landings. A side branch's
commits never count on their own.

Alternatives:

- The oldest revision that holds a policy file, which is the words read
  literally. A repository whose first policy names no member can then never
  add one, since no counted approver could sign the change. Every
  repository written before 2026-12-10, when members came, is such a
  repository.
- A channel's first policy, the first revision that gives that channel an
  approver, counting as it lands. A commit could then give a channel that
  had none an approver of its own choosing, once members exist. That is
  the gap the decision closes.

### 3. A channel that the counted policy does not declare has the members as approvers

Where the counted policy does not declare a channel, its approvers of that
channel are each member it lets claim a promotion, as they are for a
channel that names none. A channel added later is then a change of its
approvers that an existing member signs, unless it names no approvers and
the members are as before.

Alternative: a newly declared channel's approvers count as they land.
This widens who signs a new channel by an unsigned commit (Decision 2).

### 4. A signed policy is over the whole policy, not one channel

The claim is timber's own kind, `policy_change`, written under
`https://agentplot.github.io/timber/claim/policy_change/v1`. The public
catalogue holds no kind for a member's signature over a policy
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

```json
{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [{ "digest": { "sha256": "<the policy file's digest>" } }],
  "predicateType": "https://agentplot.github.io/timber/claim/policy_change/v1",
  "predicate": {
    "revision": "<the landed head>",
    "body": {
      "roots": [
        { "name": "acme", "path": ".config/timber/roots/acme.json", "digest": "sha256:<…>" }
      ]
    }
  }
}
```

The claim names no channel and no moment, so one head gives one
statement. A member signs it once, as they sign a move (the passkey
extension and the bundle of
`a-members-signature-is-a-sigstore-bundle-with-its-passkey-assertion`),
and it counts for each channel whose counted approvers include them. The
signer seam's passkey profile tells it unchanged. The core lets each
counted approver claim `policy_change` for this telling alone, as
`check::signed` lets an approver claim a promotion. The policy file
refuses `policy_change` among `kinds` and in `require`, so no listing
grants it.

Alternatives:

- One claim for each channel. A member who approves several channels
  would sign several statements for one change.
- A moment in the body. Two asks would then answer two statements for one
  change, and the cloud's page and timber would disagree.
- The roots in the subject list. A claim is about one digest
  (`seam-contracts`, "A claim is about one digest by one signer").

### 5. The policy seam answers what a signature is over, and the first policy

```rust
pub struct SignedOver {
    pub policy: Digest,             // SHA-256 of .config/timber.toml, of no bytes where none
    pub roots: Vec<RootFile>,       // by name: name, path, SHA-256 of the file
    pub members: Vec<NamedSigner>,  // each member that may claim a promotion
}
fn signed_over(&self, revision: &Revision) -> SeamResult<SignedOver>;
fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>>;
```

The policy file profile hashes the bytes that it already reads with
`blob`. For `first_counted`, it runs
`git rev-list --first-parent --reverse <commit> -- .config/timber.toml`
and parses each listed revision in turn. It stops at the first revision
whose file lets a member claim a promotion. A revision whose file cannot
be read lets none. The core asks `first_counted` only at the landed head,
and calls `Landed::check` on the first policy before it asks anything at
that revision (`landed-policy`).

Alternative: the core hashes the files. The core names no policy file and
reads none
(`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).

### 6. The keeper holds signed policies as `v1.PolicySigned`

```rust
pub struct SignedPolicy {
    pub branch: Branch,
    pub revision: Revision,
    pub policy: Digest,
    pub envelope: Envelope,
}
Record::SignedPolicy(SignedPolicy)
fn signed_policies(&self) -> SeamResult<HeldSignedPolicies>; // { signed, read: Read }
```

The keeper holds a signed policy once, by its envelope's digest. It
answers them as a chain is answered: absent where the source holds none,
and `Read::Kept` where the source does not answer. Each act that counts a
person's move makes a read with `Read::Kept` unreadable, as `head_of`
does for a chain. `timber policy` shows it as last read.

The event is `schema/v1/PolicySigned.schema.json`:

- `repository`, `branch`, `revision`, `policy`: the digest.
- `digest`: the envelope's digest.
- `envelope`.
- `x-permission: timber.promote`.

The table is `signed_policies`. `Act` gains `Policy`, and `Refused`'s act
enum gains `policy`. The protocol becomes version 5, adding
`Ask::SignedPolicies` and taking `Record::SignedPolicy`.

Alternatives:

- A chain for each channel, with predecessors. A signed policy counts for
  every channel whose counted approvers include its signer, so one list
  serves them all, and its order needs no append race. A signed policy
  over a revision before the counted one is passed over (Decision 1).
- A permission of its own, `timber.sign`. No act records a signed policy
  apart from a person's moves.

### 7. The record refuses a signed policy that would count for nothing

`counted::record(seams, history, &SignedPolicyAsk { branch, envelope, at })`
does these steps in order:

1. It reads the claim and refuses another kind
   (`Why::NotAPolicyChange { kind }`).
2. It checks the head and the claim's revision as landed.
3. It compares the claim with `signed_over(revision)` and refuses other
   digests (`Why::SignedOther { revision, names, is }`).
4. It works out each channel in force at the head twice: with the signed
   policies held, and with this one added after them. For each channel
   whose counted revision moves, it walks the head's first-parent line
   after the signed policy's revision, up to the head, for a landed
   revision that names the channel's counted approvers: that revision
   counted as it landed, and the signed policy is over a revision before
   it. Where it finds one for any channel, the signed policy counts for
   no channel, though it would move another, since each check counts a
   held signed policy for every channel whose counted approvers include
   its signer (Decisions 1 and 4). It refuses the signed policy where it
   counts for no channel (`Why::CountsForNoChannel { signer, waiting }`,
   where `waiting` names each channel whose change waits with who may
   sign it, and is empty where none waits). A member then signs the
   head's statement, which counts for each channel whose change waits.
5. It records `Record::SignedPolicy` and answers the channels the signed
   policy counts for.

Each refusal is recorded as the act `policy`, naming the branch and the
revision where they were read.

Alternative: hold, with each signed policy, the channels it counted for
at its record, and count it at each check for those alone. The event and
the table would then carry channels that no member signed, and the
signed policy would count for a channel by a record the store holds
rather than by the repository and the signature, which Decision 4 keeps
over the whole policy.

### 8. `timber policy` names the counted approvers, and `--signed` records

`in_force.rs` gains each channel's `Counted`. The text shows a channel's
counted approvers as who signs for a person. Beneath the givens held off,
it shows each change that waits. The JSON carries `Waits` with its
statement, which is the payload type `application/vnd.in-toto+json` and
the payload's bytes, as the ask of a move carries its statement.
`timber policy` now binds the keeper of the drive's store and each signer
profile to verify alone, as `timber promote` does. Of these, only the
passkey profile reads a member's listing, and it opens no connection.
`--signed <path>` reads the bundle with `commands/promote.rs`'s
`read_bundle`, which moves to a module both commands share, and calls
`counted::record`. It exits 0 when the signed policy is held, 1 when it is
refused and 3 when it is unreadable.

Alternative: a verb of its own, `timber approve`. A person's move is
already asked and recorded by one verb, `timber promote` and
`--signed`, and the policy is where the change waits.

### 9. `verify` of an export reads the new step

`read_steps` reads `v1.PolicySigned` as it reads `v1.Reported`. The
event's digest must be the envelope's digest, the claim must be
`policy_change`, and its subject must be the event's `policy`. Its
signature is told as each step's is. Until the trusted root names roots,
a member's step fails as a person's move's does.

### 10. Rules proposed to Boom

The tasks propose these, with this change's design as their provenance:

- Decisions 2 and 3, as one decision binding timber: the repository's
  first policy, and the approvers of a channel that a policy does not
  declare.
- Decisions 1 and 6, as one decision: the counted policy is worked out at
  each check from the repository and the signed policies, in the order
  the keeper holds them.
- Decision 4, as a decision binding timber and boomdrive-cloud, since the
  cloud's page makes the same statement: the form of a signed policy.
- Decisions 7 and 8, as one decision: how a signed policy is shown,
  asked and recorded.

## Risks / Trade-offs

- [An installation moved to another channel] The decision counts each
  part of the policy other than the approvers as it lands. So a commit can
  make an installation follow a channel that has other approvers. → This
  change widens nothing beyond the decision, and the counted approvers of
  each channel hold. The decision that task 7.1 proposes for decisions 1
  and 6 names this gap among its consequences, so the person sees it when
  they accept or reject that decision.
- [The first policy is trusted on first use] A commit that lists the first
  member counts unsigned. → This is the decision's first policy. Before
  it, no person's move of any channel counts.
- [A channel locked] A channel whose counted approvers can no longer sign
  takes no person's move and no change of its approvers. → This is the
  decision's consequence. The cloud's page warns when a channel has fewer
  than two approvers who can sign.
- [Cost at each check] Each check walks the first-parent revisions that
  change the policy file until the first member, then reads the policy at
  each signed policy's revision. → The walk stops at the first member.
  Signed policies are few. Every read is local git.
- [A signature over an earlier revision] A member signs A's statement,
  and B lands before it is recorded, naming the counted approvers of one
  channel again. The record refuses the signature over A whole, since B
  counted for that channel as it landed, though A's change of another
  channel still waits, and so `timber policy --signed` reads the policy
  at each landed revision between A and the head. → A member signs the
  head's statement, as `timber policy` shows it, which counts for each
  channel whose change waits, and the record then reads none.
- [A host whose history lags] The record reads the head from the host's
  local history. A host whose copy of the branch lags the landed head may
  hold a signature over a revision before one that counted as it landed,
  and each check then counts it. → A counted approver of that time still
  made it. Fetching the branch before `timber policy --signed` avoids it.
- [Signed out of order] Two changes land in a row, A and then B. A
  signature over B by an approver whom only A adds is refused at its
  record while A waits, since it would count for nothing yet. → Once A is
  signed, the member signs B again. The refusal names the change that
  still waits and who may sign it.
- [`timber policy` opens the store] → The policy shows the signed policies
  as last read, saying when, and exits 0.

## Migration Plan

- A repository whose head's approvers already differ from its first
  policy's waits for a signature after this change lands. No release of
  timber offers members yet, so such repositories are this bolt's own.
- On each host, stop the serving process once, so that the next asker
  starts one of protocol 5. A drive's store takes the new table at its
  next opening.
- Rollback is the bolt's. The previous binary knows no `PolicySigned`
  event.
