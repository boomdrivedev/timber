# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A layout counts a `ci` promotion only from a run on its governed branch`
- TO: `### Requirement: A layout counts a `ci` promotion by an executor that its policy names`

## MODIFIED Requirements

### Requirement: A layout counts a `ci` promotion by an executor that its policy names

A promotion naming `ci` SHALL count toward a promotion that a layout's policy
requires only where a signer that the required claim names made it: by a key
that is listed, or by a workflow in a run on the layout's governed branch, the
branch that its sync, or its render on a miss, runs for. A
workflow's made in no run or on another branch SHALL count for nothing (47,
`a-given-layout-admits-what-a-counted-move-reached`).

#### Scenario: main's workflow moved the version

- **WHEN** a consumer whose file names `main` for promotion and holds no layout line syncs for `main` a version whose index carries a promotion by `main` naming `ci`, made in a run on `main`, and each artifact of whose index carries `main`'s provenance made in a run on `main` at the version's revision
- **THEN** the version is held under the given at the consumer's revision

#### Scenario: A host key's move

- **WHEN** a consumer whose file names `laptop`, listed by a host key, for promotion and holds no layout line syncs for `main` a version of its own repository, whose revision landed on `main`, whose index carries one promotion, by `laptop`, naming `ci`, and each artifact of whose index carries `laptop`'s provenance of the revision that the promotion names
- **THEN** the version is held under the given at the consumer's revision

#### Scenario: A host key that the file does not name

- **WHEN** the same version's consumer names `main`, a workflow, for promotion and no other signer
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `main`, and its words name no promotion

#### Scenario: A promoter's run on another branch

- **WHEN** a consumer whose file names `main` for promotion syncs for `main` a version whose one promotion, by `main`, names `ci` and was made in a run on `dev`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the run on `dev` and the branch `main`

#### Scenario: A consumer whose governed branch is another

- **WHEN** a consumer whose file names `main` for promotion syncs for `trunk` a version whose one promotion, by `main`, names `ci` and was made in a run on `main`, with the version's build record on `main`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the run on `main` and the branch `trunk`

### Requirement: A layout counts a `ci` promotion only on the version's build record

A promotion naming `ci` that counts by its signer SHALL count toward the
required promotion only where each artifact the version's index names carries a
provenance of the revision the promotion names, made by a signer the required
claim names: by a key that is listed, or by a workflow in a run on the
layout's governed branch at that revision. The first artifact wanting, in the
index's order, SHALL leave it counting for nothing (47, 13).

#### Scenario: A version built on a laptop

- **WHEN** a consumer whose file names `main` for promotion syncs for `main` a version whose index carries a promotion by `main` naming `ci`, made in a run on `main`, and whose artifacts carry provenance by `laptop`, a host key, alone
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the first artifact, the branch `main`, the revision the promotion names and that no provenance made in a run is found

#### Scenario: The notes without the build record

- **WHEN** the same promotion's version has outputs that each carry `main`'s provenance made in a run on `main` at its revision, and notes that carry `laptop`'s provenance alone
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the notes

#### Scenario: A build record made at another revision

- **WHEN** the same promotion's version has a first artifact whose provenance by `main` was made in a run on `main` at a revision other than the one the promotion names
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the first artifact and the run it was made in

## REMOVED Requirements

### Requirement: The given where neither writes a layout policy requires a counted move

**Reason**: Its scenario of a host's own key held that such a key's move admits nothing. A listed key's move counts in a layout of the version's own repository (`a-layout-counts-a-move-on-the-branch-its-sync-runs-for`).

**Migration**: The requirement "A version is judged under the given where neither writes a layout policy" holds the rest of it unchanged.

## ADDED Requirements

### Requirement: A version is judged under the given where neither writes a layout policy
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

#### Scenario: A host's own key moves what a layout admits
- **WHEN** a consumer with no policy file syncs on a host whose bindings file names `[signing]` for the signer `laptop` by a host key and no `[trust]`, a version of its own repository, whose revision landed on the branch it syncs for, whose index carries a promotion by `laptop` naming `ci`, each artifact of whose index carries `laptop`'s provenance of the version's revision
- **THEN** the version is held under the given, read through the host's own signer

#### Scenario: One publisher in the file is no reader's promoter
- **WHEN** a consumer whose file names one signer, `laptop`, for provenance, none for promotion and no layout line, on a host whose own signer is `box`, syncs a version whose index carries a promotion by `laptop` and one whose index carries a promotion by `box` that counts as its move
- **THEN** the version `box` moved is held under the given at the consumer's revision, and the other is refused naming the promotion, checked against the host's trusted signers and not `laptop`

#### Scenario: An acceptance and no promotion
- **WHEN** a consumer with no policy file, on a host that trusts `gate`, syncs a version whose index carries no layout-policy claim, an acceptance by `gate` and no promotion
- **THEN** the version is refused naming the promotion as the claim found wanting, and the acceptance stays attached and counts for nothing

#### Scenario: A host that trusts no signer
- **WHEN** a consumer with no policy file syncs on a host whose bindings file names no `[signing]` and no `[trust]`
- **THEN** every version the store names is refused naming the promotion with no signer checked, and the layout holds none

### Requirement: A layout counts what a key signed only on a landing that it reads

A promotion or a provenance by a key SHALL count toward the required promotion
only where the layout's own history holds the landing of the revision on its
governed branch, and then as an apply counts it, the landing's signed results
among it. Elsewhere, as in another repository, it SHALL count for nothing, the
words naming that the landing cannot be read there. A landing that cannot be
read SHALL be unreadable
(`a-layout-counts-a-move-on-the-branch-its-sync-runs-for`).

#### Scenario: A host key's move in another repository

- **WHEN** a consumer in another repository, whose file names `laptop` for promotion, syncs for `main` a version that `laptop` built and moved
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming `laptop`, the branch `main` and that the landing cannot be read there

#### Scenario: A landing that cannot be read

- **WHEN** a consumer whose file names `laptop` for promotion syncs that version, and its landing answers unreadable for the revision
- **THEN** the sync answers the landing's own words, and no version is refused for it

#### Scenario: A workflow's move of a version that a key built, in another repository

- **WHEN** a consumer in another repository names `main`, a workflow, and `laptop`, a host key, for promotion, and syncs for `main` a version that `main` moved in a run on `main` and whose artifacts carry `laptop`'s provenance alone
- **THEN** the version is refused, its words naming the first artifact, `laptop` and that the landing cannot be read there
