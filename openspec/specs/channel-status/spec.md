# channel-status Specification

## Purpose
What `timber status` answers of a branch's channels: every channel the
policy at the landed head declares, each with its version, the chain
that put it there and the notes of each version it moved to, each
channel answered on its own, one answer as of when it was read for every
reader and every surface, asking no signer or target and writing nothing
but the host's copy (36, 56, 58 to 60, 134, core.31).

## Requirements

### Requirement: Status names the merges that wait for a version

Status SHALL show, under each component that the policy at the branch's landed
head declares, each merge of the branch that changed it since its newest
version, the newest first, and nothing where none did. Merges that cannot be
read SHALL be that component's answer and stop no other part.

#### Scenario: Two merges with no version

- **WHEN** two merges changed `lib` since its newest version, and a page of documents merged after them
- **THEN** status shows under `lib` that 2 merges wait for the next version, by name, and `--json` holds them under `waiting`

#### Scenario: The next version is made

- **WHEN** a later merge of `lib` is published
- **THEN** status shows no merge that waits for `lib`

### Requirement: Status shows every channel the policy declares

Status SHALL answer, for the branch asked (by default `main`), the
landed revision at the branch's head that its policy was read at, and
every channel the policy at that revision declares, as the policy seam
lists them (131): each with the component it belongs to (125), how it
moves, and the channel it is bound to where it is one (37, 83), and
either the one version its chain's head moved it to, by version and
index, or that it is empty (31, 101).

#### Scenario: Two channels, one promoted

- **WHEN** the policy declares `beta` and `stable` of one component, and the drive store holds two promotions of `stable` and none of `beta`
- **THEN** status names both, `beta` empty and `stable` at the version and index of its second promotion, each with its component and how it moves

#### Scenario: A host that never published

- **WHEN** status is asked on a host whose record holds nothing, of a repository whose promotion chain holds a promotion
- **THEN** the channel is shown at its version, and the record's part of the answer is absent naming the record, apart from the channels

#### Scenario: A policy that declares no channel

- **WHEN** the policy at the landed head declares no channel
- **THEN** status answers an empty list of channels, never absent

#### Scenario: A head not landed

- **WHEN** the local branch's head is a revision the landing has not landed
- **THEN** the channels' part is refused naming the branch and the revision, and the record's part still answers

### Requirement: Status of a branch shows its own channel and preview

Where status is asked of another branch than the default one, it SHALL show the
branch's own channel and preview alone, and `timber policy` the branch's own
channel alone
(`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`).

#### Scenario: A bolt's status

- **WHEN** `bolt/x`'s policy names `beta` and `alpha/x`, and `timber status --branch bolt/x` runs
- **THEN** it shows `alpha/x` and the preview of `bolt/x`, and neither `beta` nor what follows it

### Requirement: Each channel shows the chain that put it there

Beside a channel's version, status SHALL show every promotion of its
chain, newest first, each with the version and index it moved to and
from (none for the first), its claim's digest and its predecessor's,
who asked, which is the signer that its envelope names or, for a person's
move, the fingerprint of the key that its signature carries, the policy
revision it was judged
under with the claims that satisfied it, and when (33, 105). Status
SHALL reach no signer and no ledger to show it.

#### Scenario: A move and a move back

- **WHEN** `stable` was promoted to 0.1.0, then 0.2.0, then back to 0.1.0
- **THEN** status shows `stable` at 0.1.0 with three promotions, newest first, the last moving from 0.2.0, each naming its claim and predecessor

#### Scenario: A member's move

- **WHEN** the head of `stable`'s chain is a person's move whose signature carries the key `SHA256:q1Zr…`
- **THEN** status shows that promotion signed with `SHA256:q1Zr…`, and neither a signer profile nor the keys' seam is asked anything

### Requirement: Every reader gets one answer as of when it read

Status SHALL say when it asked, as a time in UTC, `asked_at` in its JSON,
and every reader of one drive's store
SHALL see one version per channel (36). Where the drive store answers a
chain as last read, status SHALL show that chain, saying when it was
read and carrying the store's own words verbatim, and SHALL never show
it as refused or as empty (36, 60, 61).

#### Scenario: Two machines, one answer

- **WHEN** one checkout promotes and a second checkout of the same repository on the drive, which never published, asks status
- **THEN** both answer the same version and chain for every channel

#### Scenario: The ledger's remote cannot be reached

- **WHEN** the landing answers the branch's head landed, and the drive store answers a chain as last read at a moment with its sync's words
- **THEN** the channel is shown at the version of the chain as last read, with that moment, `read_at` in the JSON, and those words, and nothing is shown refused

