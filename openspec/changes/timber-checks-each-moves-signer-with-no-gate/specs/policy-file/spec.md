## ADDED Requirements

### Requirement: Acceptance is no kind a signer claims or a require names

`acceptance` in a `[signers.<name>]` table's `kinds`, or as the `kind`
of an entry of any `require`, SHALL make the file unreadable naming the
file, the revision and the table, in words that say timber signs no
acceptance and each check works it out from the version's claims
(timber-signs-under-the-public-catalogue-of-claim-kinds,
a-channel-move-is-signed-by-whoever-makes-it).

#### Scenario: Acceptance among a signer's kinds

- **WHEN** `[signers.gate]` names `kinds = ["acceptance", "promotion"]`
- **THEN** the answer is unreadable, naming the file, the revision and `[signers.gate]`, and saying timber signs no acceptance and each check works it out from the version's claims

#### Scenario: Acceptance a channel requires

- **WHEN** `[channels.stable]` writes `require = [{ kind = "acceptance", signers = ["ci"] }]`
- **THEN** the answer is unreadable naming `[channels.stable]`, in the same words

#### Scenario: Acceptance among the claims each version requires

- **WHEN** `[acceptance]` writes a `require` entry of kind `acceptance`
- **THEN** the answer is unreadable naming `[acceptance]`, in the same words

#### Scenario: The signer that moved channels keeps its moves

- **WHEN** `[signers.gate]` names `kinds = ["promotion"]` alone, and no table names `acceptance`
- **THEN** the file is read, and `gate` may claim a promotion

### Requirement: A signer claims only the kinds its table names

The profile SHALL answer each signer as one that may claim the kinds and
checks its table names and no other, by no rule of its own: no signer is
admitted as one that may claim more, and a file that lets no signer
claim a promotion names no promoter of a given or made channel, so no
move of it counts (116, a-channel-move-is-signed-by-whoever-makes-it).
The profile SHALL write nothing into any file (118, C.10).

#### Scenario: A laptop's policy

- **WHEN** the file at the revision lists `[signers.laptop]` with `kinds = ["provenance"]` alone, `[acceptance]` requires provenance by `laptop`, and no channel is written
- **THEN** the policy for acceptance names `laptop` with provenance alone, the policies for `beta` and `stable` name no promoter, and the file is unchanged

#### Scenario: Two publishers and no promoter

- **WHEN** the file lists `[signers.laptop]` and `[signers.desk]`, each with `kinds = ["provenance"]`, and `[channels.edge]` declared by hand
- **THEN** the policy for acceptance and each channel's policy are answered, never refused, the channels listed are `beta`, `edge` and `stable`, and no channel names a promoter

### Requirement: A given or made channel's policy is its line, promoted by the file's promoters

The policy for a given channel in force, or one an environment's words
make, SHALL require the claims a line under it names, in order, then,
for one an `after` makes, its environments' reports, and nothing else;
and SHALL name as its promoters every signer `[signers]` lets claim a
promotion, whatever the line names
(a-channels-line-narrows-who-asks-and-never-widens-who-signs, C.10). A
hand-declared channel's promoters SHALL be the signers its `require`
names that may claim one.

#### Scenario: beta with no line

- **WHEN** `[signers.ci]` names kinds `promotion`, `[signers.laptop]` kinds `provenance`, and no `[channels]`
- **THEN** the policy for `beta` requires no claim and names `ci` as its one promoter

#### Scenario: A hand-declared channel's promoters

- **WHEN** `[channels.edge]` requires a provenance from `laptop`, a signer of kinds `provenance`, and `[signers.release]` with kinds `promotion` is named in its `require`
- **THEN** the policy for `edge` names `release` as its one promoter

#### Scenario: A given's line naming another signer

- **WHEN** `[signers.ci]` names kinds `promotion`, `[signers.box]` kinds `rebuild` alone, and `[channels.stable]` requires a rebuild from `box`
- **THEN** the policy for `stable` requires that rebuild alone, and names `ci` alone as its promoter

#### Scenario: A made channel's promoters

- **WHEN** `[signers.ci]` and `[signers.desk]` each name kinds `promotion`, and the manual environment `prod` names `stable`
- **THEN** the policy for `prod` requires no claim and names `ci` and `desk` as its promoters

