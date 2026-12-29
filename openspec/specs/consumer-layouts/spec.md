# consumer-layouts Specification

## Purpose
Fills a checkout's consumer layouts from the store with the versions its
lockfiles pin, each judged under the consuming repository's own layout
policy, else the publisher's, else the given, every claim read through
the signers the consumer's file names for it, else through the host's
own signer and the signers its bindings name, so a client reads only
what the policy admits, and keeps on the host what each layout holds
(47 to 51, 61 to 63, 99, 113, 118, C.10).

## Requirements

### Requirement: A layout holds the lockfile's versions and no other

For each bound projection whose pinned answers pins or ranges for the
checkout, sync SHALL render that ecosystem's layout from the pinned
versions the policy admits, the version held for each range, and the
versions the family requires of what is held, and no other, and SHALL
ask the store only for what the pins name, and for the versions of a
name only where a range is not met by what the layout holds (50, S4,
137).

#### Scenario: S4, a lockfile's versions and no other
- **WHEN** a checkout whose lockfile pins two family versions that require nothing of the family is synced, the store holds a third version of the same name, and the policy admits all three
- **THEN** the layout holds exactly the two pinned versions, the store was asked nothing about the third, and the layout's place names no host

#### Scenario: No lockfile, no layout
- **WHEN** a checkout is synced and a bound projection answers pinned absent
- **THEN** no layout of that ecosystem is rendered, recorded or named in the answer as refused or unreadable

### Requirement: A pin is found by ecosystem, name and version alone
Each pin SHALL be resolved through the store name
`artifact/<ecosystem>/<name>@<version>` to the version's index, and the
artifact of that ecosystem and name found in the index by its metadata
(138, 4). The digests resolved SHALL be the ones the layout records
(core.4). A name that resolves to anything but an index naming that
artifact SHALL be unreadable, naming the name and the digest.

#### Scenario: A pin resolved through its index
- **WHEN** a pin's name resolves to an index naming an artifact of that ecosystem, name and version
- **THEN** the layout holds that artifact, and the record names the index's and the artifact's digests

#### Scenario: A name at something that is no such index
- **WHEN** a pin's name resolves to a digest holding no index, or an index naming no artifact of that ecosystem and name
- **THEN** that pin is answered unreadable naming the name and the digest, and nothing is rendered from it

### Requirement: A pin the store does not name is absent
A pin whose name the store holds under neither the owner's name nor
its upstream name, and which the pull-through cache does not fetch, as
where the host binds no upstream for its ecosystem or the upstream holds
none, SHALL be answered absent, naming the name, never refused; every
other pin SHALL be judged and rendered all the same, and an absence SHALL
not count against the sync (51, 58).

#### Scenario: A third-party pin
- **WHEN** a lockfile pins a family version the store names and a package timber never published nor kept, on a host that binds no upstream for its ecosystem
- **THEN** the family version is held, the other pin is answered absent naming its name, and the sync answers no refusal

#### Scenario: A third-party pin through the pull-through cache
- **WHEN** the same lockfile is synced on a host that binds an upstream for its ecosystem, which holds that package's version
- **THEN** the package is fetched, kept and judged under the policy for upstream packages, and is held or refused, never absent

### Requirement: The consumer's own layout line at its landed revision
Where the consuming repository's policy file at the landed revision sync
runs for writes a policy for layouts, every version of every layout of
the checkout SHALL be judged under it, read once per sync and never from
the checkout (113, 65, core.22).

#### Scenario: The policy read at the landed revision
- **WHEN** a checkout whose working tree changes the policy file is synced for a landed revision whose layout line requires a claim the working tree's does not
- **THEN** the policy was asked at the landed revision, and a version lacking that claim is refused

#### Scenario: The consumer's line over the publisher's
- **WHEN** a consumer whose file writes a layout line requiring provenance syncs a version whose index carries a layout-policy claim requiring a promotion, by a signer the consumer reads one through
- **THEN** the version is judged under the consumer's own line, and the answer and the record name it at the consumer's revision

### Requirement: A consumer whose file names signers reads under its file alone
A consumer whose policy file names signers SHALL read under its file
alone: every claim it reads, the publisher's layout-policy claim and
each claim a policy requires among them, SHALL count only through the
signers its file names that may make that claim, verified by the keys
its file names (C.10, 116, core.7).

