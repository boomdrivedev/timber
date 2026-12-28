# Spec Delta

## Purpose

What repository and component each claim that timber signs names, how the
address is read and written, and which claims count for the repository and
the component that a check reads for, so a true signature made for one
project is worth nothing when it is shown for another.

## ADDED Requirements

### Requirement: Each claim that timber signs names its repository

Each claim that timber signs SHALL name, in its signed statement, its
repository's address, or say that it has none
(`each-claim-that-timber-signs-names-its-repository-and-its-component`).
This SHALL hold for a person's statement that timber gives to be signed as
for a claim that a host signs.

#### Scenario: A publish, a move and a report

- **WHEN** a version of a repository whose landing's remote is `https://github.com/acme/shop.git` is published, moved to `beta` and applied
- **THEN** its build records, its notes' record, its link, its move and its report each name `https://github.com/acme/shop`

#### Scenario: A person's move

- **WHEN** a person asks for a move of `stable` in that repository
- **THEN** the statement that they are given to sign names `https://github.com/acme/shop`

### Requirement: A claim names the component it is about

A claim about a component's version, channel or installation SHALL name that
component in its signed statement: a build record, the notes' record, a
link, a move, a report and a layout policy. A signed policy, a policy's
landing and a fetch SHALL name none. The one component of a repository that
declares none SHALL be named `repository`.

#### Scenario: Two components of one landing

- **WHEN** one landing publishes a version of `web` and one of `lib`
- **THEN** each build record, notes' record, link and layout policy names the component of its own version

### Requirement: A build record names its source where SLSA has its place

A build record SHALL give the address, with the governed branch, as the
`uri` of the resolved dependency `source`, beside the commit, and the
component as the external parameter `component`, at those paths of
`buildDefinition` in each layout that it is signed in
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

#### Scenario: An output's build record

- **WHEN** the output `web:package` of the component `web` is published from `main` of `https://github.com/acme/shop.git`
- **THEN** its build record's dependency `source` has the `uri` `git+https://github.com/acme/shop@refs/heads/main` and the landed commit, and its external parameters name the component `web`

### Requirement: A link names its source as a build record does

A link SHALL give the address, with the governed branch, as the `uri` of the
material `source`, beside the commit, and its component as that material's
annotation `component`.

#### Scenario: A version's link

- **WHEN** a version of `web` is published from `main` of `https://github.com/acme/shop.git`
- **THEN** its link's material `source` has the `uri` `git+https://github.com/acme/shop@refs/heads/main` and the annotation `component` `web`

### Requirement: The signing host reads the address itself

The address SHALL be the one that the landing's remote has in the git
configuration of the checkout that the host signs in, as written there. No
command, request, policy or environment variable SHALL give it
(`timber-signs-only-what-its-own-party-observed`).

#### Scenario: A host that rewrites the address

- **WHEN** the remote is `https://github.com/acme/shop.git`, and the host's git rewrites that address to a mirror's
- **THEN** each claim names `https://github.com/acme/shop`

### Requirement: One repository has one address

An address SHALL be written `https://<host>/<path>`, with the host in
lowercase and with no user, password, query, end `/` or end `.git`. An SSH
remote SHALL give the address at the same host and path, with no port. Two
addresses SHALL be one where they are the same without case, whatever branch
stands beside either.

#### Scenario: Four ways to write one remote

- **WHEN** four clones have the remotes `https://github.com/acme/shop`, `https://GitHub.com/acme/shop.git/`, `git@github.com:acme/shop.git` and `ssh://git@github.com:22/acme/shop.git`
- **THEN** each signs `https://github.com/acme/shop`

#### Scenario: One name on two hosts

- **WHEN** a move names `https://gitlab.com/acme/shop` and is read for `https://github.com/acme/shop`
- **THEN** it names another repository, and counts for nothing

### Requirement: An address holds no secret and no path of a computer

An address SHALL hold no part of the remote's user, password or query, and
timber SHALL name none of them in an answer about it. A remote at a path of
the computer's own disk SHALL give no address, so no signed claim names a
folder of a host.

#### Scenario: A token in a remote

- **WHEN** the remote is `https://ci:s3cret@github.com/acme/shop.git`
- **THEN** each claim names `https://github.com/acme/shop`, and neither the claims nor the answer hold `ci` or `s3cret`

### Requirement: A claim of a repository with no address says so

A repository whose landing has no remote, or has one that gives no address,
SHALL have none, and each claim SHALL say so by the member `repository` as
null: in the predicate of a kind of timber's own, and among the annotations
of `source` in a build record and a link. A claim that has neither an
address nor that member SHALL be read as naming nothing, never as saying
that there is none.

#### Scenario: A trial on a computer

- **WHEN** a version of a repository with no remote is published
- **THEN** it is published, and its build record's `source` has the commit, no `uri` and the annotation `repository` null

### Requirement: A fetch says that it has no repository

A fetch's claim SHALL say that it has no repository, since a kept public
package belongs to no repository of the owner's and every repository of the
registry reads it. No check SHALL hold it to one.

#### Scenario: A package kept once for two repositories

- **WHEN** a sync in `acme/shop` fetches `left-pad` 1.3.0, and a sync in `acme/site` reads the kept package
- **THEN** the fetch's claim names neither repository, and both layouts hold the package

### Requirement: The names take a new version of a type of timber's own

