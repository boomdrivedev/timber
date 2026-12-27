# Spec Delta

## ADDED Requirements

### Requirement: A record that cannot be read is named and is no verdict

A file under a signer's ref that is no record of sluice's form SHALL be none
of the verdicts. Verdicts-of and checks-at SHALL answer each one of the
revision's own beside the records that they can read, with the name of the
ref's signer and why, naming the remote, the ref and the path. One of another
commit SHALL be passed over, since only a pass is sought there. A command
SHALL print each, once, beside its answer and never within an answer in JSON.

#### Scenario: One under the tested commit

- **WHEN** a file that is no record is under the tested commit, in `forge`'s ref, beside a signed record
- **THEN** verdicts-of answers the signed record's verdicts, and beside them the file as `forge`'s and unreadable

#### Scenario: One under another commit

- **WHEN** a result was replayed, and a file that is no record is under another commit
- **THEN** verdicts-of answers the pass that ran and nothing unread, and the command names the file

## MODIFIED Requirements

### Requirement: A replayed result is carried as the pass that ran

For a passing result its record marks replayed, verdicts-of SHALL answer
every signed pass of the same check, key and system by a run that was not a
replay, from the combination that ran it, under whichever signer's ref it was
found, each as made and naming where it was found (C.5; sluice 108). Each
SHALL carry the signed replays that it answers. Which of those count is the
policy's, never the landing's (9, 104, core.7). A replay with no such pass
SHALL give no verdict.

#### Scenario: A replay of an earlier landing's pass

- **WHEN** a revision's combination replays `app:test` under key K on `linux-x64`, and an earlier combination's record by `box` ran `app:test` under K on `linux-x64` and passed
- **THEN** verdicts-of answers a verdict of `app:test` on K by `box`, whose envelope is the earlier record's, naming where it was found, and which carries the replay's envelope as the replay that it answers

#### Scenario: A pass on another system does not stand in

- **WHEN** the only earlier pass under the replayed key was run on another system
- **THEN** verdicts-of answers no verdict for the replayed result

#### Scenario: A pass of another check does not stand in

- **WHEN** the only earlier pass under the replayed key and on its system is of another check
- **THEN** verdicts-of answers no verdict for the replayed result

### Requirement: A replayed result at a revision is the pass that ran

Checks-at SHALL carry a replayed result as the signed pass of the same check
that ran on the same key and system, with the replays that it answers, and
SHALL answer nothing for a replay with no such pass, as verdicts-of does.

#### Scenario: A replayed check

- **WHEN** `forge`'s record of a revision holds `cli:test-tools` replayed, and `box` recorded the pass that ran on that key and system for another combination
- **THEN** checks-at answers `box`'s pass with `box`'s envelope, carrying `forge`'s replay