#### Scenario: The file's signers alone
- **WHEN** a consumer whose file names `ci` for promotion and writes no layout line, on a host that trusts `box`, syncs a version whose index carries a promotion by `box` alone
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `ci` alone

### Requirement: A claim the file names no signer for is read through the host's trust
For a claim its file names no signer for, and for every claim where it
has no policy file, a consumer SHALL read through the host's trusted
signers: the host's own signer and the signers its bindings name, each
allowed that one claim, so a host consumes what it published itself
(C.10, 118).

#### Scenario: A claim the file names no signer for
- **WHEN** a consumer whose file names `curator` for layout policies and no signer for provenance, on a host that trusts `box` alone, syncs a version whose index carries `curator`'s layout-policy claim requiring provenance by `laptop` or `box`, and whose artifact carries a provenance by `laptop` alone
- **THEN** the version is judged under the publisher's policy and refused naming provenance as the claim found wanting, checked against `box` alone

### Requirement: The publisher's policy where the consumer writes none
Where the consuming repository writes no layout policy, with no policy
file or a file with no layout line alike, each version SHALL be judged
under the publisher's policy for layouts, read from the layout-policy
claim on its index (113). Only such a claim by a signer the consumer
reads layout-policy claims through SHALL count; any other is kept,
never counted (C.10, 118, 9). Two counted claims of different content
SHALL be unreadable, naming both, neither chosen.

#### Scenario: Judged under the publisher's policy
- **WHEN** a consumer with no policy file, on a host that trusts the signer `ci`, syncs a version whose index carries a layout-policy claim by `ci` requiring a promotion by `ci`, and a promotion by `ci` that counts as its move
- **THEN** the version is held, and the answer and the record say it was judged under the publisher's policy at the revision the claim names

#### Scenario: A consumer file with no layout line
- **WHEN** a consumer whose file names `ci` for promotion, no signer for layout policies and no layout line, on a host that trusts `ci`, syncs a version whose index carries a layout-policy claim by `ci`
- **THEN** the version is judged under the publisher's policy, not the consumer's given

#### Scenario: A publisher's policy the host does not trust
- **WHEN** a consumer with no policy file syncs a version whose only layout-policy claim was made by a signer the host's bindings do not trust
- **THEN** the claim is not counted and stays attached, and the version is judged under the given

#### Scenario: Two publisher's policies on one index
- **WHEN** a version's index carries two layout-policy claims of different content, each by a signer the consumer reads one through
- **THEN** that version is answered unreadable naming both claims, and it is not held

### Requirement: A publisher's required claim counts through a signer the consumer reads it through
Each claim the publisher's policy requires SHALL count only through a
signer that policy names and the consumer reads that claim through too,
its file's signers for it, else the host's trusted signers, verified by
the key the consumer reads it by (C.10, core.7).

#### Scenario: A required claim by a signer the host does not trust
- **WHEN** a consumer with no policy file, on a host that trusts `ci` alone, syncs a version whose counted publisher's policy requires a promotion by `ci` or `box`, and the only promotion is by `box`
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `ci` alone

### Requirement: Only versions whose claims satisfy the policy are held
A version SHALL be held only when, for each claim the policy requires,
in the policy's order, a claim attached to the version's index or to the
artifact counts: made by a signer the policy names for that claim and
allowed its kind and check (47, 9, 116, core.7). A claim by an expired
signer SHALL count and be reported expired
(81, a-lapsed-signers-signature-is-made-and-expired).

#### Scenario: Every required claim counts
- **WHEN** the policy requires a promotion by `ci` and provenance by the build host's signer, and the index carries a promotion by `ci` that counts as its move and the artifact the build host's signer's provenance
- **THEN** the version is held

#### Scenario: A claim by a signer the policy does not name
- **WHEN** the only promotion on a version's index is by a signer the policy does not name
- **THEN** the version is not held, and the claim stays attached as it was

### Requirement: A refused version is answered naming the claim found wanting
A version the policy refuses SHALL be answered to whoever ran sync,
naming the version, its index's digest, the first required claim in
the policy's order that no attached claim satisfies, and the signers
checked (99, 58). A version held by an earlier sync and refused now
SHALL leave the layout (47).

#### Scenario: A version that fails the policy
- **WHEN** a pinned version lacks the promotion the policy requires first and carries the provenance it requires second
- **THEN** the answer names the version, the index, the promotion as the claim found wanting and the signers it was checked against, and the layout does not hold the version

