# version-checks Specification

## Purpose
What meets a check that a channel's policy requires of a version, such as
stable's slow tests, where timber reads its signed results, and how each
move and each deploy judges it by the same code.

## Requirements

### Requirement: A required check is met by a pass at the version's own revision

A version SHALL meet a required check once a signer the policy names for
it passed the check, by its name, at the revision the version's tag
names, whether the result was made before or after the publish. The
signer SHALL be told by the signer seam, and SHALL be one the policy lets
claim a verdict of that check
(`a-claim-counts-only-through-a-signer-the-policy-names`, 13, 80).

#### Scenario: A pass made after the publish

- **WHEN** `stable` requires the check `cli:test-tools` from `forge`, `lib` `0.2.0` was published at its revision, and `forge` then recorded a pass of `cli:test-tools` at that revision
- **THEN** `0.2.0` meets the check

#### Scenario: A pass at another revision

- **WHEN** `forge` passed `cli:test-tools` at the revision of `0.1.0` alone
- **THEN** `0.2.0` does not meet the check, which is missing

#### Scenario: A pass by a signer not named for the check

- **WHEN** `stable` requires `cli:test-tools` from `forge`, and `box`, which the policy lets claim a verdict of `cli:test-tools`, passed it at the version's revision
- **THEN** the check is missing

#### Scenario: A signer that may claim no verdict of the check

- **WHEN** `forge` is named for `cli:test-tools`, its `checks` list `cli:test-e2e` alone, and it passed `cli:test-tools` at the version's revision
- **THEN** the check is missing

#### Scenario: A pass of another check

- **WHEN** `forge` passed `cli:test-e2e` alone at the version's revision
- **THEN** `cli:test-tools` is missing

### Requirement: A failure at the revision leaves a required check unmet

A required check SHALL be failed where a signer the policy names for it
recorded a failure of it at the version's revision, whether that signer
or another also passed it there, and whether or not the signer's identity
has since expired. A failure by a signer the policy does not name for it
SHALL change nothing.

#### Scenario: A pass and a failure

- **WHEN** `forge` passed `cli:test-tools` at the version's revision and failed it there, in either order
- **THEN** the check is failed by `forge`, and the version does not meet it

#### Scenario: A failure on another system

- **WHEN** `forge` passed `cli:test-tools` at the version's revision on one system and failed it there on another
- **THEN** the check is failed by `forge`

#### Scenario: A stranger's failure

- **WHEN** `forge` passed `cli:test-tools` at the version's revision, and `box`, not named for it, failed it there
- **THEN** the version meets the check

### Requirement: An expired signer's pass meets no required check

A pass whose signer's identity the signer seam reports expired SHALL not
meet a required check, which SHALL be missing naming that the signer
expired, unless the channel's move counted that pass
(`a-lapsed-signers-signature-is-made-and-expired`, 81).

#### Scenario: The one pass is by an expired signer

- **WHEN** `forge`'s identity has expired, and its pass is the only result of `cli:test-tools` at the version's revision
- **THEN** a move of `stable` to the version is refused naming `cli:test-tools` missing and that `forge` expired

### Requirement: A required check is asked of the version once

Each required check SHALL be judged once for a version, whatever number
of artifacts its index names and however each was made, and before any
claim is judged on an artifact. No claim attached to an artifact or to
the index, and no verdict carried in a provenance, SHALL meet it.

#### Scenario: A version of three artifacts

- **WHEN** a version names two built artifacts and rendered notes, and `forge` passed the one check `stable` requires at its revision
- **THEN** the version meets the check, and the move names that result once

#### Scenario: A verdict carried in the provenance

- **WHEN** each artifact's provenance carries `forge`'s passing verdict of `cli:test-tools` for its build, and no result is recorded at the version's revision
- **THEN** `cli:test-tools` is missing

### Requirement: Each move and each deploy judge a required check by one code