A claim of a kind of timber's own that names its repository, or says that it
has none, SHALL be signed under `https://timber.dev/claim/<kind>/v2`, since
the names change what counts
(`a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know`). A
claim under that type that does neither SHALL be read as no claim of
timber's.

#### Scenario: A move read back

- **WHEN** a move is signed and read back
- **THEN** its type is `https://timber.dev/claim/promotion/v2`, and it names its repository

#### Scenario: A second version with no repository

- **WHEN** a statement under `https://timber.dev/claim/report/v2` has no member `repository`
- **THEN** it reads as no claim of timber's

### Requirement: A claim for another repository counts for nothing

timber SHALL count no claim of its own kinds that names another repository
than the one that it is read for, whoever signed it: in each check of a
move, each apply, a soak, an installation's newest report, a channel's
counted policy, a layout and `timber verify`.

#### Scenario: One key, two projects

- **WHEN** the key `studio`, which the policies of `acme/shop` and `acme/site` both list, signs a move of `web`'s `beta` for `acme/shop`, and that move is given to `acme/site`'s chain
- **THEN** an apply in `acme/site` refuses it, naming both repositories

#### Scenario: A report of another project

- **WHEN** the newest report that the store holds of `web`'s installation `prod` names another repository, and an older one names this one
- **THEN** the older one is the installation's newest report

### Requirement: A claim for another component counts for nothing

timber SHALL count no claim that names another component than the one that it
is read for. A move's component SHALL be the one that its version's build
records name.

#### Scenario: A build record of another component

- **WHEN** a version of `web` carries a build record by a listed signer that names the component `lib`, and no other
- **THEN** a move of `web`'s `beta` to it is refused, naming `web` and `lib`

### Requirement: No channel takes a version with no address

A move of any channel, the policy's or a person's, SHALL be refused where
the build records of an artifact of its version, by signers that the policy
names, say that their repository has no address and none names the
repository that is read for. The refusal SHALL say so.

#### Scenario: A trial version moved

- **WHEN** a version was published before its repository had a remote, the remote is then added, and a person asks to move `beta` to that version
- **THEN** the move is refused, saying that its build record has no address and that the version is to be published again, and nothing is signed

#### Scenario: Published again

- **WHEN** that version is published again at the same revision, now with the remote
- **THEN** each artifact carries a second build record that names the address, and `beta` moves

### Requirement: A claim that names an earlier address counts

A claim that names another address than the repository's present one SHALL
count where that address ends in the owner and name of a root of the
repository's history, and a link or a move that timber's store holds under
that root names it. Any other address SHALL be another repository's.

#### Scenario: A repository renamed

- **WHEN** `acme/shop` published and moved `0.4.0`, is renamed `acme/store`, and its history is carried to the new root
- **THEN** `beta` still holds `0.4.0`, an apply of it counts, and the next move names `https://github.com/acme/store`

#### Scenario: An address that the store never took

- **WHEN** a move read for `acme/store` names `https://github.com/acme/other`
- **THEN** it counts for nothing

### Requirement: A claim without the names counts only from before them

A claim of a type or a layout without the names SHALL count only where
timber's store took it before the first claim of its kind, of the
repository, that has them. One that the store does not hold SHALL not
count, though it is the only one.

#### Scenario: A chain that goes on

- **WHEN** a chain holds two moves without the names and then one with them
- **THEN** all three count

#### Scenario: An old claim shown late

- **WHEN** the store has taken a move of `beta` that names its repository, and then holds one of `stable` that names none
- **THEN** the move of `stable` counts for nothing, saying that it names no repository

#### Scenario: A statement signed late

- **WHEN** a person's signed move that names no repository is given to be recorded
- **THEN** it is refused, saying that the statement is to be asked for and signed again, and nothing is held

### Requirement: A version's claims without the names count by its publish

A claim that the store does not hold itself, a build record, the notes'
record or a layout policy, SHALL count without the names only where the
store took the publish of its version before the first publish whose link has
them, or a move to that version before the first move that has them.

#### Scenario: Back to an old version

- **WHEN** a channel at a version published with the names is moved back to one that the store took before them
- **THEN** the move names its repository and counts, and an apply of the old version counts

#### Scenario: An old build record on a new version

- **WHEN** a version whose link names its repository carries a build record that names none, and no other
- **THEN** a move to it is refused, saying that its build record names no repository

### Requirement: A store that can't be read refuses nothing

Where a claim names no repository, or another address, and the store can't
be read for what it took, the check SHALL be unreadable with the store's
words, and SHALL count nothing and refuse nothing. A claim that names the
present address SHALL ask nothing of the store
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A store out of reach

- **WHEN** a version whose build records name no repository is checked, and the store answers that it can't be read
- **THEN** the check is unreadable, with the store's words

### Requirement: A refusal says which name is wrong

A refusal over a claim that names another repository, another component or
none SHALL name the claim's digest and kind, what it names, and what it was
read for.

#### Scenario: Another component

- **WHEN** the only build record of an artifact names `lib` and the move is of `web`
- **THEN** the refusal names the record's digest, `lib` and `web`

### Requirement: Another party's claim is held to no name

timber SHALL ask no name of a claim that it does not sign, a result of the
merge queue's or a build record of another builder's, and SHALL carry it as
it was made. The provenance that carries a result SHALL itself name the
repository and the component.

#### Scenario: A carried result

- **WHEN** a build record that names `acme/shop` and `web` carries a passing result of sluice's
- **THEN** the result counts as it did, and its envelope is the one that sluice signed, byte for byte