#### Scenario: A version refused after it was held
- **WHEN** a layout holds a version and the consumer's policy, landed since, requires a claim the version lacks, and the checkout is synced again
- **THEN** the version is answered refused and the layout no longer holds it

### Requirement: A layout that cannot be refreshed answers what it holds
When the policy, or the store for any pin of a layout, cannot be read,
or the render fails, that layout SHALL be left as it was, and sync SHALL
answer what it holds, when it was last rendered and under which policy,
from the host's record, beside the unreadable answer that stopped it;
it SHALL never answer an absent version as refused or a refused one as
absent (51, 58, 59, S10).

#### Scenario: The store unreachable
- **WHEN** a checkout's layout was rendered holding one version and the store cannot be reached on the next sync
- **THEN** the layout's files are unchanged, and the answer names that version as held, the time of the last render, the policy it was rendered under, and the store's own words, and names nothing refused

#### Scenario: Never rendered and unreachable
- **WHEN** a checkout that has no layout yet is synced while the store cannot be reached
- **THEN** the answer says the layout holds nothing and was never rendered, beside the store's own words

### Requirement: The host keeps what each layout holds
After each render, the host SHALL keep one file per layout under the
checkout's own git directory naming the ecosystem, the place, when it
was rendered, the policies it was rendered under, each version held
with its index's and artifact's digests, or a public package's
artifact's digest and upstream name, and each refused with its claim
found wanting; it SHALL be readable with a file reader and no timber
process, and hold no credential (61, 62, 64, core.20).

#### Scenario: The record read with a file reader
- **WHEN** a layout has been rendered
- **THEN** the checkout's git directory holds one file for it, in a form a program reads, naming every version held and refused and the policy and time of the render

#### Scenario: Two checkouts keep their own
- **WHEN** two worktrees of one repository pin different versions and each is synced
- **THEN** each worktree's record and layout hold its own pins alone

#### Scenario: A public package in the record
- **WHEN** a layout holding one family version and one public package fetched through the pull-through cache has been rendered
- **THEN** the record names the family version with its index's and artifact's digests under the layout's policy, and the public package with its artifact's digest and its upstream name under the policy for upstream packages

### Requirement: The record is rebuilt by the next sync
The record of rendered layouts SHALL be deletable, and the next sync
SHALL write it again to the same state from the store, git and the
lockfiles, but for the time of the render (63, S12).

#### Scenario: The record deleted
- **WHEN** a layout's record is deleted and the checkout is synced again with nothing else changed
- **THEN** the record holds the same versions, refusals and policy as before, and the layout the same files

### Requirement: A layout's place is in its checkout and names no host
Each ecosystem's layout SHALL be rendered at `.timber/layouts/<ecosystem>/`
under the checkout's working tree, a place the same on every host, and
`.timber/` SHALL ignore itself to git, so the consumer's configuration
names the layout once and its lockfile names no host (49, S4, core.18).

#### Scenario: The place of a layout
- **WHEN** a checkout is synced on two hosts at different paths
- **THEN** each layout is at `.timber/layouts/<ecosystem>/` relative to the working tree on both, and `git status` shows nothing under `.timber/`

### Requirement: A range is held at the newest admitted version within it

For a range pinned answers, sync SHALL list the name's versions in the
store, keep those the projection answers satisfy the range, and judge
each under the layout's policy, newest first by the projection's
ordering, until one is admitted, and hold that one; none where the listing is empty or none
within it is admitted (137, 138, 140, 23).

#### Scenario: The newest admitted within a range
- **WHEN** a checkout's manifest declares `site` by a range within which the store names 1.0.0 and 1.1.0, which the policy admits, and 1.2.0, which it refuses, and names 2.0.0 outside it
- **THEN** the layout holds `site` 1.1.0 alone, sync's answer names the range holding 1.1.0 and 1.2.0 refused naming the claim found wanting, 2.0.0 was never judged, and the sync answers no refusal

#### Scenario: A range the store names nothing within
- **WHEN** a checkout's manifest declares a range of a name the store's listing answers with the empty list
- **THEN** the layout holds no version of it, and sync's answer names the range holding none

### Requirement: What a held version requires is held through every level

