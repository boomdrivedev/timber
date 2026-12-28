# Spec Delta

## ADDED Requirements

### Requirement: A version's index says whether the version breaks something

A new version's index SHALL say whether one of the commits that the
version is derived from holds a breaking change, yes or no, whatever part
of the number changed. The word SHALL come from the same reading of the
same commits that chooses the version's number
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`,
`a-breaking-change-bumps-the-minor-version-while-the-major-is-0`).

#### Scenario: A break below 1.0

- **WHEN** `lib` is at 0.3.1, and a landing of `feat!: drop the old flag` is published
- **THEN** its version is 0.4.0, and that version's index says yes

#### Scenario: A feature below 1.0

- **WHEN** `lib` is at 0.3.1, and a landing of `feat: add a flag` is published
- **THEN** its version is 0.4.0, and that version's index says no

#### Scenario: A break named in a footer

- **WHEN** the one breaking commit since the last release is a `fix` whose footer is `BREAKING CHANGE: the file moved`
- **THEN** the version's index says yes

#### Scenario: A break elsewhere in the repository

- **WHEN** a breaking commit changes only `web`'s paths, a fix changes `lib`'s, and both are published
- **THEN** the index of `web`'s version says yes, and the index of `lib`'s says no

#### Scenario: A prerelease

- **WHEN** a landing holds only a `chore` since the last release, and it is published as a prerelease
- **THEN** that version's index says no

### Requirement: A repeat publish leaves what the index says of a break

A publish of a revision whose version is held already SHALL answer the
index that is held, whether it says yes, no or nothing of a breaking
change, and SHALL write no such word for it.

#### Scenario: A version published before indexes said it

- **WHEN** the store holds the index of 0.4.0, which says nothing of a breaking change, and its revision, which holds one, is published again
- **THEN** the answer names the same index, and that index still says nothing
