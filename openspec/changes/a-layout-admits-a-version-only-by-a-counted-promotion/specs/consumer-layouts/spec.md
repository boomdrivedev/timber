## ADDED Requirements

### Requirement: A layout counts a `ci` promotion only from a run on its governed branch

A promotion naming `ci` SHALL count toward a promotion that a layout's
policy requires only where the signer seam tells its signature as made
by a signer the required claim names, in a CI job's run on the layout's
governed branch: the branch that landed the revision its sync, or its
render on a miss, runs for. One made in no run, as a key's is, or in a
run on another branch or on no branch, SHALL count for nothing (47,
`a-given-layout-admits-what-a-counted-move-reached`).

#### Scenario: main's workflow moved the version

- **WHEN** a consumer whose file names `main` for promotion and holds no layout line syncs for `main` a version whose index carries a promotion by `main` naming `ci`, made in a run on `main`, and each artifact of whose index carries `main`'s provenance made in a run on `main` at the version's revision
- **THEN** the version is held under the given at the consumer's revision

#### Scenario: A host key's move

- **WHEN** a consumer whose file names `laptop`, listed by a host key, for promotion and holds no layout line syncs a version whose index carries one promotion, by `laptop`, naming `ci` and made in no run
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `laptop`, its words saying `laptop`'s move was made in no run, and the layout does not hold the version

#### Scenario: A promoter's run on another branch

- **WHEN** a consumer whose file names `main` for promotion syncs for `main` a version whose one promotion, by `main`, names `ci` and was made in a run on `dev`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the run on `dev` and the branch `main`

#### Scenario: A consumer whose governed branch is another

- **WHEN** a consumer whose file names `main` for promotion syncs for `trunk` a version whose one promotion, by `main`, names `ci` and was made in a run on `main`, with the version's build record on `main`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the run on `main` and the branch `trunk`

### Requirement: A layout counts a `ci` promotion only on the version's build record

A promotion naming `ci` that counts by its signer and its run SHALL
count toward the required promotion only where each artifact the
version's index names carries a provenance of the revision the
promotion names, made by a signer the required claim names, in a run on
the layout's governed branch at that revision. The first artifact
wanting, in the index's order, SHALL leave it counting for nothing (47,
13, `a-policys-move-counts-only-from-mains-workflow-for-a-version-it-built`).

#### Scenario: A version built on a laptop

- **WHEN** a consumer whose file names `main` for promotion syncs for `main` a version whose index carries a promotion by `main` naming `ci`, made in a run on `main`, and whose artifacts carry provenance by `laptop`, a host key, alone
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the first artifact, the branch `main`, the revision the promotion names and that no provenance made in a run is found

#### Scenario: The notes without the build record

- **WHEN** the same promotion's version has outputs that each carry `main`'s provenance made in a run on `main` at its revision, and notes that carry `laptop`'s provenance alone
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the notes

#### Scenario: A build record made at another revision

- **WHEN** the same promotion's version has a first artifact whose provenance by `main` was made in a run on `main` at a revision other than the one the promotion names
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the first artifact and the run it was made in

### Requirement: A layout counts a `person` promotion only by a member's signature

A promotion naming `person` SHALL count toward a promotion that a
layout's policy requires only where the signer seam tells its signature
as made by a member, through a signer the required claim names, in no
CI job's run, and SHALL ask no build record of the version. One made by
a host key, a key service's key or a workflow identity, or in a run,
SHALL count for nothing (47, `offering-is-never-trusting`,
`a-given-layout-admits-what-a-counted-move-reached`).

#### Scenario: A member's move

- **WHEN** a consumer whose file names `chuck`, a member under `acme`, for promotion and holds no layout line syncs a version whose index carries a promotion naming `person` that `chuck` signed, and whose artifacts carry no provenance made in a run
- **THEN** the version is held under the given at the consumer's revision, and the store was asked for the claims of no artifact but the pinned one

#### Scenario: A person's move by a host key

- **WHEN** a consumer whose file names `desk`, listed by a host key, for promotion and holds no layout line syncs a version whose one promotion names `person` and was signed by `desk`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming `desk` and that a person's move is signed by a member

#### Scenario: A member's signature told as made in a run

- **WHEN** a consumer whose file names `chuck`, a member under `acme`, for promotion syncs a version whose one promotion names `person` and was signed by `chuck`, which the signer seam tells as made in a run on `main`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming `chuck` and the run

### Requirement: A promotion that counts for nothing is named beside the refusal

Where a version's required promotion is wanting, the refusal SHALL name
the promotion as the claim found wanting and the signers checked, and
its words SHALL name each promotion about the index that counted for
nothing for its kind, its member, its run or its build record, and why,
in the words the check of a move refuses it with (99, 58). A promotion
by a signer the required claim does not name SHALL count for nothing
and go unnamed.

#### Scenario: Two promotions, each counting for nothing

- **WHEN** a consumer whose file names `main` and `chuck`, a member under `acme`, for promotion syncs a version whose index carries a promotion by `main` naming `ci` made in no run and one naming `person` that `chuck` signed, which the signer seam tells as made in a run on `main`
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `main` and `chuck`, and its words name both promotions, the first as made in no run and the second as made in the run

#### Scenario: A promotion by a signer the claim does not name

- **WHEN** a consumer whose file names `main` for promotion syncs a version whose one promotion, by `box`, names `ci` and was made in no run
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `main`, and its words name no promotion

## MODIFIED Requirements

