# Spec Delta

## ADDED Requirements

### Requirement: A result that a listed computer signed counts as a workflow's does

A required verdict SHALL be met by a carried result that a key signed in
the merge queue's signing name, where the policy lists that key for a signer
the requirement names, with the kind verdict and the check. Every check of a
move, an apply's and a follower's among them, SHALL count it alike
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A version released on a computer's result

- **WHEN** `[acceptance]` requires a verdict of `cli:dist` from `studio`, listed by its key with `kinds = ["verdict"]` and `checks = ["cli:dist"]`, and `studio` signed the pass that landed the revision
- **THEN** `beta` moves to the version, and its promotion names the claims it counted

#### Scenario: The key taken out

- **WHEN** the policy lists no `studio`
- **THEN** the move is refused, and `beta` stays

#### Scenario: Another check's name

- **WHEN** `studio`'s `checks` list `site:release` alone
- **THEN** the move is refused, and `beta` stays

#### Scenario: Signed in timber's own name

- **WHEN** `studio`'s key signed the same result in timber's signing name
- **THEN** the move is refused, and `beta` stays

### Requirement: A key listed for results moves no channel

A signature in the merge queue's signing name SHALL count for no
promotion, provenance or other claim of timber's, whatever kinds its signer
may claim.

#### Scenario: A promotion signed as a result

- **WHEN** a key listed with `kinds = ["verdict", "promotion"]` signed a promotion of `beta` in the merge queue's name
- **THEN** an apply refuses the move, as made by no signer that may make it

#### Scenario: A key listed for verdicts alone

- **WHEN** a key listed with `kinds = ["verdict"]` signed a promotion of `beta` in timber's name
- **THEN** an apply refuses the move

### Requirement: A change cannot name the key that its own results count by

A result that `[acceptance]` requires SHALL count for a new move only
where the policy at the judging revision counts it too, through its own
entry of the same signer. A result that a move counted SHALL keep counting by
that move's entry (`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A landing that lists a computer

- **WHEN** a landing adds `[signers.studio]` and names `studio` in `[acceptance]`, and its own result is signed by `studio`
- **THEN** a move to its version is refused, and the next landing's version, on a result by `studio`, moves `beta`

#### Scenario: A landing that swaps a listed key

- **WHEN** the judging revision lists `studio` with one key, the landing lists it with another, and the other key signed the landing's result
- **THEN** a move to its version is refused, naming `studio` and the judging revision

#### Scenario: One identity written another way

- **WHEN** the landing adds a comment after `studio`'s key, and the key signed the result
- **THEN** the result counts

#### Scenario: An apply after the key changed

- **WHEN** `beta` moved to a version counting `studio`'s result, and the head then lists `studio` with another key
- **THEN** an apply of that move counts the result

### Requirement: A refusal over a result that does not count names its signer and why

Where a passing result of the required check and build is carried and does
not count, the refusal SHALL name the signer it was recorded under, the
revision of the policy that does not name it, and which is lacking: the key,
the kind, the check, or its name in the requirement; or that it was signed
in timber's own signing name. An expired signer SHALL be named before it.

#### Scenario: A key not listed

- **WHEN** no entry of the policy lists the key that signed `studio`'s pass of `cli:dist`
- **THEN** the refusal names `studio`, `cli:dist` and the revision, and says that no entry lists the key

#### Scenario: Signed in timber's name

- **WHEN** the result was signed in timber's signing name by a listed key
- **THEN** the refusal names `studio` and says that a result counts only in the merge queue's signing name, and gives no line

#### Scenario: No result at all

- **WHEN** no pass of `cli:dist` is carried
- **THEN** the refusal says that no claim attached counts, as before

### Requirement: The refusal gives the line that would name the signer

Such a refusal SHALL give each line of the policy that would let the result
count, under its table: the signer's `ssh`, `kinds` and `checks`, the one of
them that is lacking, or the requirement with the signer among its
`signers`. It SHALL say that the line counts for later landings alone. A key
SHALL be given only from a signature that is good, and each name written as
TOML writes it.

#### Scenario: A key to add

- **WHEN** no entry lists `studio`'s key, and `[acceptance]` names `forge` alone
- **THEN** the words give `[signers.studio]` with the key's `ssh` line, `kinds = ["verdict"]` and `checks = ["cli:dist"]`, and the requirement with `signers = ["forge", "studio"]`

#### Scenario: A check to add

- **WHEN** `studio` is listed with `checks = ["site:release"]`
- **THEN** the words give, under `[signers.studio]`, `checks = ["site:release", "cli:dist"]`, and no key

#### Scenario: The lines written

- **WHEN** the lines that a refusal gave are written into the policy, and a later landing's result is by the same key
- **THEN** `beta` moves to that landing's version

#### Scenario: A signature that is not good

- **WHEN** a carried result's signature does not verify under the key it holds
- **THEN** the refusal names the signer and gives no key

#### Scenario: A signer's name out of the bare form

- **WHEN** the result was recorded under the signer `mac studio`
- **THEN** its table is written `[signers."mac studio"]`
