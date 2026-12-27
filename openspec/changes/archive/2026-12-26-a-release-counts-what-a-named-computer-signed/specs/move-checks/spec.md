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

A result that `[acceptance]` requires SHALL count only where the policy at
the judging revision counts it too, through its own entry of the same signer.
Every check of a move SHALL ask it, a new move's, an apply's and a
follower's, whatever the move names as counted
(`the-policy-is-read-from-a-landed-revision`). An expired signer's result
that a move counted SHALL keep counting. A refusal SHALL name the version,
the signer and the judging revision.

#### Scenario: A landing that lists a computer

- **WHEN** a landing adds `[signers.studio]` and names `studio` in `[acceptance]`, and its own result is signed by `studio`
- **THEN** a move to its version is refused, and the next landing's version, on a result by `studio`, moves `beta`

#### Scenario: A landing that swaps a listed key

- **WHEN** the judging revision lists `studio` with one key, the landing lists it with another, and the other key signed the landing's result
- **THEN** a move to its version is refused, naming `studio` and the judging revision

#### Scenario: A move that names a result the judging policy does not count

- **WHEN** a move of `beta` names as counted a result by a key that the judging revision does not list for `studio`
- **THEN** an apply refuses the move, naming the version, `studio` and the judging revision, and what is installed stays

#### Scenario: One identity written another way

- **WHEN** the landing adds a comment after `studio`'s key, and the key signed the result
- **THEN** the result counts

#### Scenario: An apply after the key changed

- **WHEN** `beta` moved to a version counting `studio`'s result, and the head then lists `studio` with another key
- **THEN** an apply of that move counts the result

### Requirement: What a result says is read from its signed statement alone

A carried result SHALL count only where the merge queue's signed statement
inside it says that the check ran on the build it is carried for, and
passed. What is written around the statement SHALL decide nothing, and a
result whose statement says otherwise SHALL not count
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A statement of another check

- **WHEN** a provenance carries as `cli:dist` a result whose signed statement holds no pass of `cli:dist` on that build
- **THEN** the result does not count, and the refusal says that its signed statement does not say so

### Requirement: A carried result counts only in a provenance that counts

A carried result SHALL count, for every check, only in a provenance that is
about the artifact and the version's revision, and that a signer made who may
vouch for it. Where `[acceptance]` requires no provenance, each signer that the
policy lists for one may, and where it lists none, who made it SHALL decide
nothing
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A provenance about another artifact

- **WHEN** a listed signer's provenance that names another artifact hangs on the version's and carries a result
- **THEN** the result does not count

#### Scenario: A check that is no output's task

- **WHEN** `[acceptance]` requires `cli:test`, which makes no output, and the only provenance that carries its result was made by no signer that may vouch for it
- **THEN** the move is refused, and `beta` stays

### Requirement: Only a signer that acceptance names vouches for a result

Where `[acceptance]` requires a provenance, read at the judging revision, only
a signer that this requirement names SHALL vouch for a carried result
(`the-policy-is-read-from-a-landed-revision`). It SHALL be told by its entry at
the landed head, or, for a claim that a move counted, at the revision that the
move names, and one with no entry there SHALL vouch for nothing. A refusal
SHALL name these signers and the judging revision.

#### Scenario: A signer that the policy lists and acceptance does not name

- **WHEN** the policy lists `press` for a provenance, `[acceptance]` names `host` alone for one, and `press` made the provenance that carries a result
- **THEN** the result does not count, and the refusal names `host` and the judging revision

#### Scenario: A landing that names a signer of its own

- **WHEN** a landing adds `press` to the signers that `[acceptance]` names for a provenance, and `press` made the provenance of its version
- **THEN** no result that it carries counts

#### Scenario: A landing that renames its publishing workflow

- **WHEN** a landing lists `press`, which `[acceptance]` named at the judging revision, by another workflow or key, and that one made the provenance
- **THEN** the results that it carries count, and `beta` moves

### Requirement: A move names no policy older than its version's landing

The policy revision that a move names SHALL be its version's own landing, or a
later commit on the branch's first-parent line. Each check of the move that
has the repository SHALL refuse any other, naming it and the version's landing
(`the-policy-is-read-from-a-landed-revision`), and status and verify SHALL take
no claim as counted by such a move.

#### Scenario: An older policy

- **WHEN** a move to a version names the policy at a commit that landed before it
- **THEN** an apply refuses the move, naming both revisions

#### Scenario: The version's own landing, or a later one

- **WHEN** the move names the policy at the version's landing, or at a commit that landed after it
- **THEN** the apply runs the version

### Requirement: A claim counts only for the artifact its statement names

Every claim of timber's SHALL count only on the digest that its signed
statement names as its subject, whatever it is attached to: a provenance, a
test, a rebuild, a report and a build record alike. How an artifact was made
SHALL be told only from a provenance that is about it
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A test of another artifact

- **WHEN** `beta` requires a test by `studio`, and `studio`'s passed test that names another artifact is attached to the version's
- **THEN** the move is refused as lacking the test

#### Scenario: A test of the version's artifact

- **WHEN** the test's statement names the version's artifact
- **THEN** `beta` moves

