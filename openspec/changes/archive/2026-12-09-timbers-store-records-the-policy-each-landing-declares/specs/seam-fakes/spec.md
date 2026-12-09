## ADDED Requirements

### Requirement: The fake keeper keeps policies

The fake keeper SHALL keep in memory each policy it is given, holding
one once where its newest declares the same environments and channels
while it is reachable, and writing it whatever it holds once a test
makes it unreachable, as the keeper's contract says. It SHALL answer
them back, record each call, and let a test script a policy's record
refused or unreadable while the other records are held.

#### Scenario: A policy kept

- **WHEN** the core records a policy through the fake keeper
- **THEN** the fake keeper's calls name the record with the policy's revision, its environments and its channels, and its policies answer it

#### Scenario: A policy's record scripted unreadable

- **WHEN** a test scripts the fake keeper's record of a policy unreadable with the words `disk full`
- **THEN** recording a policy answers unreadable with `disk full`, the fake keeper holds no policy, and a publish recorded meanwhile is held