#### Scenario: The landing cannot be read

- **WHEN** the landing answers unreadable with its source's words
- **THEN** the channels' part is unreadable carrying those words verbatim, never refused, the record's part answers, and status exits 0

### Requirement: Each channel's answer is its own

Status SHALL answer each channel apart: a chain the drive store cannot read
SHALL be that channel's unreadable answer with the drive store's words, a
fork the drive store refuses that channel's refusal naming the claims, and a
channel never promoted empty, and SHALL never answer one as another
(58, 59, 105, core.19). One channel's answer SHALL leave every other
channel shown as it is.

#### Scenario: One chain cannot be read

- **WHEN** the drive store answers `beta`'s chain unreadable with the words `fatal: unable to access` and `stable`'s chain as held
- **THEN** `beta` is shown unreadable carrying those words verbatim, `stable` is shown at its version, and status exits 0

#### Scenario: A forked chain

- **WHEN** the drive store refuses `stable`'s chain as a fork
- **THEN** `stable` is shown refused naming both claims, and never empty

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

### Requirement: Every surface gets the same status from the one core

The command line's `--json` answer and the served page's JSON SHALL be
the core's status answer, value for value, and the page SHALL render
that answer and compute nothing of its own (56, 57, core.31).

#### Scenario: The command line and the page

- **WHEN** status is asked through the command line with `--json` and through the served page's JSON over one binding
- **THEN** each equals the core's answer to the same question, value for value but for the moment each asked, which lies between the moments before and after the asking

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

### Requirement: Status says when the landing was fetched

The channels' part of status SHALL say how the landing of the branch's
head was read: from the landing itself, or from the host's copy as last
fetched, with when it was fetched, as a time in UTC, and the remote's words verbatim; the
channels SHALL then be shown as for a landing read from its remote, on
the command line, in its JSON and on the host's page alike (36, 56, 57,
60, 77). Where git's own copy alone holds the head, it SHALL say `merged` with
the commit's time.

#### Scenario: A pull, and then no remote

- **WHEN** a pull brought the head, which timber's copy lacks, and the remote does not answer
- **THEN** status says `landing: merged <time>`, the commit's, with the remote's words, and never that it was fetched then

#### Scenario: The landing's remote cannot be reached

- **WHEN** the landing answers the branch's head landed from its copy as last fetched, with a time and the remote's words
- **THEN** status shows every channel the policy declares, says the landing was read as last fetched at that time in UTC with those words verbatim, shows nothing refused, and exits 0

#### Scenario: Cut off from both remotes

- **WHEN** a machine that read the landing from its remote and each chain from the drive's store is cut off from both, and asks status
- **THEN** every channel is shown at the version of its chain as last read, the landing and each chain saying when they were fetched, and the page and `--json` give the same answer as the command line

#### Scenario: The head not landed as last fetched

- **WHEN** the landing answers the branch's head not landed from its copy
- **THEN** the channels' part is refused naming the copy's time and the remote's words, saying to ask again, and the record's part answers

### Requirement: A channel's changelog is its chain read with each promotion's notes

Beside each channel whose chain holds a promotion, status SHALL answer
the notes of every version the chain moved the channel to, once per
version, by version and index, so each promotion of the chain is shown
with who asked and the notes of the version it moved to (134, 33). A
channel that is empty, or whose chain is not answered, SHALL answer no
notes.

#### Scenario: Two promotions, two versions' notes

- **WHEN** two versions are published and `stable` is promoted to the first and then the second
- **THEN** status answers `stable`'s notes for both versions, each byte for byte the bytes of the `notes` artifact that version's index names in the fake store, and each promotion of the chain names its asker

#### Scenario: A move back

- **WHEN** `stable` is promoted to 0.1.0, then 0.2.0, then back to 0.1.0
- **THEN** status answers notes for 0.1.0 and 0.2.0 once each, and the three promotions are each shown with the notes of the version they moved to

#### Scenario: An empty channel

- **WHEN** the policy declares `beta` and its chain holds no promotion
- **THEN** status answers `beta` empty with no notes

#### Scenario: On the command line

- **WHEN** `timber status` is asked as text and with `--json` after a promotion
- **THEN** the text prints the notes of the version the promotion moved to indented beneath the promotion's line, and the JSON carries each version's notes beside the channel in the one answer form

### Requirement: The changelog's notes are rendered from git on any machine