For every version a layout holds, sync SHALL ask the projection what it
requires of the family and hold each range so answered by the same rule,
level by level, until nothing held requires a range the layout does not
meet; a range SHALL be met where the layout holds a version of its name
the projection answers satisfies it (137, 140). Where the projection
answers requires absent, the version SHALL require nothing.

#### Scenario: A pinned version's dependencies, two levels down
- **WHEN** a checkout's lockfile pins `app` 1.0.0, which requires `lib` by a range the store names 1.0.0 and 1.1.0 within, and `lib` 1.1.0 requires `base` by a range the store names 0.3.0 within
- **THEN** the layout holds `app` 1.0.0, `lib` 1.1.0 and `base` 0.3.0, and sync's answer names `lib`'s range as required by `app` 1.0.0 and `base`'s by `lib` 1.1.0

#### Scenario: A range met by what the layout holds
- **WHEN** a checkout's lockfile pins `app` 1.0.0 and `lib` 1.0.0, and `app` 1.0.0 requires `lib` by a range 1.0.0 is within
- **THEN** the layout holds `app` 1.0.0 and `lib` 1.0.0, and the store was asked for no listing of `lib`

### Requirement: A version a served layout lacks is rendered on the request

When a served layout's client asks for a version the layout lacks, the
core SHALL resolve that one version as a pin is resolved, judge it under
the policy "The policy a version a served layout lacks is judged under"
names, and, where the policy admits it, hold that version and the
family packages it requires, by the loop a sync's render runs through
every level, and render the layout holding what it held and those, and
record them (115, 50, 137).

#### Scenario: A miss the policy admits
- **WHEN** a layout holding `1.4.0` of a name is asked for `1.3.0`, which the store names and the policy admits
- **THEN** the layout holds `1.3.0` and `1.4.0`, the record names both, and the store was asked about `1.3.0` alone

#### Scenario: A miss that requires a name the layout lacks
- **WHEN** a layout holding `@family/widget` `1.4.0` is asked for `@family/widget` `1.3.0`, which the policy admits and which requires `@family/base` at `^2.0.0`, of which the store names `2.0.0` and `2.2.0`, both admitted
- **THEN** the layout and its record hold `@family/widget` `1.3.0` and `1.4.0` and `@family/base` `2.2.0`, and the store was asked about `@family/widget` `1.3.0` and the versions of `@family/base` alone

#### Scenario: A miss the policy refuses
- **WHEN** a layout is asked for a version whose index lacks the claim the policy requires first
- **THEN** the answer names the version and that claim as wanting, and the layout and its record are unchanged

#### Scenario: A miss the store does not name
- **WHEN** a layout is asked for a version the store holds no name for
- **THEN** the answer is absent naming the name, never refused, and the layout is unchanged

#### Scenario: A miss while the store is unreachable
- **WHEN** a layout is asked for a version while the store cannot be reached
- **THEN** the answer is unreadable carrying the store's own words, and the layout is unchanged

### Requirement: One render of a layout at a time
A sync and a render on a miss SHALL each hold the layout's own lock, in
the checkout's git directory beside its record, from the first read of
the record to the last write, so two renders of one layout never
interleave and the record always names what the layout holds (48, 62).

#### Scenario: Two misses at once
- **WHEN** two requests for two versions a layout lacks are answered at once, and the policy admits both
- **THEN** the layout and its record hold both versions afterwards

#### Scenario: A sync during a miss
- **WHEN** a sync of a checkout runs while a miss renders into its layout
- **THEN** one waits for the other, and the record afterwards names exactly what the layout holds

### Requirement: A served layout's address is the core's, with the repository in the path
The address a served layout is reached at SHALL be
`http://127.0.0.1:7420/<owner>/<name>/<ecosystem>/`, the core's one name
and port, the owner and name the consuming repository's landing remote
gives it, and the ecosystem's name, the same on every host and in every
checkout of the repository, naming no directory and no store (114, 49,
core.18).

#### Scenario: Two remotes of one repository
- **WHEN** one checkout's landing remote is `https://example.com/agentplot/consumer.git` and another's `git@example.com:agentplot/consumer`
- **THEN** both checkouts' npm layout is served at `http://127.0.0.1:7420/agentplot/consumer/npm/`

### Requirement: A projection with no pins is passed over

A projection whose pinned answers absent SHALL be passed over, and no
layout of it SHALL be rendered or recorded.

#### Scenario: Two projections, one with no pins

