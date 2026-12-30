# claim-names Specification

## Purpose
What repository and component each claim that timber signs names, how the
address is read and written, and which claims count for the repository and
the component that a check reads for, so a true signature made for one
project is worth nothing when it is shown for another.

## Requirements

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
link, a move, a report, a layout policy, a test and a rebuild. A signed policy, a policy's
landing and a fetch SHALL name none. The one component of a repository that
declares none SHALL be named `repository`.

#### Scenario: Two components of one landing

- **WHEN** one landing publishes a version of `web` and one of `lib`
- **THEN** each build record, notes' record, link and layout policy names the component of its own version

### Requirement: A build record names its source where SLSA has its place

A build record SHALL give the address, with the governed branch, as the
`uri` of the resolved dependency `source`, beside the commit, and the
component as the external parameter `component`, at those paths of
`buildDefinition`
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
configuration of the checkout that the host signs in, as written there, with
the host of an SSH address named as "An SSH address is named by the host that
ssh says" has it. Of a remote with several addresses it SHALL be the first,
from which git fetches. No command, request or policy SHALL give it
(`timber-signs-only-what-its-own-party-observed`).

#### Scenario: A remote with two addresses

- **WHEN** the remote has the `url` `https://github.com/acme/shop.git` and after it `git@github.com:acme/shop.git`
- **THEN** each claim names `https://github.com/acme/shop`, the first

#### Scenario: SSH turned into HTTPS

- **WHEN** the remote is `git@github.com:acme/shop.git` or `ssh://git@github.com/acme/shop.git`, and the host's git turns `git@github.com:` and `ssh://git@github.com/` into `https://github.com/`
- **THEN** each claim names `https://github.com/acme/shop`, and the claims of that repository count

### Requirement: An address that git goes past is refused

Where git's settings, `insteadOf`, `pushInsteadOf`, `pushurl` or a second `url`
among them, send a fetch or a push of the remote to another repository than its
address names, the address SHALL be unreadable, naming both addresses and the
setting, and no secret of either. No claim SHALL be signed or counted then. The
settings SHALL be those that git lists. Another way to the same repository is no
difference (`a-repository-is-signed-for-only-where-git-goes-to-it@e981387a90a1`).

#### Scenario: A mirror in the address's place

- **WHEN** the remote is `https://github.com/acme/shop.git`, and the host's git puts `https://mirror.example/` in the place of `https://github.com/`
- **THEN** a publish signs nothing, and its answer names `https://github.com/acme/shop`, `https://mirror.example/acme/shop` and the `insteadOf`

#### Scenario: A push that goes elsewhere

- **WHEN** the remote is `https://github.com/acme/shop.git` and its `pushurl` is `https://github.com/acme/site`
- **THEN** a publish signs nothing, and its answer names both addresses and `remote.origin.pushurl`

#### Scenario: No ssh, and git goes over HTTPS

- **WHEN** the remote is `git@github.com:acme/shop.git` on a computer with no ssh, whose git turns `git@github.com:` into `https://github.com/`
- **THEN** each claim names `https://github.com/acme/shop`

### Requirement: An SSH address is named by the host that ssh says

The host of an SSH remote, and of an SSH address that a command is given, SHALL
be the `hostname` that `ssh -G` prints for it, asked of the ssh that git runs,
and only where git goes there over SSH or to another host than the one written.
The `port` SHALL stand in the address where it is neither 22 nor 443. The text
of a host SHALL never be read as an option of ssh
(`an-ssh-address-is-named-by-the-host-that-ssh-says@5447ea4f540e`).

#### Scenario: A name of the SSH settings

- **WHEN** the remote is `git@gh-work:acme/shop`, and the SSH settings give `gh-work` the `HostName` `github.com`
- **THEN** each claim names `https://github.com/acme/shop`, and none holds `gh-work`

#### Scenario: A name that is another host

- **WHEN** the SSH settings give `gh-work` the `HostName` `forge.example`
- **THEN** the address is `https://forge.example/acme/shop`, another repository's

#### Scenario: A port of its own

- **WHEN** the remote is `ssh://git@forge.example:7999/acme/shop`
- **THEN** the address is `https://forge.example:7999/acme/shop`, another than the one at `forge.example`

#### Scenario: HTTPS's port on another host

- **WHEN** the remote is `ssh://git@forge.example:443/acme/shop`
- **THEN** the address is `https://forge.example/acme/shop`

### Requirement: A forge's host for SSH on HTTPS's port is the forge

`ssh.github.com` SHALL be `github.com`, `altssh.gitlab.com` SHALL be
`gitlab.com` and `altssh.bitbucket.org` SHALL be `bitbucket.org`, each with port
443 alone and for exactly that host, also as the host that ssh says. Sluice
holds the same list
(`an-ssh-address-is-named-by-the-host-that-ssh-says@5447ea4f540e`).

