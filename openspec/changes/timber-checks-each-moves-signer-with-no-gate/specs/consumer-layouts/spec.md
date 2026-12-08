## ADDED Requirements

### Requirement: The given where neither writes a layout policy requires a counted move
Where the consumer writes no layout policy and no layout-policy claim on
the version's index counts, the version SHALL be judged under the given
policy for a layout: a promotion by the signers the consumer's file lets
claim one (C.10, 116), else, where it names none or has no policy file,
through the host's trusted signers (118), never by one the file lets
claim provenance alone. A version SHALL thus be held only once a
counted move reached it, and never with no policy (core.17).

#### Scenario: A consumer with no layout line, and no publisher's
- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs, among versions whose indexes carry no layout-policy claim, one whose index carries a promotion by `ci` and one whose index carries none
- **THEN** the first is held under the given at the consumer's revision, and the other is refused naming the promotion as the claim found wanting

#### Scenario: No policy file and no publisher's
- **WHEN** a consumer with no policy file, on a host that trusts `ci`, syncs a version whose index carries no layout-policy claim and a promotion by `ci`
- **THEN** the version is held under the given, and the answer and the record name the given with no revision

#### Scenario: A host reads what it moved itself
- **WHEN** a consumer with no policy file syncs on a host whose bindings file names `[signing]` for the signer `laptop` and no `[trust]`, a version whose index carries a promotion by `laptop`
- **THEN** the version is held under the given, read through the host's own signer

#### Scenario: One publisher in the file is no reader's promoter
- **WHEN** a consumer whose file names one signer, `laptop`, for provenance, none for promotion and no layout line, on a host whose own signer is `box`, syncs a version whose index carries a promotion by `laptop` and one whose index carries a promotion by `box`
- **THEN** the version `box` moved is held under the given at the consumer's revision, and the other is refused naming the promotion, checked against the host's trusted signers and not `laptop`

#### Scenario: An acceptance and no promotion
- **WHEN** a consumer with no policy file, on a host that trusts `gate`, syncs a version whose index carries no layout-policy claim, an acceptance by `gate` and no promotion
- **THEN** the version is refused naming the promotion as the claim found wanting, and the acceptance stays attached and counts for nothing

#### Scenario: A host that trusts no signer
- **WHEN** a consumer with no policy file syncs on a host whose bindings file names no `[signing]` and no `[trust]`
- **THEN** every version the store names is refused naming the promotion with no signer checked, and the layout holds none

## MODIFIED Requirements

### Requirement: The consumer's own layout line at its landed revision
Where the consuming repository's policy file at the landed revision sync
runs for writes a policy for layouts, every version of every layout of
the checkout SHALL be judged under it, read once per sync and never from
the checkout (113, 65, core.22).

#### Scenario: The policy read at the landed revision
- **WHEN** a checkout whose working tree changes the policy file is synced for a landed revision whose layout line requires a claim the working tree's does not
- **THEN** the policy was asked at the landed revision, and a version lacking that claim is refused

#### Scenario: The consumer's line over the publisher's
- **WHEN** a consumer whose file writes a layout line requiring provenance syncs a version whose index carries a layout-policy claim requiring a promotion, by a signer the consumer reads one through
- **THEN** the version is judged under the consumer's own line, and the answer and the record name it at the consumer's revision

### Requirement: A consumer whose file names signers reads under its file alone
A consumer whose policy file names signers SHALL read under its file
alone: every claim it reads, the publisher's layout-policy claim and
each claim a policy requires among them, SHALL count only through the
signers its file names that may make that claim, verified by the keys
its file names (C.10, 116, core.7).

#### Scenario: The file's signers alone
- **WHEN** a consumer whose file names `ci` for promotion and writes no layout line, on a host that trusts `box`, syncs a version whose index carries a promotion by `box` alone
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `ci` alone

### Requirement: A claim the file names no signer for is read through the host's trust
For a claim its file names no signer for, and for every claim where it
has no policy file, a consumer SHALL read through the host's trusted
signers: the host's own signer and the signers its bindings name, each
allowed that one claim, so a host consumes what it published itself
(C.10, 118).

#### Scenario: A claim the file names no signer for
- **WHEN** a consumer whose file names `curator` for layout policies and no signer for provenance, on a host that trusts `box` alone, syncs a version whose index carries `curator`'s layout-policy claim requiring provenance by `laptop` or `box`, and whose artifact carries a provenance by `laptop` alone
- **THEN** the version is judged under the publisher's policy and refused naming provenance as the claim found wanting, checked against `box` alone