### Requirement: The publisher's policy where the consumer writes none
Where the consuming repository writes no layout policy, with no policy
file or a file with no layout line alike, each version SHALL be judged
under the publisher's policy for layouts, read from the layout-policy
claim on its index (113). Only such a claim by a signer the consumer
reads layout-policy claims through SHALL count; any other is kept,
never counted (C.10, 118, 9). Two counted claims of different content
SHALL be unreadable, naming both, neither chosen.

#### Scenario: Judged under the publisher's policy
- **WHEN** a consumer with no policy file, on a host that trusts the signer `ci`, syncs a version whose index carries a layout-policy claim by `ci` requiring a promotion by `ci`, and a promotion by `ci` that counts as its move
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

### Requirement: Only versions whose claims satisfy the policy are held
A version SHALL be held only when, for each claim the policy requires,
in the policy's order, a claim attached to the version's index or to the
artifact counts: made by a signer the policy names for that claim and
allowed its kind and check (47, 9, 116, core.7). A claim by an expired
signer SHALL count and be reported expired
(81, a-lapsed-signers-signature-is-made-and-expired).

#### Scenario: Every required claim counts
- **WHEN** the policy requires a promotion by `ci` and provenance by the build host's signer, and the index carries a promotion by `ci` that counts as its move and the artifact the build host's signer's provenance
- **THEN** the version is held

#### Scenario: A claim by a signer the policy does not name
- **WHEN** the only promotion on a version's index is by a signer the policy does not name
- **THEN** the version is not held, and the claim stays attached as it was

### Requirement: The given where neither writes a layout policy requires a counted move
Where the consumer writes no layout policy and no layout-policy claim on
the version's index counts, the version SHALL be judged under the given
policy for a layout: a promotion by the signers the consumer's file lets
claim one (C.10, 116), else, where it names none or has no policy file,
through the host's trusted signers (118), never by one the file lets
claim provenance alone. A version SHALL thus be held only once a
counted move reached it, and never with no policy (core.17).

#### Scenario: A consumer with no layout line, and no publisher's
- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs, among versions whose indexes carry no layout-policy claim, one whose index carries a promotion by `ci` that counts as its move and one whose index carries none
- **THEN** the first is held under the given at the consumer's revision, and the other is refused naming the promotion as the claim found wanting

#### Scenario: No policy file and no publisher's
- **WHEN** a consumer with no policy file, on a host that trusts `ci`, syncs a version whose index carries no layout-policy claim and a promotion by `ci` that counts as its move
- **THEN** the version is held under the given, and the answer and the record name the given with no revision

#### Scenario: A host reads what it moved itself
- **WHEN** a consumer with no policy file syncs for `main` in a CI job whose bindings file names `[signing]` for the signer `main` by main's workflow identity and no `[trust]`, a version whose index carries a promotion by `main` naming `ci`, made in a run on `main`, each artifact of whose index carries `main`'s provenance made in a run on `main` at the version's revision
- **THEN** the version is held under the given, read through the host's own signer

#### Scenario: A host's own key moves nothing a layout admits
- **WHEN** a consumer with no policy file syncs on a host whose bindings file names `[signing]` for the signer `laptop` by a host key and no `[trust]`, a version whose index carries a promotion by `laptop` naming `ci`
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `laptop`, its words saying `laptop`'s move was made in no run

#### Scenario: One publisher in the file is no reader's promoter
- **WHEN** a consumer whose file names one signer, `laptop`, for provenance, none for promotion and no layout line, on a host whose own signer is `box`, syncs a version whose index carries a promotion by `laptop` and one whose index carries a promotion by `box` that counts as its move
- **THEN** the version `box` moved is held under the given at the consumer's revision, and the other is refused naming the promotion, checked against the host's trusted signers and not `laptop`

#### Scenario: An acceptance and no promotion
- **WHEN** a consumer with no policy file, on a host that trusts `gate`, syncs a version whose index carries no layout-policy claim, an acceptance by `gate` and no promotion
- **THEN** the version is refused naming the promotion as the claim found wanting, and the acceptance stays attached and counts for nothing

#### Scenario: A host that trusts no signer
- **WHEN** a consumer with no policy file syncs on a host whose bindings file names no `[signing]` and no `[trust]`
- **THEN** every version the store names is refused naming the promotion with no signer checked, and the layout holds none

### Requirement: A promotion that names no asker's kind admits no version

A promotion attached to a version's index SHALL count toward a promotion
the policy requires only where its body is a promotion's, about that
index, and names its asker's kind, `ci` or `person`, before its
signature is told (`move-checks`, `offering-is-never-trusting`). A
version that no other promotion satisfies SHALL be refused naming the
promotion as the claim found wanting, its words naming each promotion
that names no kind.

#### Scenario: A promotion that names no asker's kind

- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs a version whose index carries no layout-policy claim and one promotion by `ci`, whose body names no asker's kind
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `ci`, its words name that promotion's claim and that it names no asker's kind, and the layout does not hold the version

#### Scenario: A promotion that names its asker's kind

- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs for `main` a version whose index carries no layout-policy claim and one promotion by `ci`, whose body names `ci` as its asker's kind, made in a run on `main`, each artifact of whose index carries `ci`'s provenance made in a run on `main` at the version's revision
- **THEN** the version is held under the given at the consumer's revision

#### Scenario: A claim of the promotion's kind whose body is no promotion's

- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs a version whose index carries a claim of the promotion's kind by `ci` whose body is not a promotion's
- **THEN** the version is refused naming the promotion as the claim found wanting, and the claim stays attached as it was