#### Scenario: The forge at HTTPS's port

- **WHEN** the remote is `git@github.com:acme/shop`, and the SSH settings give `github.com` the `HostName` `ssh.github.com` and the `Port` 443
- **THEN** the address is `https://github.com/acme/shop`

#### Scenario: Another port of that host

- **WHEN** the remote is `ssh://git@ssh.github.com:2222/acme/shop`
- **THEN** the address is `https://ssh.github.com:2222/acme/shop`

### Requirement: A host that ssh does not say gives no address

Where ssh is not there, says no host or takes too long, the address SHALL be
unreadable with the host as the remote writes it. No claim SHALL be signed or
counted then
(`an-ssh-address-is-named-by-the-host-that-ssh-says@5447ea4f540e`).

#### Scenario: No ssh

- **WHEN** the remote is `git@gh-work:acme/shop` on a computer with no ssh
- **THEN** a publish signs nothing, and its answer names `gh-work`

### Requirement: A host with no name gives no address

Where the host that ssh says is an IP address, in any form, or `localhost`, the
address SHALL be unreadable, saying to give the forge its name. No claim SHALL
be signed or counted then, since another computer reads another host there, or
none
(`an-ssh-address-is-named-by-the-host-that-ssh-says@5447ea4f540e`).

#### Scenario: An IP address in the SSH settings

- **WHEN** the remote is `git@gh-work:acme/shop`, and the SSH settings give `gh-work` the `HostName` `10.0.0.5`
- **THEN** a publish signs nothing, and its answer names `gh-work` and `10.0.0.5` and says to give the forge its name

### Requirement: One repository has one address

An address SHALL be written `https://<host>/<path>`, with the host in
lowercase and with no user, password, query, end `/` or end `.git`. An SSH
remote and an HTTPS one at the same host and path SHALL give one address. Two
addresses SHALL be one where they are the same without the case of the letters
A to Z, whatever branch stands beside either.

#### Scenario: Four ways to write one remote

- **WHEN** four clones have the remotes `https://github.com/acme/shop`, `https://GitHub.com/acme/shop.git/`, `git@github.com:acme/shop.git` and `ssh://git@github.com:22/acme/shop.git`
- **THEN** each signs `https://github.com/acme/shop`

#### Scenario: One name on two hosts

- **WHEN** a move names `https://gitlab.com/acme/shop` and is read for `https://github.com/acme/shop`
- **THEN** it names another repository, and counts for nothing

### Requirement: An address holds no secret and no path of a computer

An address SHALL hold no part of the remote's user, password, query or
fragment, and timber SHALL name none of them in an answer about it, but for the
user that an SSH address names with no password. The same SHALL hold for every answer of the
landing and of the history, in git's own words too. A remote at a path of
the computer's own disk SHALL give no address, so no signed claim names a
folder of a host.

#### Scenario: A token in a remote

- **WHEN** the remote is `https://ci:s3cret@github.com/acme/shop.git`
- **THEN** each claim names `https://github.com/acme/shop`, and neither the claims nor the answer hold `ci` or `s3cret`

#### Scenario: A token as the user, with the remote away

- **WHEN** `[landing]` or git names the remote `https://t0ken@forge.example/o/r.git`, and it does not answer, gives no owner and name, or is the one that a refusal says to add
- **THEN** no answer holds `t0ken`, as text or as JSON

### Requirement: A claim of a repository with no address says so

A repository whose landing has no remote, or has one that gives no address,
SHALL have none, and each claim SHALL say so by the member `repository` as
null: in the predicate of a kind of timber's own, among the annotations
of `source` in a build record, a link and a test, and in a rebuild's member
`https://timber.dev/rebuild/v1`. A claim that has neither an address nor that
member SHALL be read as naming nothing, never as saying that there is none.

#### Scenario: A trial on a computer

- **WHEN** the core publishes a version of a repository with no remote
- **THEN** it is published, and its build record's `source` has the commit, no `uri` and the annotation `repository` null

### Requirement: A fetch says that it has no repository

A fetch's claim SHALL say that it has no repository, since a kept public
package belongs to no repository of the owner's and every repository of the
registry reads it. No check SHALL hold it to one.

#### Scenario: A package kept once for two repositories

- **WHEN** a sync in `acme/shop` fetches `left-pad` 1.3.0, and a sync in `acme/site` reads the kept package
- **THEN** the fetch's claim names neither repository, and both layouts hold the package

### Requirement: A claim of timber's own always has the member repository

A claim of a kind of timber's own SHALL have the member `repository`, an
address or null, never left out. A statement under
`https://timber.dev/claim/<kind>/v1` with no such member SHALL be read as no
claim of timber's.

