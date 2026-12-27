# Spec Delta

## ADDED Requirements

### Requirement: A listed computer's pass meets a required check

A pass at the version's revision that a key signed in the merge queue's
signing name SHALL meet a required check, where the policy lists that key for
a signer the check names, with the kind verdict and the check. A signature in
timber's name SHALL meet none.

#### Scenario: A computer ran the check

- **WHEN** `live` requires `shop:load-test` from `studio`, listed by its key for a verdict of it, and `studio` signed a pass of it at the version's revision
- **THEN** the version meets the check

#### Scenario: The same pass in timber's name

- **WHEN** `studio`'s key signed that pass in timber's signing name
- **THEN** the check is missing

### Requirement: A refusal names each pass of a missing check that did not count

Where a required check is missing and a pass of it is recorded that does
not count, the refusal's words SHALL also name the signer it was recorded
under, what the policy lacks and the line that would name it, as a refusal
over a carried result does. What the refusal records of each check SHALL keep
its form.

#### Scenario: A pass by a key not listed

- **WHEN** `live` requires `shop:load-test` from `ci`, and `studio`, whose key no entry lists, passed it at the version's revision
- **THEN** `timber promote` names `shop:load-test` missing, names `studio`, and gives its `[signers.studio]` lines and the requirement under `[channels.live]` with `studio` among its `signers`

#### Scenario: No pass

- **WHEN** no pass of `shop:load-test` is recorded at the version's revision
- **THEN** the refusal's words are as before

### Requirement: An earlier pass meets a required check only through a listed signer's replay

A pass of another commit SHALL meet a required check only where it counts
itself, and a signer that the policy lets claim a verdict of the check signed
the replay that answers with it at the version's revision, whether or not the
check names that signer
(`a-replay-counts-only-through-a-trusted-pass-for-its-key`).

#### Scenario: A replay by no listed signer

- **WHEN** `forge` passed `shop:load-test` for an earlier commit, and no signer that the policy lists for it signed the replay at the version's revision
- **THEN** the check is missing, and the refusal says why the pass does not count

#### Scenario: A replay by a signer the check does not name

- **WHEN** `live` requires `shop:load-test` from `forge` alone, `forge` passed it for an earlier commit, and `studio`, which the policy lists for a verdict of it, signed the replay at the version's revision
- **THEN** the version meets the check by `forge`'s pass

### Requirement: A named signer's record that cannot be read leaves its check unreadable

Where a record at the version's revision cannot be read, and is in the ref of a
signer that a required check names, that check SHALL be unreadable naming the
record, never missing and never passed, unless the channel's move counted a pass
of it (`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A pass beside such a record

- **WHEN** `beta` requires `cli:test` of `studio`, `studio` passed it, and another file in its ref at the revision is no record
- **THEN** the check is unreadable naming the file

#### Scenario: A pass that the move counted

- **WHEN** `beta`'s move counted that pass
- **THEN** the check is met