A person's ask, the record of their signed move, the policy's move and
each apply SHALL judge the checks that the channel requires at the
governed branch's landed head by the same code, and `timber status` SHALL
show what that code answers
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version`).

#### Scenario: Four askers of one version

- **WHEN** the one check `stable` requires is missing for `0.2.0`, and a person asks for the move, a signed move is recorded, the policy's move judges it, and an installation on a `stable` that already holds `0.2.0` is applied with the policy changed to require the check
- **THEN** each answers `cli:test-tools` missing for `0.2.0`, and none signs, appends or hands a target anything

### Requirement: A move names the results it counted

A promotion of a channel that requires checks SHALL name, among the
claims that satisfied its policy, the digest of each signed result that
met a required check, once each, in the policy's order and before the
claims found on the artifacts.

#### Scenario: Two checks

- **WHEN** a member's move of `stable` to a version that meets `cli:test-tools` and `cli:test-e2e` is recorded
- **THEN** its promotion names the digest of each of the two signed results, `cli:test-tools`'s first

#### Scenario: One record holding both

- **WHEN** one signed record holds the passes of both checks
- **THEN** the promotion names its digest once

### Requirement: A move that was made keeps the results it names

An apply SHALL count a pass that the head's promotion names among its
claims, whatever is recorded at the revision after the move, and although
its signer has since expired. A result recorded after a move SHALL change
nothing of that move.

#### Scenario: A failure recorded after the move

- **WHEN** `stable` moved to `0.2.0` naming `forge`'s pass of `cli:test-tools`, and `forge` then recorded a failure of it at the same revision
- **THEN** an apply of an installation on `stable` counts `0.2.0` and hands it to the target

#### Scenario: A check required after the move

- **WHEN** `stable` holds `0.2.0`, the landed policy comes to require `cli:test-e2e`, and no result of it is recorded at the revision
- **THEN** the apply is refused naming `cli:test-e2e` missing, as for any claim a landed policy comes to require

### Requirement: A result is told by its signer's entry where it counted

Each result SHALL be told by its signer's entry in the policy at the
landed head, as a new move counts it, and a result that the channel's
move counted by the entry at the revision that move names as its
policy's. An apply, status and verify SHALL then count that result
although the head lists the signer under another key, where the
channel's requirement at the head names it
(`each-check-of-a-move-works-out-the-acceptance`).

#### Scenario: A signer listed under a new key after the move

- **WHEN** `stable` moved to `0.2.0` counting `forge`'s pass of `cli:test-tools`, and the head then lists `forge` under another key
- **THEN** an apply of an installation on `stable` counts `0.2.0`, status shows the check passed by `forge`, and verify counts the pass where the version carries it

#### Scenario: A requirement that names another signer

- **WHEN** `stable` moved to `0.2.0` counting `forge`'s pass, and the head's policy then lists no `forge` and requires the check from `box`, which recorded none
- **THEN** an apply is refused naming the check missing, counted from `box`

#### Scenario: A pass no move counted

- **WHEN** the head lists `forge` under another key than the one that signed its pass, and no move counted the pass
- **THEN** the check is missing

### Requirement: Results that cannot be read are never a missing check

Where the landing cannot answer the results at the version's revision, a
move and an apply SHALL answer unreadable with the landing's words. Where
it answers them as last fetched, only a pass the head's promotion names
SHALL count, and any other required check SHALL be answered unreadable
naming the landing, never missing and never passed, since a copy behind
may lack a result (58, 59).

#### Scenario: A remote that does not answer the policy's move

- **WHEN** the landing answers a pass of `cli:test-tools` as last fetched, and `timber follow` judges the version for `stable`
- **THEN** `stable`'s answer is unreadable naming the landing with its words, and nothing is signed, appended or recorded

#### Scenario: A deploy from the copy

- **WHEN** `stable`'s head names `forge`'s pass, the landing answers its newest landing from its source, and then answers that pass as last fetched
- **THEN** an apply of an installation on `stable` counts the version

### Requirement: The results are read only where a check is required

A move, an apply and status SHALL ask the landing for the results at a
version's revision only where the policy of the channel judged requires a
check.

#### Scenario: A channel requiring no check

- **WHEN** a version is judged for `beta`, whose policy requires provenance alone
- **THEN** the landing is asked for no result at the version's revision

### Requirement: Promote names each check that a version lacks

`timber promote` of a version that does not meet every required check
SHALL be refused, naming the channel, its component, the version, its
revision and each required check not met, as missing or failed, with the
signers that count for it. The refusal SHALL name every such check, and
SHALL be recorded as any refused promotion is. A promote SHALL ask the
landing for no check.

#### Scenario: One missing and one failed

- **WHEN** `timber promote 2.4.0 --to live --component shop` is asked, `live` requires `shop:load-test`, `shop:accessibility` and `shop:scan` from `ci`, and at the version's revision the first passed, the second is not recorded and the third failed
- **THEN** it exits 1, its words name `shop:accessibility` missing and `shop:scan` failed by `ci` and do not name `shop:load-test` as wanting, its JSON carries the same two, and the channel does not move

#### Scenario: An artifact claim lacking too

- **WHEN** the version lacks a required check and an artifact lacks a required rebuild
- **THEN** the refusal names each check it lacks

### Requirement: The refusal gives the command that asks for the missing checks

Where a check is missing, the refusal's words SHALL give the command that
asks for it, `timber qualify <version> --for <channel>`, with `--component
<name>` where the channel names a component. Where every check not met has
failed, the words SHALL give no command and SHALL say that the version
cannot meet it and a later version starts with no check passed.

#### Scenario: A declared component

- **WHEN** a move of `live` to `shop` `2.4.0` is refused with `shop:accessibility` missing
- **THEN** its words give `timber qualify 2.4.0 --for live --component shop`

#### Scenario: A repository that declares no component

- **WHEN** a move of `live` to `2.4.0` is refused with a check missing in a repository that declares no component
- **THEN** its words give `timber qualify 2.4.0 --for live`

#### Scenario: Failed alone

- **WHEN** the one check not met failed
- **THEN** the words name it failed, give no `timber qualify` command, and say a later version starts with no check passed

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