- **WHEN** a checkout binds two projections, one whose pinned answers its lockfile's pins and one whose pinned answers absent, and is synced
- **THEN** the first's layout alone is rendered and recorded, and the answer names no layout of the second

### Requirement: Each version judged within a range is answered as a pin is

Each version judged for a range SHALL be answered as a pin is, held or
refused naming the claim found wanting, and a refused one SHALL count
against the sync only where its range holds no version (99).

#### Scenario: A refused version above the one held

- **WHEN** a range within which the store names 1.1.0, which the policy admits, and 1.2.0, which it refuses, is synced
- **THEN** 1.2.0 is answered refused naming the claim found wanting, 1.1.0 is held, and the refusal does not count against the sync

#### Scenario: Every version within a range refused

- **WHEN** a range within which the policy refuses every version the store names is synced
- **THEN** each is answered refused naming the claim found wanting, and the refusals count against the sync

### Requirement: Every version is judged before anything is written, and no manifest is read by the core

Every version SHALL be judged before anything is written into a layout
or its record, in a fixed order, so the same store under the same policy
holds the same versions (48); a fetch of the pull-through cache alone
writes before its version is judged, into the registry, since the claim
it keeps is what the judgment reads. The core SHALL never read a
manifest itself (core.1).

#### Scenario: The same store synced twice

- **WHEN** one checkout is synced twice against the same store under the same policy
- **THEN** both syncs hold the same versions, and each judged every version before it wrote anything

#### Scenario: A fetch kept before its judgment

- **WHEN** a pin is fetched through the pull-through cache and its policy then refuses it
- **THEN** the registry keeps the package and its fetch claim, and the layout and its record are as the refusal leaves them, never holding it

### Requirement: The policy a version a served layout lacks is judged under

A version a served layout lacks SHALL be judged under the policy
`timber sync` with no argument would use in the checkout the layout
belongs to, found as a sync finds it: the consuming repository's own
where its file writes one, else the publisher's layout policy the
version's index carries, else the given (113, C.10).

#### Scenario: A miss judged under the publisher's layout policy

- **WHEN** a served layout of a checkout whose file writes no layout policy is asked for a version whose index carries the publisher's layout-policy claim
- **THEN** the version is judged under the publisher's layout policy, as `timber sync` would judge it in that checkout

### Requirement: A version a served layout lacks is answered alone, and leaves the layout where it fails

The answer to a version a served layout lacks SHALL be the one version
held, refused naming the claim found wanting, absent, or unreadable
with the source's own words (47, 51, 99). A version refused, absent or
unreadable SHALL leave the layout and its record as they were. Only the
one version asked, and the names it requires that the layout lacks,
SHALL be read from the store.

#### Scenario: A miss held that requires nothing

- **WHEN** a served layout is asked for a version the store names and the policy admits, which requires nothing of the family
- **THEN** the answer is that version held, and the store was asked about that version alone

### Requirement: A promotion that names no asker's kind admits no version

A promotion attached to a version's index SHALL count toward a promotion
the policy requires only where its body is a promotion's, about that
index, and names its asker's kind, `ci` or `person`, before its
signature is told (`move-checks`, `offering-is-never-trusting`). A
version that no other promotion satisfies SHALL be refused naming the
promotion as the claim found wanting, its words naming each promotion
that names no kind.

#### Scenario: A promotion that names no asker's kind

- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs a version whose index carries no layout-policy claim and one promotion by `ci`, whose body names no asker's kind
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `ci`, its words name that promotion's claim and that it names no asker's kind, and the layout does not hold the version

#### Scenario: A promotion that names its asker's kind

- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs for `main` a version whose index carries no layout-policy claim and one promotion by `ci`, whose body names `ci` as its asker's kind, made in a run on `main`, each artifact of whose index carries `ci`'s provenance made in a run on `main` at the version's revision
- **THEN** the version is held under the given at the consumer's revision

#### Scenario: A claim of the promotion's kind whose body is no promotion's

- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs a version whose index carries a claim of the promotion's kind by `ci` whose body is not a promotion's
- **THEN** the version is refused naming the promotion as the claim found wanting, and the claim stays attached as it was

### Requirement: A layout counts a `ci` promotion by an executor that its policy names

