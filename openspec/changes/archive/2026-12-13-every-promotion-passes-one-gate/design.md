# Design

## Context

See proposal.md for why. The change rests on
`a-stores-gate-records-use-the-gates-words@af2c8eac28d3`: a field that
holds a gate's required checks is `require`, one that holds its
promotion policy is `policy`, `auto` or `manual`, and one that holds who
may approve is `approvers`, a list of member ids. A schema version that
only beta releases carry changes in place
(`a-released-schema-version-never-changes`,
`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`),
and drive-store's "Version 1 names what follows a channel an
installation" says only beta releases carry timber's version 1.

The publish records the policy that its landed revision declares.
`policy()` in `crates/timber-core/src/publish.rs` asks the policy seam
for the channels and the installations at the revision, makes a
`DeclaredPolicy` with `DeclaredPolicy::of` in
`crates/timber-seams/src/ledger.rs`, and hands it to the keeper. A
`PolicyChannel` holds a channel's component, its name, `bound_to` and
`after`. The keeper, `crates/timber/src/profiles/ledger/drive/keeper.rs`,
writes it as a `v1::Declared` event in `declared()`, and reads a row of
`policies` back in `policy_of()`. While it reads its store from the
source, it writes a policy only where `declares_the_same` says it
differs from the repository's newest. The table `policies` keeps the
channels as one JSON column, so it needs no column of its own for the
gate.

The gate is in two answers of the policy seam. The channels answer's
`DeclaredChannel` holds each channel's `policy`. The policy for a
channel, `Required::Channel`, holds its claims and its `Approvers`,
`Named` or `NoneNamed`. The policy for acceptance holds the claims each
version requires, and a check of a move judges each artifact against
those and then the channel's, an absent acceptance requiring none
(`each-check-of-a-move-works-out-the-acceptance`). A `RequiredClaim`
carries its signers whole, each a `NamedSigner` with its verifier, its
kinds, its checks and its root's bytes. An approver is always a member,
its `NamedSigner`'s `verified_by` the member id, `@` and its root's name
(policy-file, "An approver that is no member is unreadable").
`members()` in `crates/timber/src/commands/policy.rs` already cuts the
member id out of it for `timber policy`.

## Goals / Non-Goals

**Goals:**

- A reader of a `Declared` event learns each channel's whole gate from
  the channel's row alone: whether it waits for an approval, who may
  give it, and each claim a move into it requires.
- A landing that changes only a channel's gate records the policy again.
- Each store already written opens and reads as written.

**Non-Goals:**

- A new event, a new table, a column or a version 2 of the schema.
- A reader of the gate inside timber. Every check still reads the policy
  from the landed revision (`the-policy-is-read-from-a-landed-revision`);
  the record admits no move.
- Any change to how a channel moves, who may sign a move, or what a
  check requires.

## Decisions

### 1. A channel's row carries its gate, and an installation's row none

`PolicyChannel` gains `policy`, `require` and `approvers` beside
`bound_to` and `after`, and so does each channel item of `Declared`.
An installation's row stays as it is. The gate of a deploy is the gate
of the channel that the installation follows
(`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`,
its table of promotions: a deploy's required checks are the channel's).
A manual installation follows the channel made for it, which takes its
installation's policy and approvers (channel-movement, "A made channel
takes its installation's policy"), and the channels in force include
it. So the installation's row names its channel, and that channel's row
names the gate.

Not taken: `policy` and `approvers` on the installation's row as well.
One fact would be written twice in one event, and a later writer could
let the two disagree.

### 2. `require` is every claim a move into the channel requires

