# Spec Delta

## MODIFIED Requirements

### Requirement: A followed channel reads in either form

The check SHALL read each move, policy record, index and claim that it is
given in the form of before and in the form that stays, and SHALL count
the two alike, but for a claim that names no repository after one that does
(`verify-answers-a-claim-signed-under-timbers-old-type`).

#### Scenario: A channel that changes form

- **WHEN** a channel's first policy record, move, index and claims are in the form of before, and its second ones in the form that stays
- **THEN** both moves count, oldest first

#### Scenario: An index with an annotation missing

- **WHEN** an index of the type `application/vnd.timber.index.v1` names no `dev.timber.component`
- **THEN** it is unreadable, naming that annotation

## ADDED Requirements

### Requirement: A follower holds each claim to what its reader follows

The check SHALL count a move, a policy record and a version's claim only
where it names the address of the reader's own repository at the forge whose
workflow it is told by, and the component followed. An earlier address SHALL
be refused for want of a signed head, naming it, since no signature shows
that the repository had it.

#### Scenario: Another repository's move

- **WHEN** the reader follows `acme/shop`, and a move given for `beta` names `https://github.com/acme/site`
- **THEN** the move is refused, naming both repositories

#### Scenario: A move from before a rename

- **WHEN** the reader follows `acme/store`, and the chain's first move names `https://github.com/acme/shop`
- **THEN** that move is refused for want of a signed head, naming that address

### Requirement: A follower counts a move without the names by its chain

The check SHALL count a move or a policy record that names no repository only
where no record before it in its chain names one. The chain's own signed
predecessors SHALL give the order.

#### Scenario: A chain that goes on

- **WHEN** the first two moves given name no repository, and the third names the one followed
- **THEN** all three count

#### Scenario: One after the names

- **WHEN** a move that names no repository follows one that does
- **THEN** it is refused, saying that it names no repository

### Requirement: A follower counts a version's old claims by an old move

The check SHALL count a version's claim that names no repository only where a
move to that version, in the chain, comes before the first move that names
one. Otherwise it SHALL refuse the move for want of a signed head, since what
the publisher's store took first is not shown.

#### Scenario: Back to an old version

- **WHEN** a channel's first move, without the names, is to `0.1.0`, its second, with them, to `0.2.0`, and its third back to `0.1.0`, whose claims name no repository
- **THEN** all three count

#### Scenario: An old version first moved to late

- **WHEN** a move that names its repository is to a version whose claims name none, and no earlier move is to it
- **THEN** it is refused for want of a signed head
