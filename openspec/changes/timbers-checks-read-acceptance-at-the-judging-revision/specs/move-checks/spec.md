# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A check reads the policy at the governed branch's landed head`
- TO: `### Requirement: A check reads the channel's policy at the governed branch's landed head`

## MODIFIED Requirements

### Requirement: A check reads the channel's policy at the governed branch's landed head

Each check SHALL read the channel's policy, its own claims among it, at
the head of the governed branch as the landing seam lands it at the
moment of the check, never from a checkout (65, core.22,
`the-policy-is-read-from-a-landed-revision`). It SHALL name that
revision in its answer. A branch head the landing has not landed SHALL
refuse the check naming the branch and the revision, before anything of
the policy is read.

#### Scenario: A policy landed after the publish binds the policy's move

- **WHEN** `0.2.0` is published at one revision, the branch then lands a revision whose policy for `beta` requires a review `0.2.0` does not carry, and `timber follow 0.2.0` runs
- **THEN** `beta` is refused naming the review, and the answer names the later revision as the one the channel's policy was read at

#### Scenario: A policy landed after the move binds each apply

- **WHEN** `stable` moved to `0.2.0`, and the branch then lands a revision whose policy for `stable` requires a review `0.2.0` does not carry
- **THEN** an apply of an installation on `stable` is refused naming the review, and the target is asked to apply nothing

#### Scenario: A branch head the landing has not landed

- **WHEN** the branch's head is a revision the landing seam says the branch has not landed
- **THEN** the check is refused naming the branch and the revision, nothing is read of the policy, and nothing is signed or appended

### Requirement: A person's move counts through the counted approvers

Each check SHALL take the approvers of a person's move from the channel's
counted policy. It SHALL take every other list of who signs a move, the
promoters among them, and the channel's own claims from the policy at
the landed head. So a change of the approvers that waits for a signature
widens no list
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`,
`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: A person's move by an approver of the head alone

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and the head of `stable`'s chain is a move `alice` signed
- **THEN** an apply of an installation on `stable` is refused, naming `alice`, `chuck` as who may sign and the head's revision as the change that waits, and the target is asked nothing

#### Scenario: A person's move by a counted approver while a change waits

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and the head of `stable`'s chain is a move `chuck` signed that every other check counts
- **THEN** an apply of an installation on `stable` hands the target the head's version, and its answer names the change that waits

#### Scenario: The policy's move while a change waits

- **WHEN** `stable`'s change of approvers waits, and `beta`'s head is the policy's move `main` signed, one of the promoters at the landed head
- **THEN** `beta`'s move is counted through the promoters at the landed head, and no change that waits is named for it

### Requirement: A verdict of an output's task is asked of that output's artifact alone

A check SHALL tell an artifact's output where each counted provenance
of it naming a build names that one output (29). A required verdict
whose check is the task the policy names for the version's outputs
SHALL be asked of their artifacts and of each built artifact told as no
output it declares; where one of them has no artifact told as it, of
each built artifact. It SHALL count for a told artifact only in the
provenances that told it
(`the-policy-names-the-artifacts-each-claim-is-asked-of`).

#### Scenario: Each output's own task

- **WHEN** the claims each version requires are provenance from `host` and the landing's verdicts of `lib-pack:make` and `lib-docs:make`, and each output carries the verdict of its own task alone
- **THEN** the version is counted

#### Scenario: A policy that asks no provenance

- **WHEN** the claims each version requires are the verdicts of both tasks alone
- **THEN** the move is refused naming the first output and the verdict of `lib-docs:make`

#### Scenario: A task whose output the version lacks

- **WHEN** the declarations at the head name a third output of `lib`, `lib-extra`, made by `lib-extra:make`, and a channel requires that task's verdict
- **THEN** the move is refused naming the first output and the verdict of `lib-extra:make`

#### Scenario: A task of two outputs, one lacking

- **WHEN** the declarations at the version's judging revision name a third output of `lib`, `lib-extra`, made by `lib-pack:make`, and the claims each version requires are provenance from `host` and the verdicts of both tasks
- **THEN** the move is refused naming `lib-docs`'s artifact and the verdict of `lib-pack:make`

#### Scenario: An output the policy does not declare

- **WHEN** the declarations at the version's judging revision name `lib-pack` alone as `lib`'s output, and the claims each version requires are provenance from `host` and the verdict of `lib-pack:make`
- **THEN** the move is refused naming `lib-docs`'s artifact and the verdict of `lib-pack:make`

