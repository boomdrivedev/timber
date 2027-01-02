# cache-entries Specification

## Purpose
Holds a build's cache entries in the store under their build identity,
the lowest level of trust, so any host whose build identity matches
reads what another host built, and fills a checkout's cache from the
landing's verdicts; a cache entry is never an artifact (52 to 54, 100).

## Requirements

### Requirement: A cache entry is written under its build identity

Writing a cache entry SHALL pack the output at its build identity with
no version through a projection that packs cache entries, put the
bytes, and make the store's cache name for that build identity at their
digest from nothing (52). It SHALL put no manifest, attach no claim and
move no other name, so writing an entry offers nothing (53, 100).

#### Scenario: An entry written

- **WHEN** a host writes the cache entry of an output at a build identity
- **THEN** the store holds the bytes the projection packed and the cache name of that build identity names their digest, and the store was asked to put no manifest, attach nothing and move no other name

#### Scenario: No projection packs cache entries

- **WHEN** a host writes a cache entry and no bound projection packs cache entries
- **THEN** the answer is absent naming cache entries, and nothing is written

### Requirement: An entry held already is answered, never written over

A cache entry for a build identity the store already names SHALL be
answered as held, naming the digest the name is at, whether those are
the bytes packed now or bytes another host packed; the name SHALL NOT
move and nothing SHALL be retried (52, rule core.6).

#### Scenario: The same entry written twice

- **WHEN** one host writes the same cache entry twice
- **THEN** the second answer is held already at the same digest, and the store holds the bytes once

#### Scenario: Another host's bytes held first

- **WHEN** a second host writes a cache entry for a build identity whose cache name already names other bytes
- **THEN** the answer is held already naming the digest the name is at, and the name still names it

### Requirement: The same bytes are one store object

Bytes a cache entry names that the store already holds, as an
artifact's or as another entry's, SHALL be put once and answered held
already, and the artifact that holds them SHALL be unchanged (100).

#### Scenario: An entry whose bytes an artifact holds

- **WHEN** a cache entry is written whose bytes are already an artifact's layer
- **THEN** the put answers held already, the artifact reads back as before, and nothing names the artifact that did not before

### Requirement: Sync renders the entries the landing's verdicts name

Sync SHALL read, for a revision its branch has landed, the build
identity of every verdict that passed, resolve the entry of each whose
file a trusted pass names, and render the entries it finds through every
bound projection that packs cache entries, at the checkout it runs in; a
projection that packs none SHALL be passed over (52, C.3).

#### Scenario: A task that passed on one host replays on another

- **WHEN** one host wrote the cache entries of a landed revision's passing builds and a second host, sharing the store, syncs that revision
- **THEN** the second host's layout holds exactly those build identities, and its answer names each as rendered

#### Scenario: A verdict that failed names nothing to render

- **WHEN** a landed revision's verdicts include one that failed
- **THEN** sync does not ask the store for that verdict's build identity

#### Scenario: A revision that has not landed

- **WHEN** sync is asked for a revision its branch has not landed
- **THEN** it is refused naming the branch and the revision, and the store is asked nothing

### Requirement: Sync says that an older sluice's landing gives no result

Where a landing has no verdict because an older sluice made it, a sync SHALL
answer no entry and, beside that, name the landing and the sluice that timber
needs. It SHALL still render the checkout's layouts, and that answer alone
SHALL leave the exit 0.

#### Scenario: An older sluice's landing with no result

- **WHEN** the landing commit has no `Sluice-Signed-Result` line, no verdict of it can be read, and sync is asked for it
- **THEN** the answer has no entry and says that timber needs a sluice later than 0.150.1, in its text and as `lacking` in its JSON, and each layout is rendered

### Requirement: A pushed file is read only at the digest its pass names

A sync or a publish SHALL take a build's entry only at a digest that a
trusted pass of the build names
(`a-pass-names-the-digest-of-each-file-its-check-made@57ec1c98b5a8`). An
entry at other bytes SHALL read as no entry. Where no trusted pass of the
build names one, the entry SHALL be absent, and the store SHALL be asked
nothing for it.

#### Scenario: Another run's bytes under the build's name

- **WHEN** a pass names the file its run pushed, and the store holds other bytes under the build identity's own name alone
- **THEN** sync answers the entry absent, and once the store holds the run's file under the identity and digest, sync renders that file

#### Scenario: No pass names a file