### Requirement: The publisher's policy where the consumer writes none
Where the consuming repository writes no layout policy, with no policy
file or a file with no layout line alike, each version SHALL be judged
under the publisher's policy for layouts, read from the layout-policy
claim on its index (113). Only such a claim by a signer the consumer
reads layout-policy claims through SHALL count; any other is kept,
never counted (C.10, 118, 9). Two counted claims of different content
SHALL be unreadable, naming both, neither chosen.

#### Scenario: Judged under the publisher's policy
- **WHEN** a consumer with no policy file, on a host that trusts the signer `ci`, syncs a version whose index carries a layout-policy claim by `ci` requiring a promotion by `ci`, and a promotion by `ci`
- **THEN** the version is held, and the answer and the record say it was judged under the publisher's policy at the revision the claim names

#### Scenario: A consumer file with no layout line
- **WHEN** a consumer whose file names `ci` for promotion, no signer for layout policies and no layout line, on a host that trusts `ci`, syncs a version whose index carries a layout-policy claim by `ci`
- **THEN** the version is judged under the publisher's policy, not the consumer's given

#### Scenario: A publisher's policy the host does not trust
- **WHEN** a consumer with no policy file syncs a version whose only layout-policy claim was made by a signer the host's bindings do not trust
- **THEN** the claim is not counted and stays attached, and the version is judged under the given

#### Scenario: Two publisher's policies on one index
- **WHEN** a version's index carries two layout-policy claims of different content, each by a signer the consumer reads one through
- **THEN** that version is answered unreadable naming both claims, and it is not held

### Requirement: A publisher's required claim counts through a signer the consumer reads it through
Each claim the publisher's policy requires SHALL count only through a
signer that policy names and the consumer reads that claim through too,
its file's signers for it, else the host's trusted signers, verified by
the key the consumer reads it by (C.10, core.7).

#### Scenario: A required claim by a signer the host does not trust
- **WHEN** a consumer with no policy file, on a host that trusts `ci` alone, syncs a version whose counted publisher's policy requires a promotion by `ci` or `box`, and the only promotion is by `box`
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `ci` alone

### Requirement: Only versions whose claims satisfy the policy are held
A version SHALL be held only when, for each claim the policy requires,
in the policy's order, a claim attached to the version's index or to the
artifact counts: made by a signer the policy names for that claim and
allowed its kind and check (47, 9, 116, core.7). A claim by an expired
signer SHALL count and be reported expired
(81, a-lapsed-signers-signature-is-made-and-expired).

#### Scenario: Every required claim counts
- **WHEN** the policy requires a promotion by `ci` and provenance by the build host's signer, and the index carries the one and the artifact the other, each by its named signer
- **THEN** the version is held

#### Scenario: A claim by a signer the policy does not name
- **WHEN** the only promotion on a version's index is by a signer the policy does not name
- **THEN** the version is not held, and the claim stays attached as it was

### Requirement: A refused version is answered naming the claim found wanting
A version the policy refuses SHALL be answered to whoever ran sync,
naming the version, its index's digest, the first required claim in
the policy's order that no attached claim satisfies, and the signers
checked (99, 58). A version held by an earlier sync and refused now
SHALL leave the layout (47).

#### Scenario: A version that fails the policy
- **WHEN** a pinned version lacks the promotion the policy requires first and carries the provenance it requires second
- **THEN** the answer names the version, the index, the promotion as the claim found wanting and the signers it was checked against, and the layout does not hold the version

#### Scenario: A version refused after it was held
- **WHEN** a layout holds a version and the consumer's policy, landed since, requires a claim the version lacks, and the checkout is synced again
- **THEN** the version is answered refused and the layout no longer holds it

## REMOVED Requirements

### Requirement: The given where neither writes a layout policy

**Reason**: timber signs no acceptance, so the given policy for a layout requires a promotion, which a counted move attaches, read through the consumer file's signers that may claim one, else the host's trusted signers (a-channel-move-is-signed-by-whoever-makes-it).
**Migration**: consumer-layouts, "The given where neither writes a layout policy requires a counted move"; the policy file answers the given as policy-file, "The given policy for a layout admits what a counted move reached", says. A version that carries an acceptance and no promotion is refused under it.