### Requirement: The given policy for a layout admits what a counted move reached

A file with no `[layout]` SHALL answer for a layout, marked as given,
one required claim: a promotion, by every signer its `[signers]` lets
claim a promotion, in the file's order, and by no signer where it names
none that may (C.10, a-channel-move-is-signed-by-whoever-makes-it). The
given SHALL never name a signer the file lets claim provenance and no
promotion, and its reader reads a claim it names no signer for through
its host's trusted signers (118).

#### Scenario: A promoter named

- **WHEN** the file names `[signers.ci]` with `kinds = ["promotion"]` and `[signers.laptop]` with `kinds = ["provenance"]`, and no `[layout]`
- **THEN** the policy for a layout requires a promotion by `ci` alone, verified by the key `[signers.ci]` names

#### Scenario: One publisher and no promoter

- **WHEN** the file names one signer, `laptop`, with `kinds = ["provenance"]`, and no `[layout]`
- **THEN** the policy for a layout requires a promotion naming no signer, marked as given, and never names `laptop` for it

#### Scenario: A publisher that may promote

- **WHEN** the file names one signer, `laptop`, with `kinds = ["provenance", "promotion"]`, and no `[layout]`
- **THEN** the policy for a layout requires a promotion by `laptop`, marked as given

#### Scenario: Several publishers and no promoter

- **WHEN** the file names two signers that may claim provenance, none that may claim a promotion, and no `[layout]`
- **THEN** the policy for a layout requires a promotion naming no signer, marked as given, never absent and never unreadable

### Requirement: An approver that may not claim a promotion is unreadable

A name in `approvers`, under a channel's table or a manual
environment's, whose `[signers]` table does not let it claim
`promotion` SHALL make the channels unreadable naming the table and the
name, since that signer could sign no move of the channel
(a-channels-line-narrows-who-asks-and-never-widens-who-signs).

#### Scenario: An approver that may claim provenance alone