A promotion naming `ci` SHALL count toward a promotion that a layout's policy
requires only where a signer that the required claim names made it: by a key
that is listed, or by a workflow in a run on the layout's governed branch, the
branch that its sync, or its render on a miss, runs for. A
workflow's made in no run or on another branch SHALL count for nothing (47,
`a-given-layout-admits-what-a-counted-move-reached`).

#### Scenario: main's workflow moved the version

- **WHEN** a consumer whose file names `main` for promotion and holds no layout line syncs for `main` a version whose index carries a promotion by `main` naming `ci`, made in a run on `main`, and each artifact of whose index carries `main`'s provenance made in a run on `main` at the version's revision
- **THEN** the version is held under the given at the consumer's revision

#### Scenario: A host key's move

- **WHEN** a consumer whose file names `laptop`, listed by a host key, for promotion and holds no layout line syncs for `main` a version of its own repository, whose revision landed on `main`, whose index carries one promotion, by `laptop`, naming `ci`, and each artifact of whose index carries `laptop`'s provenance of the revision that the promotion names
- **THEN** the version is held under the given at the consumer's revision

#### Scenario: A host key that the file does not name

- **WHEN** the same version's consumer names `main`, a workflow, for promotion and no other signer
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `main`, and its words name no promotion

#### Scenario: A promoter's run on another branch

- **WHEN** a consumer whose file names `main` for promotion syncs for `main` a version whose one promotion, by `main`, names `ci` and was made in a run on `dev`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the run on `dev` and the branch `main`

#### Scenario: A consumer whose governed branch is another

- **WHEN** a consumer whose file names `main` for promotion syncs for `trunk` a version whose one promotion, by `main`, names `ci` and was made in a run on `main`, with the version's build record on `main`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the run on `main` and the branch `trunk`

### Requirement: A layout counts a `ci` promotion only on the version's build record

A promotion naming `ci` that counts by its signer SHALL count toward the
required promotion only where each artifact the version's index names carries a
provenance of the revision the promotion names, made by a signer the required
claim names: by a key that is listed, or by a workflow in a run on the
layout's governed branch at that revision. The first artifact wanting, in the
index's order, SHALL leave it counting for nothing (47, 13).

#### Scenario: A version built on a laptop

- **WHEN** a consumer whose file names `main` for promotion syncs for `main` a version whose index carries a promotion by `main` naming `ci`, made in a run on `main`, and whose artifacts carry provenance by `laptop`, a host key, alone
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the first artifact, the branch `main`, the revision the promotion names and that no provenance made in a run is found

#### Scenario: The notes without the build record

- **WHEN** the same promotion's version has outputs that each carry `main`'s provenance made in a run on `main` at its revision, and notes that carry `laptop`'s provenance alone
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the notes

#### Scenario: A build record made at another revision

- **WHEN** the same promotion's version has a first artifact whose provenance by `main` was made in a run on `main` at a revision other than the one the promotion names
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the first artifact and the run it was made in

### Requirement: A layout counts a `person` promotion only by a member's signature

A promotion naming `person` SHALL count toward a promotion that a
layout's policy requires only where the signer seam tells its signature
as made by a member, through a signer the required claim names, in no
CI job's run, and SHALL ask no build record of the version. One made by
a host key, a key service's key or a workflow identity, or in a run,
SHALL count for nothing (47, `offering-is-never-trusting`,
`a-given-layout-admits-what-a-counted-move-reached`).

#### Scenario: A member's move

- **WHEN** a consumer whose file names `chuck`, a member under `acme`, for promotion and holds no layout line syncs a version whose index carries a promotion naming `person` that `chuck` signed, and whose artifacts carry no provenance made in a run
- **THEN** the version is held under the given at the consumer's revision, and the store was asked for the claims of no artifact but the pinned one

#### Scenario: A person's move by a host key

- **WHEN** a consumer whose file names `desk`, listed by a host key, for promotion and holds no layout line syncs a version whose one promotion names `person` and was signed by `desk`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming `desk` and that a person's move is signed by a member

#### Scenario: A member's signature told as made in a run

- **WHEN** a consumer whose file names `chuck`, a member under `acme`, for promotion syncs a version whose one promotion names `person` and was signed by `chuck`, which the signer seam tells as made in a run on `main`
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming `chuck` and the run

### Requirement: A promotion that counts for nothing is named beside the refusal