#### Scenario: Two provenances that name different outputs

- **WHEN** `lib-pack`'s artifact carries a second provenance from `host` that names `lib-docs` and carries no verdict, and the claims each version requires are provenance from `host` and the verdicts of both tasks
- **THEN** the move is refused naming `lib-pack`'s artifact and the verdict of `lib-docs:make`

#### Scenario: A verdict carried in another provenance

- **WHEN** `lib-pack`'s own provenance carries its task's verdict from a signer the policy does not name, and a provenance from `mallory` on each artifact carries the landing's verdict of `lib-pack:make` on another build
- **THEN** the move is refused naming `lib-pack`'s artifact and the verdict of `lib-pack:make`

#### Scenario: sluice 0.135.0 moves to beta

- **WHEN** sluice 0.135.0's landing is published from its two pool records and followed, and the claims each version requires are main's provenance and the verdict of each Linux archive's task from `forge`
- **THEN** `beta` moves to the version's index, both verdicts among the claims that satisfied the policy

## ADDED Requirements

### Requirement: The claims each version requires are read at the version's judging revision

Each check that has the repository SHALL read the claims each version
requires at the version's judging revision: the one that the landing of its tag's revision names,
or its tag's revision where the landing names none
(`each-check-of-a-move-works-out-the-acceptance@815222236eb9`).
A judging revision whose policy states none SHALL require none. One whose
policy cannot be read SHALL answer the check unreadable naming that
revision.

#### Scenario: An acceptance landed after the version

- **WHEN** `0.2.0` is published, the branch then lands a revision whose `[acceptance]` adds a verdict `0.2.0` does not carry, and `timber follow 0.2.0` runs
- **THEN** `beta` moves to `0.2.0`, and the added verdict is not asked

#### Scenario: A landing that adds a claim to acceptance

- **WHEN** the landing of `0.2.0` itself adds a verdict to `[acceptance]`, it names the revision before it as its judging revision, and `0.2.0` lacks the verdict
- **THEN** `0.2.0` is not asked the verdict, and the version of the next landing, whose judging revision holds it, is

#### Scenario: A landing that names no judging revision

- **WHEN** `0.2.0`'s landing names no judging revision, `[acceptance]` at its own revision requires a verdict it lacks, and the head's requires none
- **THEN** the move is refused naming the verdict

#### Scenario: A judging revision with no acceptance

- **WHEN** `0.2.0`'s judging revision holds no `[acceptance]`
- **THEN** the move is judged by the channel's own claims alone

#### Scenario: A judging revision that cannot be read

- **WHEN** the policy at `0.2.0`'s judging revision cannot be read, and the policy at the head can
- **THEN** the check is unreadable naming the judging revision, and nothing is signed or appended

### Requirement: Each claim is asked by the declarations read with it

A check SHALL take the declarations that say which artifact a verdict is
asked of from the revision it read the claim at: the version's judging
revision for a claim each version requires, and the landed head for a
channel's own claim (`each-check-of-a-move-works-out-the-acceptance`,
`the-policy-names-the-artifacts-each-claim-is-asked-of`).

#### Scenario: A task renamed after the version

- **WHEN** `0.2.0`'s judging revision names `lib-pack:make` as the task of `lib-pack` and requires its verdict of each version, and the head names `lib-pack:build` in its place
- **THEN** the verdict of `lib-pack:make` is asked of `lib-pack`'s artifact alone, and `0.2.0` is counted

#### Scenario: A channel's verdict by the head's declarations

- **WHEN** the policy for `beta` at the head requires the verdict of `lib-pack:make`, which the head's declarations alone name as the task of `lib-pack`
- **THEN** the verdict is asked of `lib-pack`'s artifact alone

### Requirement: A new move counts each claim through its signer's entry at the landed head