- **WHEN** `[signers.laptop]` names `kinds = ["provenance"]`, and `[channels.stable]` names `approvers = ["laptop"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `laptop`

#### Scenario: A manual environment's approver that may not claim a promotion

- **WHEN** `[signers.deployer]` names `kinds = ["report"]`, and the manual environment `prod` names `approvers = ["deployer"]`
- **THEN** the channels are unreadable naming `[environments.prod]` and `deployer`

## MODIFIED Requirements

### Requirement: Each audience lists the claims it requires, in order

`[acceptance]` and `[layout]` SHALL each hold `require`, a list of
claims in the order the verdict reads them, each with its `kind`, its
`check` where it is a verdict, and the `signers` by their names in
`[signers]` (82). A channel's table SHALL hold such a list in
`require` or leave it out, requiring nothing of its own, and MAY name
`bound_to`, `on_each_publish`, `prereleases` or `approvers` (83, 37,
C.10). The acceptance and layout tables SHALL name no channel.

#### Scenario: Acceptance requires two claims

- **WHEN** `[acceptance]` requires provenance from `laptop`, then a verdict of the check `cli:test` from `box`
- **THEN** the acceptance policy, the claims each version requires, answers those two claims in that order, each with its signers as `[signers]` names them

#### Scenario: A bound channel

- **WHEN** `[channels.next]` names `bound_to = "edge"` and `[channels.edge]` is declared
- **THEN** the policy for the channel `next` names `edge` as the channel it is bound to

#### Scenario: Acceptance naming a channel

- **WHEN** `[acceptance]` names `bound_to`
- **THEN** the answer is unreadable, naming the file and the table

#### Scenario: A signer no table names

- **WHEN** a required claim names a signer `[signers]` does not hold
- **THEN** the answer is unreadable, naming the file, the revision and the signer

### Requirement: An audience with no table is absent

Where the revision holds no policy file, or its file holds no table for
acceptance or for a channel asked, the answer SHALL be absent naming
the audience (82, 58), except for a channel the givens declare, a held
one the repository has switched on, or one an environment's words make,
whose policy SHALL be answered as given (C.10). A file that cannot be
read or parsed SHALL be unreadable naming the file and the revision,
with git's or the parser's own words (59).

#### Scenario: No layout policy

- **WHEN** the file holds `[acceptance]` and no `[layout]`
- **THEN** the policy for a layout is the given one, marked as given, never absent

#### Scenario: No policy for a channel

- **WHEN** the file holds `[acceptance]` and no `[channels.nightly]`
- **THEN** the policy for the channel `nightly` is absent, naming the audience

#### Scenario: No policy file

- **WHEN** the revision's tree holds no `.config/timber.toml`
- **THEN** the policy for a layout is absent, naming the audience

#### Scenario: A malformed file

- **WHEN** the file at the revision is not well formed
- **THEN** the answer is unreadable, naming the file and the revision, with the parser's words verbatim

#### Scenario: A given channel with no line

- **WHEN** the file holds no `[channels]` and the policy for `stable` is asked
- **THEN** it answers no claim required, `beta` as the channel it is bound to, the signers `[signers]` lets claim a promotion as its promoters, and no approvers

#### Scenario: A channel neither given nor declared

- **WHEN** the policy for `edge` is asked and neither the file nor the fragment declares it and no environment makes it
- **THEN** the answer is absent naming the channel

### Requirement: The given names no signer, and a written line stands alone

The given SHALL name no signer of its own: its promoters are read from
the file alone (116, C.10). A file's own `[layout]` SHALL be answered as
written, not marked as given, with nothing of the given laid beneath it.

#### Scenario: A layout line written

- **WHEN** the file's `[layout]` requires provenance from `laptop`
- **THEN** the policy for a layout requires that provenance alone, and no promotion, and is not marked as given

### Requirement: The policy for a layout carries the file's signers

The policy for a layout, given or written, SHALL carry every signer
`[signers]` names, in the file's order, each with what it may claim, so
a consumer reads each claim through its file's signers alone where the
file names one for it, and through its host's trusted signers only
where the file names none (C.10, 118).

#### Scenario: The signers carried

- **WHEN** the file names `[signers.ci]` with `kinds = ["promotion"]` and `[signers.curator]` with `kinds = ["layout_policy"]`, with or without a `[layout]`
- **THEN** the policy for a layout carries `ci` then `curator`, each with its verifier and the kinds the file lets it claim

### Requirement: How a declared channel moves is read from its table

A channel declared by hand SHALL move on each publish that carries the
claims each version requires, by the policy's move, where its table
names `on_each_publish = true`, be bound where it names `bound_to`, and
move by a promotion alone where it names neither
(a-channel-move-is-signed-by-whoever-makes-it, 37, 131). A table naming
both SHALL be unreadable naming it, since a bound channel takes no
version from a publish (37).

#### Scenario: A hand-declared following channel

- **WHEN** `[channels.edge]` names `on_each_publish = true`
- **THEN** `edge` is listed moving on each publish

#### Scenario: A channel of neither key

- **WHEN** `[channels.edge]` names only `require`
- **THEN** `edge` is listed moving by a promotion alone

### Requirement: approvers names who may ask

A channel's table MAY name `approvers`, a list of signers by their
names in `[signers]`, and the policy for the channel SHALL answer them
as the signers that may sign a person's move of it; for a channel a
manual environment makes, the policy SHALL answer the `approvers` the
environment's table names; where neither names `approvers`, the policy
SHALL answer none named, with each signer `[signers]` lets claim a
promotion as one that may sign a person's move (C.10).

#### Scenario: Approvers under a given

- **WHEN** `[signers.ci]` and `[signers.desk]` each name kinds `promotion`, and `[channels.stable]` names `approvers = ["desk"]`
- **THEN** the policy for `stable` names `desk` as the one signer that may sign a person's move, and its promoters are still `ci` and `desk`

#### Scenario: No approvers named

- **WHEN** `[signers.ci]` and `[signers.desk]` each name kinds `promotion`, and `[channels.stable]` names no `approvers`
- **THEN** the policy for `stable` answers that it names no approvers, and `ci` and `desk` as the signers that may sign a person's move, never as approvers it names

#### Scenario: An approver no table names

- **WHEN** `[channels.stable]` names `approvers = ["nobody"]` and `[signers]` holds no `nobody`
- **THEN** the channels are unreadable naming `[channels.stable]` and `nobody`

### Requirement: An environment's channel is named for it

The channel a manual or after environment is given SHALL take the
environment's name, in its component, and a line under it SHALL add the
claims it names (C.10). A channel so made that shares a name with a
channel the fragment holds, held or not, or with another made channel,
or a line under it naming another binding or `on_each_publish`, SHALL
be unreadable naming the table (C.10).

#### Scenario: A manual environment named beta

- **WHEN** `[environments.beta]` names `channel = "stable"` and `policy = "manual"`
- **THEN** the channels are unreadable naming `[environments.beta]`

#### Scenario: A line that restates prod's binding

- **WHEN** the manual environment `prod` names `stable`, and `[channels.prod]` names `bound_to = "stable"` and a `require`
- **THEN** `prod` is listed bound to `stable`, and its policy requires the line's claims

#### Scenario: Approvers under a made channel

- **WHEN** the manual environment `prod` names `stable`, and `[channels.prod]` names `approvers = ["ci"]`
- **THEN** the channels are unreadable naming `[channels.prod]` and `approvers`, and saying who may ask for `prod` is written on `[environments.prod]`

#### Scenario: A manual environment named for a held given

- **WHEN** `[environments.lts]` names `channel = "stable"` and `policy = "manual"`, and the file writes no `[channels.lts]`
- **THEN** the channels are unreadable naming `[environments.lts]`

### Requirement: The table in force lays the fragment beneath the file

The profile SHALL read every answer from one table in force: the
repository's file as written, with the fragment's table of each channel
it holds laid beneath the repository's table of that channel in every
component, as `[channels.<name>]` where no component is declared and
`[channels.<component>.<name>]` where components are (C.10, 125).

#### Scenario: A line under one component's given

- **WHEN** the file declares `lib` and `web` and `[channels.lib.stable]` requires a rebuild from `verifier`
- **THEN** the policy for `stable` of `lib` requires the rebuild, and the policy for `stable` of `web` requires no claim, both bound to their component's `beta`

#### Scenario: A line that restates how a given moves

- **WHEN** `[channels.stable]` names `bound_to = "beta"` and a `require`
- **THEN** `stable` is listed bound to `beta`, and its policy requires the line's claims

#### Scenario: A fragment that does not parse

- **WHEN** the profile is given a fragment that is not well formed, and the channels or any policy are asked
- **THEN** the answer is unreadable naming the givens, with the parser's words verbatim

#### Scenario: The shipped fragment

- **WHEN** the shipped fragment is read
- **THEN** it parses, holds only channels' tables, declares `beta` moving on each publish with releases alone and `stable` bound to `beta`, and holds `alpha` moving on each publish with prereleases and `lts` bound to `stable`, both marked held

### Requirement: Each required claim is answered with the artifacts it is asked of

The profile SHALL answer each claim `[acceptance]` or a channel requires
with the artifacts it is asked of, read from its kind alone: a
provenance and a promotion of every artifact (7, 134); a verdict, a
test, a review, a rebuild and a carried claim of a built artifact alone,
since a rendered artifact has no build (134). The file SHALL gain no key
for it, and `[layout]`'s claims SHALL be asked of every artifact.

#### Scenario: Acceptance requires two claims of two kinds

- **WHEN** `[acceptance]` requires provenance from `laptop`, then a verdict of the check `cli:test` from `box`
- **THEN** the acceptance policy answers the provenance asked of every artifact and the verdict asked of built artifacts alone, in that order

#### Scenario: A given channel's line

- **WHEN** `[channels.stable]` requires a rebuild from `box`
- **THEN** the policy for `stable` answers the rebuild asked of built artifacts alone, and no other claim

#### Scenario: The one host's own given acceptance

- **WHEN** `[signers]` names one signer of kind `provenance` and no other, and the policy for `beta` is asked
- **THEN** it requires no claim, and no acceptance of that signer

#### Scenario: A promotion a line requires

- **WHEN** `[channels.stable]` requires a promotion from `ci`
- **THEN** the policy for `stable` answers that promotion asked of every artifact

#### Scenario: A layout's claims

- **WHEN** `[layout]` requires a verdict of `cli:test` from `box`
- **THEN** the layout policy answers that verdict asked of every artifact

#### Scenario: A key naming the artifacts

- **WHEN** an entry of `[acceptance]`'s `require` names a key besides `kind`, `check` and `signers`
- **THEN** the answer is unreadable, naming the file and the table, as for any other unknown key

### Requirement: report is a kind a signer may claim

A `[signers.<name>]` table's `kinds` SHALL take `report`, letting that
signer claim reports of any environment the file declares (116). No
signer SHALL be let claim a report by any rule of the profile's own:
a file whose `[signers]` lists no signer with `report` lets none
(C.10, 116).

#### Scenario: The deployer may report

- **WHEN** `[signers.deployer]` names `kinds = ["provenance", "report"]`
- **THEN** a policy requiring a report names `deployer` as a signer that may claim one

#### Scenario: The one host and no report

- **WHEN** `[signers.laptop]` names `kinds = ["provenance"]` alone, and no other signer is named
- **THEN** `laptop` may claim provenance alone, and no promotion and no report

### Requirement: The policy for an after channel requires a report of each environment

The policy for a channel an `after` makes SHALL require, after any
claim its line adds, one report of each environment it comes after, in
the order `after` names them. Each SHALL be by the signers `[signers]`
lets claim a report (83, 116, C.10). Where no signer may claim a
report, each requirement SHALL name no signer, and every version SHALL
be refused naming the first, so the channel never moves on a report
nobody may make.

#### Scenario: eu's policy

- **WHEN** `[signers.deployer]` may claim promotion and report, and `eu` names `after = ["us"]`
- **THEN** the policy for `eu` requires a report of `us` by `deployer`, and names `deployer` as its promoter

#### Scenario: Nobody may report

- **WHEN** `eu` names `after = ["us"]` and no signer's kinds hold `report`
- **THEN** the policy for `eu` requires a report of `us` by no signer, and each check of a version under it refuses the version naming that report

## REMOVED Requirements

### Requirement: The given policy for a layout admits what the gate accepted

**Reason**: timber signs no acceptance, so the given policy for a layout requires a promotion, the claim a counted move attaches (a-channel-move-is-signed-by-whoever-makes-it).
**Migration**: policy-file, "The given policy for a layout admits what a counted move reached"; a consumer reads it as consumer-layouts, "The given where neither writes a layout policy requires a counted move", says.

### Requirement: The given channels' policy names the gate

**Reason**: No gate signs a move or accepts a version; a given or made channel requires its line's claims, and an `after` channel its environments' reports, with no acceptance, and each check asks the claims each version requires beside them (a-channel-move-is-signed-by-whoever-makes-it).
**Migration**: policy-file, "A given or made channel's policy is its line, promoted by the file's promoters"; the signer that moved channels as the gate keeps `promotion` among its kinds.

### Requirement: A file naming no gate names its one provenance signer as the gate

**Reason**: No signer is admitted as a gate, and timber signs no acceptance (a-channel-move-is-signed-by-whoever-makes-it, offering-is-never-trusting).
**Migration**: policy-file, "A signer claims only the kinds its table names": a policy that lets no signer claim a promotion moves no channel, so a repository whose one publisher moved its channels names `promotion` among that signer's kinds.

### Requirement: Several publishers and no gate is refused in words

**Reason**: With no gate, nothing waits on an accepting signer: the policy for acceptance and each channel's policy are answered as written (a-channel-move-is-signed-by-whoever-makes-it).
**Migration**: policy-file, "A signer claims only the kinds its table names"; a channel moves once a signer `[signers]` lets claim a promotion signs its move.

### Requirement: A file that names a gate, or no publisher, is answered as written

**Reason**: Every file is answered as written, and `acceptance` is no kind a signer claims (timber-signs-under-the-public-catalogue-of-claim-kinds).
**Migration**: policy-file, "A signer claims only the kinds its table names" and "Acceptance is no kind a signer claims or a require names".

### Requirement: With several publishers and no gate, the rest is answered as written

**Reason**: No file's policy is refused for want of a gate, so every audience and every channel is answered as written (a-channel-move-is-signed-by-whoever-makes-it).
**Migration**: policy-file, "A signer claims only the kinds its table names".