Where a version's required promotion is wanting, the refusal SHALL name
the promotion as the claim found wanting and the signers checked, and
its words SHALL name each promotion about the index that counted for
nothing for its kind, its member, its run or its build record, and why,
in the words the check of a move refuses it with (99, 58). A promotion
by a signer the required claim does not name SHALL count for nothing
and go unnamed.

#### Scenario: Two promotions, each counting for nothing

- **WHEN** a consumer whose file names `main` and `chuck`, a member under `acme`, for promotion syncs a version whose index carries a promotion by `main` naming `ci` made in no run and one naming `person` that `chuck` signed, which the signer seam tells as made in a run on `main`
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `main` and `chuck`, and its words name both promotions, the first as made in no run and the second as made in the run

#### Scenario: A promotion by a signer the claim does not name

- **WHEN** a consumer whose file names `main` for promotion syncs a version whose one promotion, by `box`, names `ci` and was made in no run
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `main`, and its words name no promotion

### Requirement: A layout holds a version by a result only as a check of a move counts it

Where a layout asks a verdict, it SHALL be met only by a result that a named
signer signed, whose signed statement says that the check passed on the build
it is carried for, in a provenance about the artifact by a signer that the
layout reads provenances through. Where it reads them through no signer, who
made the provenance SHALL decide nothing
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A result that failed

- **WHEN** a version's provenance carries a result of `cli:test` that failed, and the layout asks a verdict of `cli:test`
- **THEN** the layout does not hold the version

#### Scenario: A provenance by no listed signer

- **WHEN** the result passed, and no signer that the layout reads provenances through made the provenance that carries it
- **THEN** the layout does not hold the version

### Requirement: A layout counts a person's promotion by the host's copy of the ledger

A layout SHALL count a person's promotion attached to a version by how
its act stands: by its place where the drive's store holds the promotion,
and else by whether its key stands under the ledger's last head taken. It
SHALL count one that waits, since a sync moves no channel, and none that
counts for nothing.

#### Scenario: A key revoked since, its act held

- **WHEN** the drive's store holds `chuck`'s promotion of `0.2.0`, which counts for good, `chuck`'s key was revoked since, and a layout that requires a promotion syncs `0.2.0`
- **THEN** the version is held

#### Scenario: A key revoked since, its act unknown

- **WHEN** the same promotion is attached to `0.2.0`, and the drive's store holds no such promotion
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the key's fingerprint and the revocation's entry

### Requirement: A layout that needs a ledger the host lacks is unreadable

A sync that must tell a person's promotion under a domain that the host
holds no ledger of SHALL be unreadable, naming the signer, the root and
the domain, and SHALL hold no version under that policy.

#### Scenario: A consumer attached to no account

- **WHEN** a consumer's file requires a promotion by `chuck` under `acme`, the host is attached to no account, and it syncs a version whose one promotion names `person`
- **THEN** the sync is unreadable naming `chuck`, `acme` and the domain it pins, and the layout is unchanged

### Requirement: A version is judged under the given where neither writes a layout policy
Where the consumer writes no layout policy and no layout-policy claim on
the version's index counts, the version SHALL be judged under the given
policy for a layout: a promotion by the signers the consumer's file lets
claim one (C.10, 116), else, where it names none or has no policy file,
through the host's trusted signers (118), never by one the file lets
claim provenance alone. A version SHALL thus be held only once a
counted move reached it, and never with no policy (core.17).

#### Scenario: A consumer with no layout line, and no publisher's
- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs, among versions whose indexes carry no layout-policy claim, one whose index carries a promotion by `ci` that counts as its move and one whose index carries none
- **THEN** the first is held under the given at the consumer's revision, and the other is refused naming the promotion as the claim found wanting

#### Scenario: No policy file and no publisher's
- **WHEN** a consumer with no policy file, on a host that trusts `ci`, syncs a version whose index carries no layout-policy claim and a promotion by `ci` that counts as its move
- **THEN** the version is held under the given, and the answer and the record name the given with no revision

#### Scenario: A host reads what it moved itself
- **WHEN** a consumer with no policy file syncs for `main` in a CI job whose bindings file names `[signing]` for the signer `main` by main's workflow identity and no `[trust]`, a version whose index carries a promotion by `main` naming `ci`, made in a run on `main`, each artifact of whose index carries `main`'s provenance made in a run on `main` at the version's revision
- **THEN** the version is held under the given, read through the host's own signer

