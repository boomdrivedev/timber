# Spec Delta

## ADDED Requirements

### Requirement: The check of a move is one, whoever gathers its records

Each check of a move SHALL run the same judgment over what it is given:
the policy at the head, the channel's chain, the bound channel's, and the
version's index and claims. timber's own checks gather these from the
landed revision, the drive store and the version's store. A follower's
check gathers them from signed records (`followed-moves`). No check SHALL
judge a move by rules of its own
(`a-follower-counts-a-followed-move-only-where-the-publishers-check-would`).

#### Scenario: One move, two gatherings

- **WHEN** the head of `beta`'s chain lacks a verdict that the policy requires, and it is checked by an apply and from its signed records alone
- **THEN** each refuses it naming the same artifact and the same verdict

### Requirement: A move names its version's revision

Each check SHALL count a move only where the revision that the move's
claim names is the version's: the one its tag names, where the check has
the repository, and the one its index names, where it has not and the index
names one. Otherwise it SHALL refuse the move naming both revisions
(`every-claim-names-its-revision-and-its-build`).

#### Scenario: A move naming another revision

- **WHEN** `0.2.0`'s tag names `4f2a9c1`, and the head of `beta`'s chain is a move to `0.2.0` whose claim names `7b0e3d9`
- **THEN** an apply of an installation on `beta` is refused naming `4f2a9c1` and `7b0e3d9`, and the target is asked to apply nothing

#### Scenario: A move naming the version's revision

- **WHEN** the same move's claim names `4f2a9c1`
- **THEN** the check goes on to the version's claims

#### Scenario: A layout's promotion naming another revision

- **WHEN** a version's index names `4f2a9c1`, and the one promotion on it, `main`'s made in a run on `main` or the member `chuck`'s, has a claim that names `7b0e3d9`
- **THEN** a layout refuses the version naming the promotion as the claim found wanting, its words naming `4f2a9c1` and `7b0e3d9`