#### Scenario: A move read back

- **WHEN** a move is signed and read back
- **THEN** its type is `https://timber.dev/claim/promotion/v1`, and it names its repository

#### Scenario: A report with no repository

- **WHEN** a statement under `https://timber.dev/claim/report/v1` has no member `repository`
- **THEN** it reads as no claim of timber's

### Requirement: A claim for another repository counts for nothing

timber SHALL count no claim of its own kinds that names another repository
than the one that it is read for, whoever signed it: in each check of a
move, each apply, a soak, an installation's newest report, a channel's
counted policy, a layout and `timber verify`.

#### Scenario: One key, two projects

- **WHEN** the key `builder`, which the policies of `acme/shop` and `acme/site` both list, signs a move of `web`'s `beta` for `acme/shop`, and that move is given to `acme/site`'s chain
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

- **WHEN** the checks of that version's revision run again with the remote, and it is published again at the same revision
- **THEN** each artifact carries a second build record that names the address, and `beta` moves

### Requirement: A claim that names an earlier address counts

A claim that names another address than the repository's present one SHALL
count where that address ends in the owner and name of a root of the
repository's history, and a link or a move that timber's store holds under
that root names it. Any other address SHALL be another repository's. No policy
SHALL name an earlier address. A test result is held to one address alone, as
"A test result counts only for a move that names the same address" has it.

#### Scenario: A repository renamed

- **WHEN** `acme/shop` published and moved `0.4.0`, is renamed `acme/store`, and its history is carried to the new root
- **THEN** `beta` still holds `0.4.0`, an apply of it counts, and the next move names `https://github.com/acme/store`

#### Scenario: An address that the store never took

- **WHEN** a move read for `acme/store` names `https://github.com/acme/other`
- **THEN** it counts for nothing

### Requirement: A test result counts only for a move that names the same address

A test result, the merge queue's or a test that timber signs, SHALL count only
for a move that names the same address. So a move that is made after the
repository had a new address, a publish and a sync SHALL count results of the
present address alone, and a move that was made before SHALL count by the
results of the address that it names.

#### Scenario: A channel that moved before the rename

- **WHEN** `stable` moved to `0.1.0` by a pass of `web:test` in `acme/shop`, the repository is renamed `acme/store`, and an installation of `stable` is applied
- **THEN** the apply counts the move and the pass, which both name `https://github.com/acme/shop`

#### Scenario: The old result under a new move

- **WHEN** after that rename `stable` is asked to move to `0.2.0`, whose one pass of `web:test` names `https://github.com/acme/shop`
- **THEN** the move is refused, naming that address and `https://github.com/acme/store`, until the check has run once more

### Requirement: A result beside a build record names the record's address

A result that a build record carries as the origin of its file SHALL name the
address that the record names, which may be an earlier one.

#### Scenario: A version published before the rename

- **WHEN** a version was published in `acme/shop`, its build record and the result that it carries both naming `https://github.com/acme/shop`, and the repository is renamed `acme/store`
- **THEN** the build record still shows that the version was built from its landing

### Requirement: A statement of an earlier address is recorded no more

A person's statement of a move that names an earlier address of the repository
SHALL be refused where it is given to be recorded, since its move would be made
now. The refusal SHALL name both addresses, and SHALL say to ask for the
statement again and to sign that one.

#### Scenario: A statement signed before the rename

- **WHEN** a person signed a move's statement that names `https://github.com/acme/shop`, and it is given to be recorded in `acme/store`
- **THEN** it is refused, naming both addresses, and it says to ask for the statement again

### Requirement: A claim that names no repository counts for nothing

A build record of timber's build types, a link and a rebuild that neither
name a repository nor say that there is none SHALL count for nothing, whatever
timber's store holds.

#### Scenario: A build record that names none

- **WHEN** a version carries a build record by a listed signer, of timber's build type, that names no repository, and no other
- **THEN** a move to it is refused, saying that its build record names no repository

#### Scenario: A signed move that names none

- **WHEN** a person's signed move with no member `repository` is given to be recorded
- **THEN** it is refused, and nothing is held

### Requirement: A store that can't be read refuses nothing

Where a claim names another address, and the store can't be read for the
addresses that it holds, the check SHALL be unreadable with the store's
words, and SHALL count nothing and refuse nothing. A claim that names the
present address SHALL ask nothing of the store
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A store out of reach

- **WHEN** a version whose build records name another address is checked, and the store answers that it can't be read
- **THEN** the check is unreadable, with the store's words

### Requirement: A refusal says which name is wrong

A refusal over a claim that names another repository, another component or
none SHALL name the claim's digest and kind, what it names, and what it was
read for.

#### Scenario: Another component