- **WHEN** the passes of a build name no file, and the store holds bytes under the build identity's own name
- **THEN** sync answers the entry absent and asks the store nothing for it, and a publish is refused

### Requirement: A digest counts only from a trusted pass

A pass SHALL be trusted where its signature is good and the policy at the
landing's judging revision lists its signer for its check, as every claim
is told (`a-claim-counts-only-through-a-signer-the-policy-names`). A
digest that any other pass names SHALL NOT count.

#### Scenario: A stranger's pass stands first

- **WHEN** a pass of a signer that the policy does not list names one digest, a later pass of a listed signer names another for the same build, and the store holds an entry at each
- **THEN** a sync and a publish take the entry at the listed signer's digest

#### Scenario: A stranger's pass alone

- **WHEN** the one pass of a build that names a digest is of a signer that the policy does not list
- **THEN** a sync answers the entry absent, a publish is refused naming the signer, and neither takes what lies under the build identity's own name

### Requirement: Sync defaults to the newest landed revision the checkout descends from

Sync SHALL, when it is given no revision, render for the newest revision
of the branch that the checkout's head descends from, its common
ancestor with the branch.

#### Scenario: A checkout ahead of the branch

- **WHEN** a checkout has commits of its own on a revision the branch landed, and sync is given no revision
- **THEN** sync renders the entries of that landed revision's verdicts

### Requirement: timber carries no toolchain's compilation cache

What timber carries between hosts for a build SHALL be what whole tasks left,
each by its build identity. It SHALL carry no cache that a toolchain keeps of
its single compilations, and none of its settings SHALL name one
(`timber-carries-no-compilation-cache-between-hosts`).

#### Scenario: A host that keeps a compiler's cache

- **WHEN** a task runs on a host whose toolchain keeps a cache of its compilations, and the task's entry is pushed
- **THEN** the store takes the task's output archive, and nothing of the toolchain's cache

### Requirement: A cache entry that is gone refuses nothing

A cache entry SHALL be removable at any time. Sync SHALL answer an entry
whose name the store no longer holds as absent, naming its build
identity, render every other entry, and refuse nothing; nothing
accepted or released SHALL change because an entry is gone (54, rule
core.30).

#### Scenario: One entry removed

- **WHEN** one of a revision's cache entries is removed from the store and the revision is synced
- **THEN** the answer names that build identity as absent and every other as rendered, and the sync is no refusal

#### Scenario: S14, a removed entry builds again

- **WHEN** a build's cache entry is removed, the next landing's verdicts name a new build identity for that output, and that landing is published
- **THEN** the publish offers those outputs, and every version, index and name the store held before is held as before

### Requirement: A cache entry is never an artifact
No channel, index or policy SHALL name a cache entry, and reading one
SHALL offer nothing and accept nothing: filling the cache asks the policy
only for its signers, where a pass names a file, and writes nothing to
the store, and a publish's index names no
digest by way of a cache name (53, rule core.30). The layouts the same
sync renders afterwards read the policy for layouts and never a cache
name.

#### Scenario: Sync writes nothing to the store
- **WHEN** a revision whose passes name no file is synced in a checkout whose bound projections pin nothing
- **THEN** neither the store nor the policy was asked anything

#### Scenario: A publish after a cache entry
- **WHEN** a revision whose outputs have cache entries is published
- **THEN** the index names only artifacts the publish packed with a version, and no cache name is read or moved by the publish

#### Scenario: Layouts read no cache name
- **WHEN** a revision is synced in a checkout whose lockfile pins a version
- **THEN** the policy was asked only for layouts, and no name the layouts resolved begins `cache/`

### Requirement: Sync takes the passes that a landing names

Where the landing names signed results, a sync SHALL take the build
identities and the files of the results that a publish would take, each
by the same check. A result that it does not take SHALL be answered on its
own, naming its check and why, and SHALL stop no other. One that the store
lacks SHALL refuse nothing, as an entry that is gone does. A landing that a
publish refuses for saying nothing of its results, or as an entry before the
last of its push, SHALL be refused.

#### Scenario: One result of two gone

- **WHEN** a landing names two results, and the store holds one with its file
- **THEN** sync renders that file, answers the other result's check with its refusal, and exits 0

#### Scenario: A result of a stranger's

- **WHEN** the signer of a named result is none that the policy names for its check
- **THEN** sync renders none of its files, answers its check refused, and exits 1