#### Scenario: A host's own key moves what a layout admits
- **WHEN** a consumer with no policy file syncs on a host whose bindings file names `[signing]` for the signer `laptop` by a host key and no `[trust]`, a version of its own repository, whose revision landed on the branch it syncs for, whose index carries a promotion by `laptop` naming `ci`, each artifact of whose index carries `laptop`'s provenance of the version's revision
- **THEN** the version is held under the given, read through the host's own signer

#### Scenario: One publisher in the file is no reader's promoter
- **WHEN** a consumer whose file names one signer, `laptop`, for provenance, none for promotion and no layout line, on a host whose own signer is `box`, syncs a version whose index carries a promotion by `laptop` and one whose index carries a promotion by `box` that counts as its move
- **THEN** the version `box` moved is held under the given at the consumer's revision, and the other is refused naming the promotion, checked against the host's trusted signers and not `laptop`

#### Scenario: An acceptance and no promotion
- **WHEN** a consumer with no policy file, on a host that trusts `gate`, syncs a version whose index carries no layout-policy claim, an acceptance by `gate` and no promotion
- **THEN** the version is refused naming the promotion as the claim found wanting, and the acceptance stays attached and counts for nothing

#### Scenario: A host that trusts no signer
- **WHEN** a consumer with no policy file syncs on a host whose bindings file names no `[signing]` and no `[trust]`
- **THEN** every version the store names is refused naming the promotion with no signer checked, and the layout holds none

### Requirement: A layout counts what a key signed only on a landing that it reads

A promotion or a provenance by a key SHALL count toward the required promotion
only where the layout's own history holds the landing of the revision on its
governed branch, and then as an apply counts it, the landing's signed results
among it. Elsewhere, as in another repository, it SHALL count for nothing, the
words naming that the landing cannot be read there. A landing that cannot be
read SHALL be unreadable
(`a-layout-counts-a-move-on-the-branch-its-sync-runs-for`).

#### Scenario: A host key's move in another repository

- **WHEN** a consumer in another repository, whose file names `laptop` for promotion, syncs for `main` a version that `laptop` built and moved
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming `laptop`, the branch `main` and that the landing cannot be read there

#### Scenario: A landing that cannot be read

- **WHEN** a consumer whose file names `laptop` for promotion syncs that version, and its landing answers unreadable for the revision
- **THEN** the sync answers the landing's own words, and no version is refused for it

#### Scenario: A workflow's move of a version that a key built, in another repository

- **WHEN** a consumer in another repository names `main`, a workflow, and `laptop`, a host key, for promotion, and syncs for `main` a version that `main` moved in a run on `main` and whose artifacts carry `laptop`'s provenance alone
- **THEN** the version is refused, its words naming the first artifact, `laptop` and that the landing cannot be read there

### Requirement: A layout holds a version's claims to its own repository

A layout SHALL count a version's claim only where the address that it names
ends in the owner and name of the repository that the version's index names,
without case, and is the one address that every counted claim of the version
names. The consumer's own repository SHALL not be asked for.

#### Scenario: A package of another repository

- **WHEN** a checkout of `acme/shop` pins a package whose index names `acme/ui`, and its build record and its move name `https://github.com/acme/ui`
- **THEN** the layout holds it

#### Scenario: A move made for another project

- **WHEN** that version's only move names `https://github.com/acme/site`
- **THEN** the version is refused, naming `acme/ui` and that address

### Requirement: A layout holds a version's claims to one component

A layout SHALL count a version's move, build record, link and layout policy
only where they name one component.

#### Scenario: A move of another component

- **WHEN** a version's build record names `lib` and its only move names `web`
- **THEN** the version is refused, naming both components

### Requirement: A layout counts old claims by the drive's own records

A layout SHALL count a version's claim that names no repository only where
the consumer's drive holds records of the repository that the version's index
names, and took the version's publish, or a move to it, before the first that
has the names. A drive that holds none SHALL refuse the version, saying that
its publisher is to publish it again.

#### Scenario: A publisher of the same drive

- **WHEN** the drive took the publish of `acme/ui`'s `1.0.0` before any that names a repository, and a checkout of `acme/shop` pins it
- **THEN** the layout holds it

#### Scenario: A publisher of another drive

- **WHEN** the consumer's drive holds no record of the publisher's repository, and the version's claims name none
- **THEN** the version is refused, saying that its claims name no repository