- **WHEN** the only build record of an artifact names `lib` and the move is of `web`
- **THEN** the refusal names the record's digest, `lib` and `web`

### Requirement: A signed test result names its repository at its executor

A result in in-toto's Test Result, a run of the merge queue's checks or a test
that timber signs, SHALL name its repository's address as `repository` in the
annotations of the entry `executor` of its configuration, null where the
repository has none, and never left out. A test that names one there and
another at `source` SHALL read as no test.

#### Scenario: A run of the merge queue's checks

- **WHEN** the merge queue signs a run in a clone of `git@GitHub.com:acme/shop.git`
- **THEN** its entry `executor` has the annotation `repository` `https://github.com/acme/shop`

#### Scenario: A test of a repository with no remote

- **WHEN** a test is signed in a repository with no remote
- **THEN** its entry `executor` has the annotation `repository` null

### Requirement: A merge queue's result counts for its own repository alone

timber SHALL count a signed result of the merge queue's only where it names
the repository that it is read for, or says that it has no address where that
repository has none and this computer's own key signed it
(`each-claim-that-timber-signs-names-its-repository-and-its-component`). A
refusal over one SHALL name the result's digest, what it names and what it was
read for.

#### Scenario: One key, two projects

- **WHEN** the key `studio`, which the policies of `acme/shop` and `acme/site` both list, signs a pass of `web:test` for `acme/site`, and a publish in `acme/shop` reads it
- **THEN** the publish refuses it, naming the result and both addresses

#### Scenario: A result that names no repository

- **WHEN** a build record carries a result by a listed signer whose entry `executor` has no `repository`
- **THEN** the result counts for nothing, and the refusal says that it names no repository

#### Scenario: A result that says there is no address

- **WHEN** a result whose `repository` is null is read for `https://github.com/acme/shop`
- **THEN** it counts for nothing

#### Scenario: Another spelling of one address

- **WHEN** a result names `https://github.com/Acme/Shop` and is read for `https://github.com/acme/shop`
- **THEN** it counts

### Requirement: A test with no address counts by this computer's own key alone

A test that timber signs and that says that its repository has no address SHALL
count only in a repository with no address, and only where the key by which this
computer's own Sluice signs made it, as a result of the merge queue does
(`a-result-with-no-address-counts-by-the-computers-own-key-alone@75fa635e071e`).

#### Scenario: Another computer's test

- **WHEN** a repository with no remote reads a test that says so, signed by the key of another computer that its policy lists
- **THEN** the test counts for nothing

### Requirement: This computer's own key is the one that sluice signs by

The key by which a result with no address counts SHALL be the one that
`[signing]` of sluice's own host file names, `sluice/config.toml` beside
timber's configuration folder, read where such a result asks for it. A reader
of a proof or of followed claims SHALL count no result with no address.

#### Scenario: No address on either side

- **WHEN** a result whose `repository` is null is read in a repository with no address
- **THEN** it counts where the key of this computer's own sluice signed it, and by any other key it counts for nothing, and the refusal says that another key than this computer's own signed it

### Requirement: Each reader of a signed result asks its repository

A publish, a build record that carries a result, each check of a move, a
layout, `timber verify`, the check of a proof, and a push and a sync of cache
entries SHALL each hold a result to its repository, and a replay and the result
that it stands for alike. Each SHALL ask it of a result that the landing's
commit names, and of one that the landing recorded where no landing names any.
A prune, which counts no result, SHALL keep what each result names whatever its
repository.

#### Scenario: A push of another repository's result

- **WHEN** the landing in `acme/shop` names a signed result whose `repository` is `https://github.com/acme/site`, and a push runs after it
- **THEN** the push is refused naming both addresses, and writes no entry

### Requirement: A result of another repository is told and carried nowhere

A sync SHALL answer a result that it does not take beside its entries, with
why. No build record and no link SHALL name a result of another repository.

#### Scenario: A sync of a landing that names no result

- **WHEN** no landing names a result, and the landing in `acme/shop` recorded a pass of `https://github.com/acme/shop` on one build and one of `https://github.com/acme/site` on another
- **THEN** a sync renders the first build's entry alone, and answers the second result as not taken, naming both addresses

#### Scenario: A replay by another repository's run

- **WHEN** a pass of another commit is answered only by a replay whose run names another repository
- **THEN** a sync, a push and a publish take no build from that pass, and each says which repository the replay names

### Requirement: Another builder's claim is held to no name

timber SHALL ask no name of a build record that another builder signs, and
SHALL carry each claim of another party as it was made. The provenance that
carries a result SHALL itself name the repository and the component.

#### Scenario: A carried result

- **WHEN** a build record that names `acme/shop` and `web` carries a passing result of sluice's for `acme/shop`
- **THEN** the result counts, and its envelope is the one that sluice signed, byte for byte