### Requirement: An earlier pass counts only through a listed signer's replay

A pass of another commit that the merge queue replayed SHALL count only
where it counts itself, and a signer the policy lets claim a verdict of the
check signed the replay: a passing result of the same check, build and
system (`a-replay-counts-only-through-a-trusted-pass-for-its-key`). The two
may be by two signers.

#### Scenario: A replay by a listed signer

- **WHEN** `forge` ran `cli:test`, and `studio`, listed for `cli:test`, signed the replay of it for the landing
- **THEN** the pass counts as `forge`'s

#### Scenario: A replay by no listed signer

- **WHEN** no signer that the policy lists for `cli:test` signed a replay of the pass
- **THEN** the pass does not count, and a refusal that read the landing's results says that no such signer signed a replay

#### Scenario: A version published beside such a pass

- **WHEN** `[acceptance]` requires `cli:dist` of `mini`, `studio` passed it for the landing, `mini` passed it on the same key and system for another commit, and a key that the policy does not list signed the replay
- **THEN** the version's provenance does not carry `mini`'s pass, a move of `beta` is refused as lacking `cli:dist`, and `beta` stays

#### Scenario: A landing that lists the first signers of results

- **WHEN** the policy at the judging revision lists no signer of results, the landing lists `studio` and `mini` and has `beta` require `cli:dist` of `mini`, and `mini`'s pass of another commit was replayed by `studio` or by a key that nobody lists
- **THEN** a move of `beta` is refused as lacking `cli:dist`, and `beta` stays

#### Scenario: The required signer's pass, replayed by another

- **WHEN** the same landing's replay was signed by `studio`, listed for `cli:dist`
- **THEN** `beta` moves, and its promotion names `mini`'s pass among the claims it counted

### Requirement: A key listed under two names counts by either

Where the policy lists one key under several signers, a result by it SHALL
count through any of them that the requirement names and that may claim a
verdict of the check.

#### Scenario: One name lists another check

- **WHEN** `studio` and `studio-site` list one key, `studio-site` first and for `site:release` alone, and `cli:dist` is required of both
- **THEN** its result of `cli:dist` counts as `studio`'s

### Requirement: A refusal over a result that does not count names its signer and why

Where a passing result of the required check and build is carried and does
not count, the refusal SHALL name the name it was recorded under, never as
who made it, the policy's revision, and what is lacking: the key, the kind,
the check, its name in the requirement, a replay, its statement's words, or
the merge queue's signing name. An expired signer SHALL be named before it.

#### Scenario: A key not listed

- **WHEN** no entry of the policy lists the key that signed `studio`'s pass of `cli:dist`
- **THEN** the refusal says that a result recorded under the name `studio` does not count, names `cli:dist` and the revision, and says that no entry lists the key

#### Scenario: Another key than the one listed

- **WHEN** the policy lists `studio` with one key, and another key signed the result recorded under that name
- **THEN** the refusal says that this is NOT the key listed for `studio`, gives both keys' fingerprints, and gives no line

#### Scenario: Signed in timber's name

- **WHEN** the result was signed in timber's signing name by a listed key
- **THEN** the refusal names `studio` and says that a result counts only in the merge queue's signing name, and gives no line

#### Scenario: No result at all

- **WHEN** no pass of `cli:dist` is carried
- **THEN** the refusal says that no claim attached counts, as before

### Requirement: The refusal gives the line that would name the signer

Such a refusal SHALL give, under its table, each line that would let the
result count: `ssh`, `kinds` and `checks`, the one lacking, or the
requirement with the signer among its `signers`. It SHALL say that a line
counts for later landings alone. It SHALL give a key only from a good
signature and for a name the policy does not list, with its fingerprint and
the words to compare it on that computer first; and a workflow by its identity. Each name SHALL be written as
TOML writes it.

#### Scenario: A key to add

- **WHEN** no entry lists `studio`'s key, and `[acceptance]` names `forge` alone
- **THEN** the words give the key's fingerprint, say to compare it on that computer first, and give `[signers.studio]` with the key's `ssh` line, `kinds = ["verdict"]` and `checks = ["cli:dist"]`, and the requirement with `signers = ["forge", "studio"]`

#### Scenario: A check to add

- **WHEN** `studio` is listed with `checks = ["site:release"]`
- **THEN** the words give, under `[signers.studio]`, `checks = ["site:release", "cli:dist"]`, and no key

#### Scenario: The lines written

- **WHEN** the lines that a refusal gave are written into the policy, and a later landing's result is by the same key
- **THEN** `beta` moves to that landing's version

#### Scenario: A signature that is not good

- **WHEN** a carried result's signature does not verify under the key it holds
- **THEN** the refusal names the signer and gives no key

#### Scenario: A pool's workflow to add

- **WHEN** no entry lists the workflow whose good signature is on `forge`'s result
- **THEN** the words name the workflow, say to read it first, and give `[signers.forge]` with its `workflow` line, `kinds = ["verdict"]` and the check

#### Scenario: A signer's name out of the bare form

- **WHEN** the result was recorded under the signer `mac studio`
- **THEN** its table is written `[signers."mac studio"]`
