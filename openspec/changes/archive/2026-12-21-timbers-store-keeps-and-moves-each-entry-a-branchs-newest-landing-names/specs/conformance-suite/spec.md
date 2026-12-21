# Spec Delta

## ADDED Requirements

### Requirement: The cache group holds the carry after a move

The core's cache group SHALL hold, over the fakes, scenarios citing 52,
16 and 58: a publish after a move carrying each entry that a branch's
newest landing names into the bound store, an entry the bound store
holds answered held already with the store left not read, an entry
neither store holds answered not held, and a store left that cannot be
read ending the publish with its answer, no publish recorded.

#### Scenario: The carry over the fakes

- **WHEN** the core's cache group runs over the fakes
- **THEN** every carry scenario passes, and each names 52 among its clauses

## MODIFIED Requirements

### Requirement: The landing's contract

The landing's group SHALL hold a landing to 77 and 78, and to newest.
The rig SHALL stage a landed revision from each verdict's check, build
identity, outcome and signer, and the landing SHALL make the envelope,
never the suite (12, core.8). The rig SHALL say whether its landing
records verdicts; for one that records none (C.6), verdicts as the
landing recorded them SHALL be not applicable. The rig SHALL delete a
branch it landed on.

#### Scenario: Landed and not landed

- **WHEN** the landing is asked of a revision its branch holds and of one it does not
- **THEN** it answers yes for the first and no for the second, both as answers, neither refused

#### Scenario: Verdicts as the landing recorded them

- **WHEN** a revision is landed with a passing and a failing verdict recorded, each naming its check, build identity, outcome and signer, and its verdicts are read
- **THEN** the answer holds each recorded verdict once, carrying the four as recorded, and each verdict carries an envelope of the in-toto payload type, with a payload, whose signature names the verdict's signer

#### Scenario: A revision with no verdict

- **WHEN** a revision is landed with no verdict recorded, and its verdicts are read
- **THEN** the answer is an empty set, neither absent nor unreadable, over every landing, one that records verdicts or not

#### Scenario: A landing that records no verdicts

- **WHEN** the landing's group runs over a rig that says its landing records no verdicts
- **THEN** the report names verdicts as the landing recorded them as not applicable, with the rig's reason, every other scenario of the group runs, and the run passes when they do

#### Scenario: Each branch's newest landing

- **WHEN** the rig lands two revisions on its branch and one on a second branch, deletes the second branch, and newest is asked
- **THEN** the landing answers its branch at the second revision, and not the branch deleted, over every landing

### Requirement: Prune over the fakes

The core's cache group SHALL hold, below its line, scenarios citing
145, 22, 34 and 54: an entry past its time removed and one within kept;
an entry with no moment removed; the keeping time read from the policy
at the landed revision; an entry a branch's newest landing names kept
however old; and a version published and promoted read back whole after
its entries are removed.

#### Scenario: The cache group over the fakes

- **WHEN** the core's cache group runs over the fakes
- **THEN** every prune scenario passes, and none cites a clause outside Parts A and B