Status SHALL render a version's notes in the changelog from the
repository's history alone: the version's tag that the branch's landed
head reaches, its revision landed, the commits the version rule derives
there under the policy file that revision holds, rendered by the rule's
tool as a publish renders them (21, 63, 134). It SHALL ask no store,
signer or target for them and write nothing (60, core.32), so every
reader of one promotion chain and one history is shown the same notes
(36).

#### Scenario: A host that never published

- **WHEN** one machine publishes and promotes a version, and a second machine whose record holds nothing asks status of the same repository
- **THEN** the second machine answers the same notes for that version as the first

#### Scenario: The store unreachable

- **WHEN** every operation of the store is unreadable and status is asked of a channel promoted twice
- **THEN** status answers the same notes it answered before, and the store and signer record no call

### Requirement: Each version's notes in the changelog are their own answer

A version whose notes cannot be read SHALL answer them unreadable naming
what could not be read: its tag where the history the landed head
reaches holds none, a commit the history no longer holds, or the
landing's or the policy file's own words; it SHALL never answer them
empty or absent (58, 59, core.19). The channel's version, its chain and
every other version's notes SHALL be shown as they are.

#### Scenario: A tag the history does not hold

- **WHEN** a channel's chain moved it to two versions and the local history no longer holds the tag of the first
- **THEN** the first version's notes are unreadable naming its tag, the second's are answered, and the channel is shown at its version with its whole chain

#### Scenario: A commit the history no longer holds

- **WHEN** a version's notes would be rendered from a commit the local history does not hold
- **THEN** that version's notes are unreadable naming the commit, and status exits 0

### Requirement: Asking reaches no signer or target and writes nothing but the host's copy

Status SHALL ask the landing, the policy and the drive store, and SHALL ask
the bound store, no signer and no target anything (60, rule core.32).
It SHALL record nothing through the drive store, and write nothing but what
the drive's store keeps of its own copy on the host. With the bound
store unreachable it SHALL answer the same channels, chains,
installations and record (S10).

#### Scenario: The store unreachable

- **WHEN** every operation of the bound store is unreadable and status is asked
- **THEN** status answers the same channels, chains, installations and record it answered before, nothing is refused, no signer signs anything, and the targets record no call

#### Scenario: Nothing written but the copy

- **WHEN** status is asked
- **THEN** the drive store records no append, publish, report or refusal, and the store records no call

### Requirement: Status reads each channel from the promotion chain, and one component's when asked

A channel's version SHALL be read from the drive store alone, never from a
name in the store (101, 106). Asked for one component, status SHALL
show that component's channels alone.

#### Scenario: A name in the store behind the chain

- **WHEN** `stable`'s name in the store names 0.1.0's index while its chain's head moved it to 0.2.0
- **THEN** status shows `stable` at 0.2.0 and its index

#### Scenario: One component asked

- **WHEN** the repository declares `lib` and `web`, each with a channel `beta`, and status is asked for `lib`
- **THEN** status shows `lib`'s `beta` alone

### Requirement: Status takes the landing's answer as the landing seam gives it

Status SHALL take the landing's answer as the landing seam gives it:
where the landing cannot be read, the channels' part SHALL be unreadable
carrying the landing's words, never refused, and the record's part
SHALL still answer (58, 59, 77).

#### Scenario: An unreadable landing beside a record

- **WHEN** the landing answers unreadable with its source's words, and the host's record holds two versions
- **THEN** the channels' part is unreadable carrying those words, and the record's part answers both versions

### Requirement: A row carries the channels' own answer, and no surface makes one

Where the channels' part is not answered, the row SHALL carry that
answer in place of the heads. A surface SHALL compute no row of its own
(56, core.31).

#### Scenario: A row whose channels were refused

- **WHEN** a repository's status answers its channels' part refused, naming the branch and a revision the landing has not landed
- **THEN** its row carries that refusal in place of the heads

#### Scenario: The served root's row

- **WHEN** the serving process answers a repository's row at its root
- **THEN** the row is the core's row of that repository's status answer, value for value

### Requirement: Status answers the drive and its store's sync

Status SHALL name the drive it read and its store, and answer the
store's sync as the drive store gives it, beside the channels, on the command
line, in its JSON and on the host's page alike. A sync the drive store
cannot answer SHALL be its own unreadable part, and the rest SHALL
stand.

#### Scenario: The drive local

- **WHEN** status is asked with no drive named
- **THEN** its answer names the drive `local`, the store `timber_local`, and a sync of no backend

#### Scenario: A bindings file that cannot be read

- **WHEN** the host's bindings file cannot be read and status is asked with no drive named
- **THEN** the channels' part is unreadable naming the file, and the answer still names the drive `local` and the store `timber_local`, as text and in its JSON

