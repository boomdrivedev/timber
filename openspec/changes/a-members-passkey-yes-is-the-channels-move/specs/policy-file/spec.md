# Spec Delta

## ADDED Requirements

### Requirement: A root is named by a file the repository holds

Each `[roots.<name>]` table SHALL name one trusted root by
`trusted_root`, the path of a file in the repository, relative to its
top, in Sigstore's trusted root form. The profile SHALL read that file
at the revision it reads the policy file at, never from a checkout
(143, `the-policy-is-read-from-a-landed-revision`).

#### Scenario: The account's root named

- **WHEN** the file at a revision holds `[roots.acme]` with `trusted_root = ".config/timber/roots/acme.json"`, and that revision holds the file
- **THEN** each member listed under `acme` is handed with that file's root, as the revision holds it

#### Scenario: A root changed in the checkout alone

- **WHEN** the checkout's `.config/timber/roots/acme.json` differs from the one the landed revision holds
- **THEN** each member listed under `acme` is handed with the landed revision's root

### Requirement: A root table that cannot be read is unreadable

A `[roots.<name>]` table naming no `trusted_root`, a key besides it, a
value that is not a path inside the repository, or a file the revision
does not hold or that does not parse as a trusted root, SHALL make the
policy unreadable naming the file, the revision and the table, with the
parser's words where it read one (58, 59).

#### Scenario: A root file the revision lacks

- **WHEN** `[roots.acme]` names `.config/timber/roots/acme.json`, and the revision read holds no such file
- **THEN** the policy is unreadable naming the file, the revision, `[roots.acme]` and the path

#### Scenario: A path outside the repository

- **WHEN** `[roots.acme]` names `trusted_root = "../acme.json"`
- **THEN** the policy is unreadable naming `[roots.acme]`, saying the path leaves the repository

### Requirement: A member is listed under a root

A `[signers.<name>]` table MAY list a member by `passkey`, the member id
the root's authority certifies, then `@`, then the name of a
`[roots]` table, and the profile SHALL hand that signer with the root
the table names (143). A `passkey` value with no `@`, or naming a root
no `[roots]` table holds, SHALL make the policy unreadable naming the
signer's table.

#### Scenario: A member listed

- **WHEN** `[signers.chuck]` names `passkey = "mbr_7Q2@acme"` and `kinds = ["promotion"]`, and `[roots.acme]` names a root
- **THEN** the policy names a signer `chuck`, verified by `mbr_7Q2@acme` under `acme`'s root, who may claim a promotion

#### Scenario: A member under a root no table names

- **WHEN** `[signers.chuck]` names `passkey = "mbr_7Q2@other"`, and the file holds no `[roots.other]`
- **THEN** the policy is unreadable naming `[signers.chuck]` and `other`

### Requirement: An approver that is no member is unreadable

A name in `approvers`, under a channel's table or a manual
environment's, whose `[signers]` table lists no member under a root
SHALL make the channels unreadable naming the table and the name, since
a person's move counts only through a member's passkey
(`only-the-gate-accepts-or-promotes`).

#### Scenario: A host key as an approver

- **WHEN** `[signers.desk]` names `ssh = "ssh-ed25519 AAAA… desk@laptop"` and `kinds = ["promotion"]`, and `[channels.stable]` names `approvers = ["desk"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `desk`, saying an approver is a member listed by `passkey`

#### Scenario: A manual environment's approver by a key service

- **WHEN** `[signers.ops]` names a KMS key ARN and `kinds = ["promotion"]`, and the manual environment `prod` names `approvers = ["ops"]`
- **THEN** the channels are unreadable naming `[environments.prod]` and `ops`

## MODIFIED Requirements

### Requirement: approvers names who may ask

A channel's table MAY name `approvers`, a list of members by their
names in `[signers]`, and the policy for the channel SHALL answer them
as the signers that may sign a person's move of it; for a channel a
manual environment makes, the policy SHALL answer the `approvers` the
environment's table names; where neither names `approvers`, the policy
SHALL answer none named, with each member `[signers]` lets claim a
promotion as one that may sign a person's move (C.10).

#### Scenario: Approvers under a given

- **WHEN** `[signers.ci]` names a workflow and `[signers.chuck]` and `[signers.dana]` each a member under `acme`, each with kinds `promotion`, and `[channels.stable]` names `approvers = ["chuck"]`
- **THEN** the policy for `stable` names `chuck` as the one signer that may sign a person's move, and its promoters are `ci` alone

#### Scenario: No approvers named

- **WHEN** `[signers.ci]` names a workflow and `[signers.chuck]` and `[signers.dana]` each a member under `acme`, each with kinds `promotion`, and `[channels.stable]` names no `approvers`
- **THEN** the policy for `stable` answers that it names no approvers, and `chuck` and `dana` as the signers that may sign a person's move, never `ci` and never as approvers it names

#### Scenario: No member listed

- **WHEN** `[signers.ci]` names kinds `promotion` and the file lists no member
- **THEN** the policy for `stable` answers that it names no approvers, and no signer that may sign a person's move

#### Scenario: An approver no table names

- **WHEN** `[channels.stable]` names `approvers = ["nobody"]` and `[signers]` holds no `nobody`
- **THEN** the channels are unreadable naming `[channels.stable]` and `nobody`

### Requirement: A given or made channel's policy is its line, promoted by the file's promoters

The policy for a given channel in force, or one an environment's words
make, SHALL require the claims a line under it names, in order, then,
for one an `after` makes, its environments' reports, and nothing else;
and SHALL name as its promoters every signer but a member that
`[signers]` lets claim a promotion, whatever the line names (C.10). A
hand-declared channel's promoters SHALL be the signers but members its
`require` names that may claim one.

#### Scenario: beta with no line

- **WHEN** `[signers.ci]` names kinds `promotion`, `[signers.laptop]` kinds `provenance`, and no `[channels]`
- **THEN** the policy for `beta` requires no claim and names `ci` as its one promoter

#### Scenario: A member is no promoter

- **WHEN** `[signers.ci]` names kinds `promotion`, and `[signers.chuck]` lists a member under `acme` with kinds `promotion`
- **THEN** the policy for `beta` names `ci` as its one promoter, and `chuck` as one that may sign a person's move of `stable`

#### Scenario: A hand-declared channel's promoters

- **WHEN** `[channels.edge]` requires a provenance from `laptop`, a signer of kinds `provenance`, and `[signers.release]` with kinds `promotion` is named in its `require`
- **THEN** the policy for `edge` names `release` as its one promoter

#### Scenario: A given's line naming another signer

- **WHEN** `[signers.ci]` names kinds `promotion`, `[signers.box]` kinds `rebuild` alone, and `[channels.stable]` requires a rebuild from `box`
- **THEN** the policy for `stable` requires that rebuild alone, and names `ci` alone as its promoter

#### Scenario: A made channel's promoters

- **WHEN** `[signers.ci]` and `[signers.desk]` each name a key and kinds `promotion`, and the manual environment `prod` names `stable`
- **THEN** the policy for `prod` requires no claim and names `ci` and `desk` as its promoters
