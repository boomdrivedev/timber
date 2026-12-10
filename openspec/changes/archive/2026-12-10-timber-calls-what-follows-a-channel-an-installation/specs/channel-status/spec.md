## MODIFIED Requirements

### Requirement: Everything kept deleted answers the same

With the drive's store deleted, status SHALL answer the same record
once rebuilt from the store and git, each promoted channel empty and
each installation following one saying its channel is empty; and each
channel's same chain, and the same installations, once the next move of
that channel, the policy's or a person's, has brought that chain back
from the claims attached in the store (63, S12).

#### Scenario: The record deleted

- **WHEN** the drive's store `timber_local` is deleted, the record is rebuilt, `timber follow` then moves `beta` to a new version, and status is asked again
- **THEN** the record equals the one answered before the deletion, and `beta`'s chain holds every claim it held before, then the new one

#### Scenario: The reports' copy deleted

- **WHEN** `stable` is promoted and `srv`, which follows it, reports, status is asked, the drive's store `timber_local` is deleted, the record is rebuilt, and status is asked again
- **THEN** `stable` is empty and `srv` says its channel is empty; and once a person's move promotes `stable` again to the version it was at, bringing its chain, the installations' part of the answer equals the one answered before the deletion

### Requirement: A repository's row is made from its status

The core SHALL make one repository's row from its status answer alone:
the repository's owner and name, and for each channel shown its
component, its name and its head, the version it is at, empty, or that
channel's own answer as status gives it; for the installations, the
installations' part's four counts, how many run what they should, how
many are behind, how many wait on a person and how many cannot be read,
or the installations' part's own answer where it gives no counts (132,
58).

#### Scenario: A row of heads

- **WHEN** a repository's status names `beta` empty and `stable` at 0.2.0, with one installation running what it should and one behind
- **THEN** its row names `beta` empty, `stable` at 0.2.0 with its component, and the counts one, one, none and none

#### Scenario: A row whose channels cannot be read

- **WHEN** a repository's status answers its channels' part unreadable
- **THEN** its row carries that unreadable answer, with the source's words, in place of the heads

### Requirement: Asking reaches no signer or target and writes nothing but the host's copy

Status SHALL ask the landing, the policy and the keeper, and SHALL ask
the bound store, no signer and no target anything (60, rule core.32).
It SHALL record nothing through the keeper, and write nothing but what
the drive's store keeps of its own copy on the host. With the bound
store unreachable it SHALL answer the same channels, chains,
installations and record (S10).

#### Scenario: The store unreachable

- **WHEN** every operation of the bound store is unreadable and status is asked
- **THEN** status answers the same channels, chains, installations and record it answered before, nothing is refused, no signer signs anything, and the targets record no call

#### Scenario: Nothing written but the copy

- **WHEN** status is asked
- **THEN** the keeper records no append, publish, report or refusal, and the store records no call