### Requirement: Each channel shows the installations its followers see

Status SHALL answer, with each channel it shows, the installations its
followers see as the policy's channels answer them at the landed head,
in that order, and none where it names none
(`a-follow-carries-where-the-publisher-runs-each-version`). It SHALL
show every installation the policy declares whether a channel's
followers see it or not, since status is the publisher's own read.

#### Scenario: Stable's followers see production

- **WHEN** the policy at the landed head declares `production` and `staging`, and `stable` names `production` as the installation its followers see
- **THEN** status answers `stable` with `production` as the installation its followers see, and both installations in its installations part

### Requirement: The installations a channel's followers see on the command line

`timber status` SHALL print the installations a channel's followers see
on the channel's line, after its policy, binding and prereleases, as
`followers see` then the names joined by `and`, and nothing of it for a
channel whose followers see none; `--json` SHALL carry them with the
channel as `followers_see`, as the policy's channels answer writes it,
and no `followers_see` for a channel that names none (57).

#### Scenario: Two channels, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json`, and the policy's `stable` names `production` and `staging` as the installations its followers see while `beta` names none
- **THEN** the text prints `followers see production and staging` on `stable`'s line and nothing of it on `beta`'s, and the JSON carries `stable`'s `followers_see` as `["production", "staging"]` and no `followers_see` for `beta`

### Requirement: Status shows each required check of the newest version

Status SHALL answer, with each channel whose policy requires a check, the
newest version that the channel can take, its revision and each required
check, in the policy's order, as passed, failed or missing, a passed or
failed one naming who made the result, as the check of a move judges it.
A channel that requires no check SHALL carry no such part.

#### Scenario: One of each

- **WHEN** `stable` requires `cli:test-tools`, `cli:test-e2e` and `cli:test-perf` from `forge`, and at the revision of the newest version of `beta` `forge` passed the first, failed the third and recorded nothing of the second
- **THEN** status answers `stable` with that version, `cli:test-tools` passed by `forge`, `cli:test-e2e` missing and `cli:test-perf` failed by `forge`

#### Scenario: beta requires none

- **WHEN** `beta`'s policy requires no check
- **THEN** status answers `beta` with no checks, and asks the landing for no result on its account

### Requirement: The newest version is of the channel followed

The version whose checks status shows SHALL be the newest that the chain of
the channel it is bound to moved to; for a channel bound to none, the newest
that its component's record holds as published. It SHALL be one of the
default branch's own, or of the bolt whose own the channel is. Its revision
SHALL be the one its record names. Where there is none, the checks SHALL be
absent naming the channel followed or the component.

#### Scenario: A bolt published a higher number

- **WHEN** `main` published 1.4.0-alpha.2 and `bolt/x` 1.4.0-bolt.x.1 and 1.5.0-bolt.x.1, and `stable` is bound to no channel
- **THEN** status shows the checks of 1.4.0-alpha.2 for `stable`

#### Scenario: beta moved back

- **WHEN** `beta`'s chain moved to `1.4.2`, `1.4.3` and back to `1.4.2`, and `stable` is bound to `beta`
- **THEN** status shows the checks of `1.4.3` for `stable`

#### Scenario: beta holds no version

- **WHEN** `stable` is bound to `beta`, whose chain is empty
- **THEN** `stable`'s checks are absent naming `beta`

### Requirement: A channel's checks are an answer of their own

A part of a channel's checks that cannot be read SHALL be the checks'
answer with its source's words, and the channel's chain, its notes and
every other part SHALL answer as before, with exit 0. Results that the
landing answers as last fetched SHALL be shown with the time they were
fetched and the landing's words (58, 59).

#### Scenario: The landing's results unreadable

- **WHEN** the landing answers the results at the version's revision unreadable with the words `no route`
- **THEN** `stable`'s checks are unreadable with `no route`, its chain is shown as before, and `timber status` exits 0

#### Scenario: The landing as last fetched

- **WHEN** the landing answers a pass of `cli:test-tools` as last fetched
- **THEN** `stable` shows it passed, with the time of the fetch and the landing's words

### Requirement: A channel's checks print under its line

`timber status` SHALL print under the channel's line the version whose
checks it shows and one line for each required check, with its standing
and its signer, and at the end of a missing one's line the command that
asks for it; `--json` SHALL carry them with the channel as `checks`, the
command as `ask`, and no `checks` for a channel that requires none (57).

#### Scenario: As text and as JSON

