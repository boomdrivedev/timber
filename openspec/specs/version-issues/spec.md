# version-issues Specification

## Purpose
Says which issues of a tracker a version has: the keys in the messages of its commits, and what timber answers where those commits cannot be read.

## Requirements

### Requirement: A version's issues are the keys in its commits' messages

The issues of a version SHALL be the issue keys in the messages of the
commits that its notes were rendered from, as its publish recorded them, each
key once and in order by project and number. Where no record names those
commits, timber SHALL derive them again as it does for the notes
(`a-versions-notes-are-rendered-by-the-version-rules-tool@990a3f831b04`).

#### Scenario: Keys in a subject and a body

- **WHEN** the commits of `1.2.0` say `feat: pay by card (SHOP-142)`, and `fix: a total` with the body line `Refs: SHOP-9, SHOP-142`
- **THEN** the issues of `1.2.0` are `SHOP-9` and `SHOP-142`, in that order

#### Scenario: A commit of an earlier release

- **WHEN** a commit of `1.1.0` names `SHOP-100`, and no commit since the release `1.1.0` does
- **THEN** `SHOP-100` is no issue of `1.2.0`

#### Scenario: No commit names a key

- **WHEN** no message of the version's commits holds a key
- **THEN** the version has no issue, and that is an answer, not a failure

### Requirement: An issue key has Jira's form

An issue key SHALL be an uppercase letter, one or more uppercase letters,
digits or `_`, a `-`, and a number that begins with no zero. The character
before it SHALL be no letter, digit or `_`. The character after it SHALL be no
letter, digit or `_`, and no `-` that a digit follows.

#### Scenario: Text that holds a key

- **WHEN** a message holds `SHOP-142:`, `[SHOP-142]`, `fix-SHOP-142` or `Merge branch 'feature/SHOP-142-pay-by-card'`
- **THEN** each gives `SHOP-142`

#### Scenario: Text that holds none

- **WHEN** a message holds `shop-142`, `SHOP-0142`, `X-1`, `CVE-2025-1234` or `SHOP-142a`
- **THEN** none of them gives a key

### Requirement: Commits that cannot be read are not a version with no issue

Where the local history does not hold a commit of the version, as in a
shallow clone, the version's issues SHALL be unreadable, naming the commit.
timber SHALL not answer that the version has no issue, and an apply whose
target and tools read no issue SHALL go on as before
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A shallow clone

- **WHEN** the history lacks one commit of `1.2.0`, and an apply of `1.2.0` reaches a target that reads no issue
- **THEN** the apply answers as it does with the whole history, and a reader of the issues is answered unreadable, naming that commit