A check of a new move SHALL count each claim, and tell each artifact's
making, through the signers the claim's requirement names, each by its
entry in the policy at the landed head: its verifier, its kinds and its
checks. A signer that the landed head does not list SHALL count for no
new move of any version
(`each-check-of-a-move-works-out-the-acceptance`,
`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A signer dropped after the version

- **WHEN** `0.2.0`'s judging revision requires provenance by `laptop`, `laptop` signed it, the head lists no `laptop`, and `timber follow 0.2.0` runs
- **THEN** `beta` is refused naming the provenance and `laptop`

#### Scenario: A signer listed under a new key

- **WHEN** the head lists `laptop` under another key than `0.2.0`'s judging revision does, and `0.2.0`'s provenance is signed by the older key
- **THEN** a new move of `0.2.0` is refused naming the provenance, and counts once a provenance by the newer key is attached

#### Scenario: A signer that may claim less at the head

- **WHEN** the head lets `forge` claim no verdict of `test`, and `0.2.0`'s judging revision requires that verdict by `forge`
- **THEN** a new move of `0.2.0` is refused naming the verdict of `test`

#### Scenario: A version another channel holds

- **WHEN** `beta` moved to `0.2.0` counting `laptop`'s provenance, the head then lists no `laptop`, and `stable` is asked to move to `0.2.0`
- **THEN** the move of `stable` is refused naming the provenance and `laptop`

### Requirement: A refusal says that the landed head no longer lists a signer

Where a required claim does not count, no claim came nearer, and the
landed head lists no entry for a signer the requirement names, the
refusal SHALL name that signer and the landed head, and say that the
policy there does not list it.

#### Scenario: A dropped signer named

- **WHEN** a new move of `0.2.0` lacks only the provenance by `laptop`, which the policy at the head `7b0e3d9` does not list
- **THEN** the refusal says the policy at `7b0e3d9` lists no signer `laptop`

#### Scenario: An expired signer comes first

- **WHEN** the requirement names `laptop`, which the head does not list, and `host`, whose claim is attached and whose identity has expired
- **THEN** the refusal says `host`'s identity has expired

### Requirement: A check holds a version to the policy its provenance names

Where a provenance that counts names a policy, by an entry `policy` of
its `resolvedDependencies`, each check that has the repository SHALL hold
the entry's SHA-256 digest against the digest of the policy file it read
the claims each version requires from. Where the two differ, or the entry
gives no such digest, it SHALL refuse the version, whatever other claims
it carries, naming both digests. Where no provenance that counts names a
policy, the check SHALL ask nothing of it.

#### Scenario: A provenance that names the judging revision's policy

- **WHEN** `0.2.0`'s provenance names the digest of the policy file at `4f2a9c1`, its judging revision, and the head holds another policy file
- **THEN** the version is counted

#### Scenario: A provenance that names another policy

- **WHEN** `0.2.0`'s provenance names the digest of the policy file at `7b0e3d9`, and its judging revision `4f2a9c1` holds another policy file
- **THEN** the move is refused naming the provenance, and its words hold both digests

#### Scenario: No provenance names a policy

- **WHEN** no provenance of `0.2.0` that counts names a policy
- **THEN** the version is judged by its claims alone, and the policy file's digest is not asked

### Requirement: An apply counts a claim its move counted through the entry at the move's revision

An apply SHALL count each claim that the head's promotion names among
those that satisfied its policy through the signer's entry at the
revision the promotion names as its policy's, once the landing says that
revision is landed. It SHALL count every other claim, a soak's report
among them, through the entry at the landed head
(`each-check-of-a-move-works-out-the-acceptance`).

#### Scenario: A signer dropped after the move

- **WHEN** `stable` moved to `0.2.0` counting `laptop`'s provenance at `4f2a9c1`, and the head then lists no `laptop`
- **THEN** an apply of an installation on `stable` counts the provenance, and the target is handed `0.2.0`

#### Scenario: A signer listed under a new key after the move

- **WHEN** `stable` moved to `0.2.0` counting `laptop`'s provenance, and the head then lists `laptop` under another key
- **THEN** an apply of an installation on `stable` counts the provenance through the older key

#### Scenario: A claim the move did not count

- **WHEN** the policy for `stable` at the head adds a review by `box`, and a review by `box` was attached after the move
- **THEN** an apply counts the review through `box`'s entry at the head

#### Scenario: A soak's report the move counted

- **WHEN** `stable` moved to `0.2.0` counting a report by `deployer` for its soak, and the head then lists `deployer` under another key
- **THEN** an apply of an installation on `stable` counts that report, and the soak holds

#### Scenario: A move's revision the branch does not hold

- **WHEN** the head's promotion names as its policy's a revision the landing says the branch has not landed
- **THEN** the apply is refused naming the branch and that revision, and the target is asked to apply nothing