A channel's `require` lists the claims each version requires, then the
channel's own, in the order a check judges them, so a channel's row is
its gate whole. A channel an `after` makes lists a report of each
installation it comes after among its own, as its policy answers them.
Each claim is recorded in the policy file's words: `kind`; `check`,
where it is a verdict's; `installation`, where it is a report's; and
`signers`, by the names the policy file gives them, empty where no
signer may make it. In the seam it is a new type, `PolicyClaim`, made
from a `RequiredClaim` by keeping those four. The artifacts a claim is
asked of are left out, since the claim's kind alone decides them
(policy-file, "Each required claim is answered with the artifacts it is
asked of").

Not taken:

- The claims each version requires as one list of the policy's own,
  beside the channels. A reader would join two lists to learn a
  channel's gate, and the event would hold a list of required checks
  that is no channel's.
- Each signer by its verifier or its root. The store holds records and
  digests alone (drive-store, "The store holds records and digests
  alone"), and the record says who signs, by the policy's name, where
  the landed policy says how a signer is verified.

### 3. `approvers` is the member id of each approver the channel names

A channel's `approvers` lists the member id of each approver its policy
names, in the order the policy names them: the text of the approver's
`verified_by` before `@` and its root's name. It is empty where a
manual channel names none, which any member that may claim a promotion
may then approve (`approver`), and for every auto channel, whose policy
names none. `NamedSigner` gains `member_id()`, which answers that id
for a signer listed under a root and none otherwise, and `members()` in
`commands/policy.rs` takes it in place of cutting the text itself.

Not taken:

- The approvers by their names in the policy file. The decision records
  member ids, which the cloud and every tool know; a name in the file is
  the repository's own word for one.
- The member id with its root's name. The root's name is the file's own
  word for a trust domain.
- Each member that may sign a person's move of a manual channel that
  names no approver. Who may claim a promotion is the signers' list, not
  the channel's gate, and the empty list already says any member.

### 4. Version 1 takes the three keys in place, none required

`schema/v1/Declared.schema.json`'s channel item gains:

- `policy`: a string, `auto` or `manual`;
- `require`: an array of objects, each closed, with `kind`, required, a
  string of the eleven claim kinds' names; `check` and `installation`,
  strings of one character or more; and `signers`, required, an array of
  strings of one character or more;
- `approvers`: an array of strings of one character or more.

None of the three is required, as `address` is not on an installation,
so an event written before reads as written. The generated Rust is what
weir writes from the schema again (`cli:schema-generated`). The keeper's
`declared()` writes all three for each channel, `require` and
`approvers` as empty arrays where there are none. `policy_of()` reads
an event's channel with no `policy` as one with no promotion policy, and
no `require` or `approvers` as none.

`kind` is an enum, not free text, so the event and its readers check
it, and the keeper maps each `ClaimKind` to it in a match with no
wildcard. A kind that timber adds then fails to compile until the schema
names it.

In the seam, `PolicyChannel`'s `policy` is `Option<PromotionPolicy>`,
none only for a channel read from an event written before. Its
`require` and `approvers` are lists that serde leaves out where empty
and reads as empty where missing.

Not taken:

- Version 2. Only beta releases carry version 1, which stays open to
  extension until a stable release carries it
  (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).
- The three keys required. Each `Declared` event a store holds would no
  longer check, and a person would clean them up by hand on each host
  and in the cloud's copy.

### 5. A policy from before is another policy, written once more

`declares_the_same` compares the channels whole, their gates among
them, so it needs no change. A policy read from an event written before
names no promotion policy, so it never declares the same as one made
now, and each repository's first publish after this change writes its
policy once more, with its gates. From then on a policy is written again
only where a channel's gate, binding or installations change, or an
installation's do.

### 6. The publish reads the gate's two answers at the landed revision

`DeclaredPolicy::of` takes, beside the channels and the installations,
the claims each version requires and a function that answers the policy
for a channel, and answers a `SeamResult<DeclaredPolicy>`. `policy()`
in the core reads the policy for acceptance once, an absent one
requiring no claim, and passes
`|channel| seams.policy.policy_for(revision, &Audience::Channel(channel))`.
Any other answer of either, an absent channel's among them, is the
publish's policy answer, and the keeper records nothing. The components
publish whatever the policy's answer, as they do now. The publish reads
the policy at the same landed revision that its channels come from, so
the two answers agree.

Not taken: the core asking the seam for each channel's gate in one new
call. The policy seam's answers already hold every part of the gate,
and a new call would give the profile and the fake a second way to
answer one fact.

### 7. The event keeps its name

The event stays `Declared`. Rule 3 of
`a-stores-gate-records-use-the-gates-words` names an event that sets a
policy, a member's or an agent's act with its setter in `by`, for its
subject and `PolicySet`. `Declared` records what a landed revision
declares, read from its file, and has no setter. A new name would also
leave each `Declared` event a store holds unread by its version's file.

## Risks / Trade-offs

- [The cloud reads `Declared` under its pin of version 1, which does not
  name the three keys] → Each event a store writes from now holds them,
  and the cloud refuses a push it does not speak
  (`a-refused-push-waits-on-its-copy-and-is-shown`) until its pin moves.
  The proposal names the cloud's change.
- [Each repository writes its policy once more at its next publish] →
  One event a repository, once.
- [A channel's `require` repeats the claims each version requires in
  each channel's row] → An event holds a few channels, and a landing
  that changes the acceptance changes each channel's gate, which a
  reader would otherwise work out.
- [The ledger's bolt names approvers by a principal's id under a pinned
  trust domain] → `member_id()` is the one place that cuts the id, so
  that bolt changes it there.
- [An older timber, whose version 1 names none of the three keys,
  refuses a `Declared` event that this change writes, on a host whose
  copy of the drive's store syncs it] → Only beta releases carry version
  1, as when `address` joined it; each host of a drive takes the release
  that writes the keys.

## Migration Plan

No step by hand. Each store opens as it is, and each repository's next
publish records its policy with each channel's gate.