- **WHEN** `timber status` is asked as text and with `--json`, and `live` of `shop` requires `shop:load-test`, passed by `ci`, and `shop:accessibility`, missing, of `2.4.0`
- **THEN** the text prints under `live`'s line `2.4.0`, `shop:load-test` passed by `ci` and `shop:accessibility` missing with `timber qualify 2.4.0 --for live --component shop`, the JSON's `checks` carries the same, and `beta` prints and carries none

### Requirement: Status gives the command for a missing check

Where a required check is missing, status SHALL answer with the channel's
checks the command that asks for it, `timber qualify <version> --for
<channel>`, with `--component <name>` where the channel names a component.
Where none is missing, it SHALL answer no command.

#### Scenario: A declared component

- **WHEN** `live` of `shop` requires `shop:accessibility`, which is missing of `2.4.0`
- **THEN** its checks carry `timber qualify 2.4.0 --for live --component shop`

#### Scenario: Failed alone

- **WHEN** each check not passed has failed
- **THEN** the checks carry no command

### Requirement: Status shows a check as passed, failed or missing alone

Status SHALL show a required check as passed, failed or missing. It SHALL
not say that a check runs or waits, and SHALL ask the landing to run none.

#### Scenario: A check that was asked for

- **WHEN** `timber qualify` asked for `shop:accessibility`, which now runs, and status is asked
- **THEN** it shows `shop:accessibility` missing with the command, says nothing of a run, and the landing is asked for its results alone

### Requirement: Status counts a move's results only where the move counts

Status SHALL count the results that a channel's newest move names only
where that move counts by its signature, its run and its place in the
chain, as an apply checks them by the same code. The results of any other
move SHALL be judged as if no move had named them. Status SHALL ask no
version's store for this (`offering-is-never-trusting`).

#### Scenario: A forged move beside a failure

- **WHEN** `ci` passed `shop:load-test` at the revision of `2.4.0` and then failed it there, and `live`'s newest move, to `2.4.0`, names that pass and is signed by one the policy names for no move
- **THEN** status shows `shop:load-test` failed by `ci`, and an apply refuses the move

#### Scenario: A forged move that names an expired signer's pass

- **WHEN** `ci`'s identity has expired, and `live`'s newest move names its pass of `shop:load-test` and is signed by one the policy names for no move
- **THEN** status shows `shop:load-test` missing

#### Scenario: A move that counts

- **WHEN** a member whom the policy lets sign it moved `live` to `2.4.0` naming the pass, and `ci` then failed the check there
- **THEN** status shows `shop:load-test` passed by `ci`

#### Scenario: A move whose signature cannot be told

- **WHEN** the signer seam cannot read what it tells the move's signature by
- **THEN** `live`'s checks are unreadable with its words, and the rest of status is answered

### Requirement: Status and verify count a move as an apply does

Where `timber status` or `timber verify` counts what a recorded move
counted, it SHALL count the move by the tests that an apply makes of it, its
key's standing in the ledger among them, the ledger and the signed policies
as last read. Where a check could not see a revocation, the answer of each,
and of `timber sync`, SHALL warn, as text and as `warnings` of its JSON
document.

#### Scenario: A head whose key was revoked first

- **WHEN** the head of `live`'s chain counted a pass, and its key was revoked before any head held it
- **THEN** `timber status` tells `live`'s checks without what that move counted

#### Scenario: A host with no copy of the ledger

- **WHEN** the policy pins a domain whose ledger the host lacks, and `studio`'s listed key moved `live`
- **THEN** `timber status`, `timber verify` and `timber sync` each warn that a revocation of `studio`'s key can't be seen

### Requirement: Status prints each version of a move on one line

As text, status SHALL print each version that it reads from a move or from an
installation's report as a command prints a name from outside: the version a
channel is at, the versions a promotion moved it to and from, the version an
installation should run or waits for, and the version it runs. The page and
the JSON document SHALL hold each as they write every string.

#### Scenario: A channel at a version that holds a line's end

- **WHEN** the version of a channel's newest move is `1.0.0`, a line's end and then `::error::x`
- **THEN** status prints the channel's line and the promotion's line each as one line, with the line's end as `\n`, and no line begins with `::`

#### Scenario: A move from such a version

- **WHEN** a channel moved from that version to `1.0.1`
- **THEN** the promotion's line names `1.0.1` and then that version on the same line, with the line's end as `\n`

#### Scenario: An installation of such a version

- **WHEN** an installation runs that version by its report, and follows a channel at it
- **THEN** the installation's line is one line that names the version twice, each with the line's end as `\n`

#### Scenario: A version that holds nothing to escape

- **WHEN** the version is `0.61.0-rc.1+build.5`
- **THEN** status prints it character for character
