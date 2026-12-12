# Proposal

## Why

timber counts a person's move of a channel only through a member that the
channel's policy lists as an approver, under a root that the policy names.
timber reads that policy from the landed head. So a commit that lands can
add an approver, or replace a root file, and no person signs that change.
A replaced root lets whoever holds it sign a move as a person. The decision
`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`
closes this gap. A change to a channel's approvers, or to their roots,
counts only once an approver that the counted policy already lists signs
it. timber checks this with no cloud.

Sources:
`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it@1452dbd57da6`,
with `a-members-signature-is-a-sigstore-bundle-with-its-passkey-assertion@51c297af6362`,
`another-systems-root-counts-only-where-the-policy-names-it@c505f0a12869`,
`a-yes-that-moves-a-channel-is-the-members-signed-ask@9f825e265319`,
`a-persons-move-is-asked-then-recorded-as-its-member-signed-it@aae4b8f8b5a2`,
`the-policy-is-read-from-a-landed-revision@eb34397cb996`,
`timbers-records-are-events-of-its-store-for-each-drive@233a48d14ae4` and
`timber-signs-under-the-public-catalogue-of-claim-kinds@5acc700ad2ba`.

## What Changes

- **The counted policy of a channel.** Each check of a person's move
  counts it through the approvers of the channel's counted policy, not
  through the approvers of the landed head. The counted policy starts at
  the repository's first policy, which is the oldest revision on the
  branch's first-parent line whose policy lets a member claim a
  promotion. That policy counts as it lands. A later policy becomes the
  counted policy of a channel when its approvers of that channel are the
  same as the counted approvers, or when a member among the counted
  approvers signs it. Each other part of the policy counts as it lands.
- **A change that waits.** If the head's approvers of a channel differ
  from the counted approvers, that change waits for a signature. Each check
  of a person's move of that channel names the change. The ask's answer,
  the record's answer and the apply's answer name it. A refusal of a signer
  who is an approver at the head alone names it too.
- **A signed policy.** A member signs a change of the policy as they sign a
  move. The member signs a claim of timber's own kind, `policy_change`. Its
  subject is the digest of the policy file at a landed revision, and its
  body names each root file of that policy with its digest. The public
  catalogue holds no kind for it.
- **The keeper holds each signed policy.** Each signed policy is held as a
  `v1.PolicySigned` event of timber's store, beside the moves, with its
  envelope whole. Each check reads the signed policies through the keeper
  and calls no service.
- **`timber policy` shows the counted approvers.** For each channel,
  `timber policy` shows the counted approvers. It also shows each change
  that waits: what the change adds, removes or changes, who may sign it,
  and, with `--json`, the statement to sign.
  `timber policy --signed <bundle>` records a member's signed policy. It
  refuses a signed policy that would count for no channel.
- **The policy seam answers what a signature is over.** The policy seam
  answers the policy file's digest at a revision, each root with its path
  and its digest, and the members that the policy lets claim a promotion.
  It also answers the repository's first policy, reached from a revision.
- **`verify` of an export checks each signed policy's step.** For each
  `v1.PolicySigned` event, `verify` checks the step's digests and claim,
  and tells its signature as it tells the signature of every step.
- **The policy file refuses `policy_change` in `kinds` and `require`.** No
  signer's `kinds` and no `require` names `policy_change`. The policy file
  refuses it as it refuses `acceptance`.
- **Rules proposed to Boom.** The choices this change makes: what the
  repository's first policy is, the order in which signed policies count,
  the form of the claim and its event, and the commands.

Out of scope, each waiting on a later change:

- timber.dev's page that shows a change that waits and signs it with a
  passkey, and boomdrive.dev's page that composes it. These are
  boomdrive-cloud's units. That unit needs timber's store to record each
  change that waits, so that the cloud reads the change without reading a
  repository. That record is a change of its own, made with the page. No
  plan holds it yet.
- Telling a member's signature in `verify` of an export, for a person's
  move and for a signed policy alike. This waits on an export's trusted
  root that names roots, and on the passkey profile in `timber-verify`. It
  is a change of its own, which no plan holds yet.
- A layout's admission of a person's promotion through the counted
  approvers. A layout counts a promotion through the signers that its own
  layout policy names, not through a channel's approvers. This is a change
  of its own, which no plan holds yet.
- `timber status` naming a change that waits. Status reaches no signer
  (`a-read-of-what-timber-holds-reaches-no-signer-and-no-target`).
  `timber policy` names the change.
- The page's warning for a channel with fewer than two approvers who can
  sign. This is the cloud's page, with the first item of this list.

## Capabilities

### New Capabilities

- `counted-policy`: the counted policy of a channel. This covers the
  repository's first policy, the signed policies that move the counted
  policy on, a change that waits and its statement, and the record of a
  signed policy.

### Modified Capabilities

- `seam-contracts`: the `policy_change` kind and its body; the policy's
  answers of a revision's digests and members, and of the first policy;
  the keeper's record and answer of signed policies; the refusals of a
  signed policy; a person's refusal that names the change that waits.
- `seam-fakes`: the fake policy answers the digests, the members and the
  first policy that a test sets; the fake keeper keeps signed policies.
- `policy-file`: the profile answers the policy's digests, its members and
  the first policy along the first-parent line; `policy_change` is no
  kind that a signer claims or that a require names.
- `move-checks`: a person's move counts through the counted approvers, and
  a check names a change that waits.
- `promotion`: the ask and the record count through the counted approvers
  and name a change that waits; so does the walk of an attached chain.
- `installation-apply`: apply counts the head's person's move through the
  counted approvers, and its answer names a change that waits.
- `drive-store`: the `v1.PolicySigned` event, its permission and its
  table.
- `command-line`: `timber policy` shows the counted approvers and each
  change that waits; `--signed` records a signed policy; the binding of
  both.
- `export-verification`: a signed policy's step.
- `conformance-suite`: the keeper's group holds signed policies; the
  counted policy over the fakes; the policy group's digests and first
  policy.

## Impact

- `timber-seams`: `ClaimKind::PolicyChange`, `SignedOver`, `RootFile`,
  `Policy::signed_over` and `Policy::first_counted`, `SignedPolicy`,
  `Record::SignedPolicy`, `Ledger::signed_policies`, `Act::Policy`, new
  refusals, and `NotApprover` naming the change that waits.
- `timber-core`: a new module, `counted.rs`, that works out each channel's
  counted policy, and `History`'s test of one revision after another;
  `check.rs`, `ledger.rs` and `apply.rs` count a person's move through it;
  the record of a signed policy.
- `timber`: the policy file profile's digests, members and first policy;
  `schema/v1/PolicySigned.schema.json`, its generated Rust, the
  `signed_policies` table, the keeper's record and read, and the serving
  process's protocol version 5; `timber policy` and `--signed`.
- `timber-verify`: the `v1.PolicySigned` step of an export.
- `timber-fakes` and `timber-conformance`: the fakes' answers and the
  groups' scenarios.
- `site/`: the policy's and the signers' pages say how a change of the
  approvers counts and how a member signs it.
- Hosts: a serving process of protocol version 4 answers no command of
  this change until it starts again.
