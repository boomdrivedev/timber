# policy-file Specification

## Purpose
The policy seam over `.config/timber.toml` at a landed revision: the
signers the repository's authors name, what each may claim, and the
claims acceptance, a layout or a channel requires (C.10).

## Requirements

### Requirement: The policy is read from the file at the revision asked

The profile SHALL read `.config/timber.toml` from the tree of the
revision it is asked about, in the repository's history, and never from
a working tree (65, core.22), but for the workflow's policy. Its reading
of a working tree for `timber check` is no answer of the seam, and SHALL
judge the file as it judges a revision's.

#### Scenario: A checkout's edit is not read

- **WHEN** the working tree's policy file names a signer the file at the revision does not
- **THEN** the acceptance policy at that revision names only the signers of the committed file

#### Scenario: One tree, committed and checked out

- **WHEN** a policy file whose `[workflow]` names `action = "v1"` is committed, and `timber check` reads it in the checkout
- **THEN** the words that refuse it are those the seam answers at the revision, naming no revision

### Requirement: Signers are named with their verifier and their reach

Each `[signers.<name>]` table SHALL name one signer: exactly one key
other than `kinds`, `checks` and `installations` whose string value is
the text the signer's profile verifies by, `kinds` the claim kinds it
may make, `checks` the checks it may claim a verdict of, by the
landing's names (82, 116), and `installations` the installations its
reports count for. A signer is bound by no output and no ecosystem.

#### Scenario: A host key listed

- **WHEN** the file holds `[signers.laptop]` with `ssh = "ssh-ed25519 AAAA… host@laptop"` and `kinds = ["provenance"]`
- **THEN** a policy requiring provenance from `laptop` names a signer whose id is `laptop`, verified by `ssh-ed25519 AAAA… host@laptop`, who may claim provenance and no check

#### Scenario: A signer with two verifiers

- **WHEN** a `[signers.<name>]` table holds two keys besides `kinds`, `checks` and `installations`
- **THEN** the answer is unreadable, naming the file, the revision and the table

#### Scenario: A workflow identity listed

- **WHEN** the file holds `[signers.main]` with `workflow = "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main"` and `kinds = ["provenance", "promotion"]`
- **THEN** `beta`'s promoters name a signer whose id is `main`, verified by that identity, who may claim provenance and a promotion and no check

### Requirement: A repository's policy takes no key's word for a landing

A repository's own policy file SHALL be unreadable where a signer names
`vouches_for_landing`, `public_key` or `ends`, naming the table, the key and why:
timber reads each landing from the history, and lists a key of AWS KMS by its ARN.
The policy file of a proof's reader alone gives them (`proof-verification`).

#### Scenario: A word in a repository

- **WHEN** `.config/timber.toml` holds `[signers.host]` with `vouches_for_landing = true`
- **THEN** the answer is unreadable naming `[signers.host]` and `vouches_for_landing`, and says that the landing is read from the repository's own history

### Requirement: Each audience lists the claims it requires, in order

`[acceptance]` and `[layout]` SHALL each hold `require`, a list of
claims in the order the verdict reads them, each with its `kind`, its
`check` where it is a verdict, and the `signers` by their names in
`[signers]` (82). A channel's table SHALL hold such a list in
`require` or leave it out, and MAY name `policy`, `approvers`,
`promotes_from`, `prereleases`, `followers_see`, `check_schedule` or
`timezone` (83, 37, C.10). The acceptance and layout tables SHALL name no
channel.

#### Scenario: Acceptance requires two claims

- **WHEN** `[acceptance]` requires provenance from `laptop`, then a verdict of the check `cli:test` from `box`
- **THEN** the acceptance policy, the claims each version requires, answers those two claims in that order, each with its signers as `[signers]` names them

#### Scenario: A bound channel

- **WHEN** `[channels.next]` names `promotes_from = "edge"` and `[channels.edge]` is declared
- **THEN** the policy for the channel `next` names `edge` as the channel it is bound to

#### Scenario: Acceptance naming a channel

- **WHEN** `[acceptance]` or `[layout]` names `promotes_from`
- **THEN** the answer is unreadable, naming the file, the table and the key, and saying that only a channel is bound to another

#### Scenario: A signer no table names

- **WHEN** a required claim names a signer `[signers]` does not hold
- **THEN** the answer is unreadable, naming the file, the revision and the signer

#### Scenario: A table naming followers_see alone

- **WHEN** the file declares `production`, following `beta`, and `[channels.edge]` names only `followers_see = ["production"]`
- **THEN** `edge` is listed auto and bound to no channel, with `production` as the installation its followers see

### Requirement: An audience with no table is absent

Where the revision holds no policy file, or its file holds no table for
acceptance or for a channel asked, the answer SHALL be absent naming
the audience (82, 58), except for a channel the givens declare, a held
one the repository has switched on, or one an installation's words make,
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

- **WHEN** the policy for `edge` is asked and neither the file nor the fragment declares it and no installation makes it
- **THEN** the answer is absent naming the channel

### Requirement: The profile passes the policy group

The profile SHALL pass the conformance suite's policy group, played
against a scratch repository whose commits hold the policy files the
group asks for (93, core.33).

#### Scenario: The group over the file

- **WHEN** the policy group runs against the profile over a scratch repository
- **THEN** every scenario of the group passes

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

### Requirement: A channel's table names its component

Where the repository declares no component, a channel SHALL be declared
as `[channels.<name>]`, in the one component (123). Where it declares
components, a channel SHALL be declared as
`[channels.<component>.<name>]`, the component one a `[[component]]`
declares (125, C.10). A table of another form, or naming a component
not declared, SHALL be unreadable naming the file, the revision, the
table and the form to use. The profile reads only each component's
`name`.

#### Scenario: One component has every channel

- **WHEN** the file declares no `[[component]]`, and holds `[channels.edge]` and `[channels.next]`
- **THEN** both channels are of no declared component, spelled `edge` and `next`

#### Scenario: The one declared component

- **WHEN** the file declares `[[component]]` `lib` and holds `[channels.lib.edge]`
- **THEN** `edge` belongs to `lib`, spelled `lib/edge`

#### Scenario: A channel naming no component among several

- **WHEN** the file declares `lib` and `web` and holds `[channels.edge]` with `require`
- **THEN** the channels are unreadable, naming the file, the revision, `[channels.edge]`, and `[channels.<component>.<name>]` as the form, and so is the policy for any channel

#### Scenario: A channel naming a component not declared

- **WHEN** the file declares `lib` and holds `[channels.app.edge]`
- **THEN** the channels are unreadable, naming `[channels.app.edge]` and `app`

### Requirement: A channel is bound within its component

A `promotes_from` SHALL name a channel of the same component that the table
in force lists, given, switched on, declared by hand or made by an
installation; one that names a channel of no
such kind SHALL be unreadable naming the table and the channel it names
(37, 125). A channel's component and how it moves SHALL be read the same way
whether the channels are listed or one channel's policy is asked, so
the two never disagree (83).

#### Scenario: A binding across components

- **WHEN** `[channels.lib.next]` names `promotes_from = "edge"`, and only `[channels.web.edge]` declares an `edge`
- **THEN** the channels are unreadable, naming `[channels.lib.next]` and `edge`, and so is the policy for `next` of `lib`

#### Scenario: A binding to a channel not declared

- **WHEN** `[channels.next]` names `promotes_from = "edge"` and neither the file nor the fragment declares an `edge` and no installation makes one
- **THEN** the channels are unreadable, naming `[channels.next]` and `edge`

#### Scenario: A binding to a given channel

- **WHEN** `[channels.next]` names `promotes_from = "beta"` and the file writes no line under `beta`
- **THEN** `next` is bound to the given `beta`

### Requirement: The profile lists the channels the file declares

The profile SHALL answer channels with every channel the table in force
lists, the givens of every component among them, and each channel an
installation's words make, once each, ordered by name and then
component, each with its component, how it moves and the installations
its followers see (131, C.10). Where the revision holds no policy file
the answer SHALL be the givens the fragment declares, of the one
component.

#### Scenario: Two components' channels

- **WHEN** the file declares `lib` and `web`, `[channels.lib.next]` names `promotes_from = "beta"` and `policy = "manual"`, and `[channels.web.edge]` names `policy = "auto"`
- **THEN** the channels answer `beta` of `lib` and of `web` auto, `edge` of `web` auto, `next` of `lib` manual and bound to `beta`, and `stable` of each manual and bound to its `beta`, in that order

#### Scenario: No channel declared

- **WHEN** the file at the revision holds `[acceptance]` and no `[channels]` or `[installations]`, or the revision holds no policy file
- **THEN** the channels answer `beta` auto and `stable` manual and bound to `beta`

#### Scenario: A checkout's channel is not read

- **WHEN** the working tree's policy file declares a channel the file at the revision does not
- **THEN** the channels at that revision do not list it (65, core.22)

### Requirement: How a declared channel moves is read from its table

A channel's table in force SHALL name its promotion policy in `policy`,
`auto` or `manual`, and be read as `auto` where it writes none, as an
installation's is; and SHALL be bound where it names `promotes_from`
(`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`,
37, 131). Any other `policy` word SHALL be unreadable naming the table
and the word.

#### Scenario: A hand-declared following channel

- **WHEN** `[channels.edge]` names `policy = "auto"`
- **THEN** `edge` is listed auto and bound to no channel

#### Scenario: A channel of neither key

- **WHEN** `[channels.edge]` names only `require`
- **THEN** `edge` is listed auto and bound to no channel

#### Scenario: A manual channel bound to another

- **WHEN** `[channels.next]` names `policy = "manual"` and `promotes_from = "beta"`
- **THEN** `next` is listed manual and bound to `beta`

#### Scenario: An auto channel bound to another

- **WHEN** `[channels.next]` names `promotes_from = "beta"` and no `policy`
- **THEN** `next` is listed auto and bound to `beta`

#### Scenario: A policy word there is not

- **WHEN** `[channels.edge]` names `policy = "sometimes"`
- **THEN** the channels are unreadable naming `[channels.edge]` and `sometimes`

### Requirement: A following channel's prereleases are read from its table

An auto channel bound to no other SHALL take releases alone unless its
table in force names `prereleases = true`, and then prereleases too
(C.10). `prereleases` in the table in force of a manual channel, or of
one bound to another, SHALL be unreadable naming the table and the key,
since such a channel takes no version from a publish of its own choosing
(37).

#### Scenario: A hand-declared channel taking prereleases

- **WHEN** `[channels.edge]` names `policy = "auto"` and `prereleases = true`
- **THEN** `edge` is listed auto with prereleases

#### Scenario: prereleases on a bound channel

- **WHEN** `[channels.stable]` names `prereleases = true`
- **THEN** the channels are unreadable naming `[channels.stable]` and `prereleases`

#### Scenario: prereleases on a manual channel bound to none

- **WHEN** `[channels.edge]` names `policy = "manual"` and `prereleases = true`
- **THEN** the channels are unreadable naming `[channels.edge]` and `prereleases`

#### Scenario: prereleases on a bound auto channel

- **WHEN** `[channels.next]` names `promotes_from = "beta"`, `policy = "auto"` and `prereleases = true`
- **THEN** the channels are unreadable naming `[channels.next]` and `prereleases`

### Requirement: approvers names who may ask

A manual channel's table MAY name `approvers`, a list of teams of the
account, each `@<name>`, and the policy for the channel SHALL answer
them as its approvers; for a channel a manual installation makes, the
`approvers` its installation names (C.10,
`every-gate-names-its-approvers-as-members`). Where none is named, and
for every auto channel, the policy SHALL answer none named, with each
member `[signers]` lets claim a promotion as one that may sign a
person's move.

#### Scenario: Approvers under a given

- **WHEN** `[signers.ci]` names a workflow and `[signers.chuck]` and `[signers.dana]` each a member under `acme`, each with kinds `promotion`, and `[channels.stable]` names `approvers = ["@release"]`
- **THEN** the policy for `stable` names the team `@release` as its approvers and no member as one that may sign a person's move, and its promoters are `ci` alone

#### Scenario: No approvers named

- **WHEN** `[signers.ci]` names a workflow and `[signers.chuck]` and `[signers.dana]` each a member under `acme`, each with kinds `promotion`, and `[channels.stable]` names no `approvers`
- **THEN** the policy for `stable` answers that it names no approvers, and `chuck` and `dana` as the signers that may sign a person's move, never `ci` and never as approvers it names

#### Scenario: An auto channel's person's move

- **WHEN** `[signers.ci]` names a workflow and `[signers.chuck]` and `[signers.dana]` each a member under `acme`, each with kinds `promotion`, and the file writes no line under `beta`
- **THEN** the policy for `beta` answers that it names no approvers, and `chuck` and `dana` as the signers that may sign a person's move

#### Scenario: No member listed

- **WHEN** `[signers.ci]` names kinds `promotion` and the file lists no member
- **THEN** the policy for `stable` answers that it names no approvers, and no signer that may sign a person's move

#### Scenario: An approver no table names

- **WHEN** `[channels.stable]` names `approvers = ["nobody"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `nobody`, saying approvers names teams of the account

### Requirement: The table in force lays the fragment beneath the file

The profile SHALL read every answer from one table in force: the
repository's file as written, with the fragment's table of each channel
it holds laid beneath the repository's table of that channel in every
component, as `[channels.<name>]` where no component is declared and
`[channels.<component>.<name>]` where components are (C.10, 125).

#### Scenario: A line under one component's given

- **WHEN** the file declares `lib` and `web` and `[channels.lib.stable]` requires a rebuild from `verifier`
- **THEN** the policy for `stable` of `lib` requires the rebuild, and the policy for `stable` of `web` requires no claim, both manual and bound to their component's `beta`

#### Scenario: A line that restates how a given moves

- **WHEN** `[channels.stable]` names `policy = "manual"`, `promotes_from = "beta"` and a `require`
- **THEN** `stable` is listed manual and bound to `beta`, and its policy requires the line's claims

#### Scenario: A fragment that does not parse

- **WHEN** the profile is given a fragment that is not well formed, and the channels or any policy are asked
- **THEN** the answer is unreadable naming the givens, with the parser's words verbatim

#### Scenario: The shipped fragment

- **WHEN** the shipped fragment is read
- **THEN** it parses, declares `beta` auto with releases alone and `stable` manual and bound to `beta`, gives thirty days' keeping, and holds no channel off

### Requirement: The fragment marks what it holds back

The fragment SHALL mark a channel it holds until a repository switches
it on with `held = true`, a key of the fragment alone: such a channel
SHALL be in force wherever the repository writes its table, and nowhere
else (C.10). `held`, or `on`, written in the repository's file SHALL be
unreadable naming the table and the key, saying that writing a
channel's table is the switch and that nothing turns `beta` or `stable`
off.

#### Scenario: A held given switched on by an empty table

- **WHEN** the file declares no component and holds `[channels.lts]` with nothing under it
- **THEN** `lts` is listed bound to `stable`, its keys the fragment's

#### Scenario: held written by the repository

- **WHEN** `[channels.stable]` names `held = true`
- **THEN** the channels are unreadable naming `[channels.stable]` and `held`, and saying that nothing turns `stable` off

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
signer claim reports of any installation the file declares (116), or,
where the table names `installations`, of those alone. No signer SHALL
be let claim a report by any rule of the profile's own: a file whose
`[signers]` lists no signer with `report` lets none (C.10, 116).

#### Scenario: The deployer may report

- **WHEN** `[signers.deployer]` names `kinds = ["provenance", "report"]`
- **THEN** a policy requiring a report names `deployer` as a signer that may claim one

#### Scenario: The one host and no report

- **WHEN** `[signers.laptop]` names `kinds = ["provenance"]` alone, and no other signer is named
- **THEN** `laptop` may claim provenance alone, and no promotion and no report

### Requirement: A require names a report only as a soak

A `require` entry of kind `report` that names no `soak_time` SHALL make
the file unreadable naming its table: a report is required of an
installation as a soak, naming the installation and its soak time, or
by the channel an `after` makes, of the installations it names (C.10,
`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`).

#### Scenario: A report a require names

- **WHEN** `[channels.us]` writes `require = [{ kind = "report", signers = ["deployer"] }]`
- **THEN** the policy file is unreadable naming `[channels.us]` and the report

#### Scenario: A report of an installation with no soak time

- **WHEN** `[channels.stable]` writes `require = [{ kind = "report", installation = "staging", signers = ["deployer"] }]`
- **THEN** the policy file is unreadable naming `[channels.stable]`, the report and `soak_time`

### Requirement: A channel an after makes lists its installations

The profile SHALL list a channel an installation's `after` makes as
bound to the channel the installations it names follow, coming after
those installations, in the order `after` names them (131, C.10). A
channel bound by `promotes_from`, or by a manual installation, SHALL come
after none.

#### Scenario: eu after us

- **WHEN** `us` names `stable` with `policy = "manual"`, and `eu` names `stable` with `after = ["us"]`
- **THEN** the channels answer lists `eu` bound to `us` and coming after `us`, and `us` bound to `stable` and coming after none

### Requirement: The policy for an after channel requires a report of each installation

The policy for a channel an `after` makes SHALL require, after any
claim its line adds, one report of each installation it comes after, in
the order `after` names them. Each SHALL be by the signers `[signers]`
lets claim a report of that installation (83, 116, C.10). Where none
may, that requirement SHALL name no signer, and every version SHALL be
refused naming the first such, so the channel never moves on a report
nobody may make.

#### Scenario: eu's policy

- **WHEN** `[signers.deployer]` may claim promotion and report, and `eu` names `after = ["us"]`
- **THEN** the policy for `eu` requires a report of `us` by `deployer`, and names `deployer` as its promoter

#### Scenario: Nobody may report

- **WHEN** `eu` names `after = ["us"]` and no signer's kinds hold `report`
- **THEN** the policy for `eu` requires a report of `us` by no signer, and each check of a version under it refuses the version naming that report

#### Scenario: Two installations, each with a reporter of its own

- **WHEN** `eu` names `after = ["us", "ca"]`, `[signers.job]` and `[signers.mac]` may claim a report, `job` names `installations = ["us"]` and `mac` names `installations = ["ca"]`
- **THEN** the policy for `eu` requires a report of `us` by `job` alone and a report of `ca` by `mac` alone

### Requirement: The policy for a layout with no table

Where the revision holds no policy file, the answer for a layout SHALL
be absent naming it, and where its file holds no `[layout]`, the answer
for a layout SHALL be the given policy for a layout (C.10).

#### Scenario: A file of channels alone

- **WHEN** the file holds `[channels.stable]` and no `[acceptance]` or `[layout]`, and the policy for a layout is asked
- **THEN** it is the given policy for a layout, marked as given

### Requirement: The channels of a revision or file that cannot be read

A revision the repository does not hold, or a file that cannot be read,
SHALL make the channels answer as policy-for answers it (58, 59).

#### Scenario: Channels at a revision the repository does not hold

- **WHEN** the channels are asked at a revision the repository does not hold
- **THEN** the answer is the one policy-for gives at that revision

### Requirement: An approver that is no team is unreadable

A name in `approvers` that is no team, `@` and a name of one character
or more holding no `@` and no white space, SHALL be unreadable naming
the table and the name, since a file names a gate's approvers as teams
and never a person (C.10, `every-gate-names-its-approvers-as-members`).
An empty list SHALL be unreadable naming the table, since it would read
as naming no one.

#### Scenario: An empty approvers list

- **WHEN** `[channels.stable]` names `approvers = []`
- **THEN** the channels are unreadable naming `[channels.stable]`

#### Scenario: A signer named as an approver

- **WHEN** `[signers.desk]` names a key and `kinds = ["promotion"]`, and `[channels.stable]` names `approvers = ["desk"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `desk`, saying it is no team

#### Scenario: A team of no name

- **WHEN** `[channels.stable]` names `approvers = ["@"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `@`

### Requirement: An installation's target is one adapter's table, carried as written

An installation's `target` SHALL be a table of exactly one key, the name
of the adapter the installation's target is reached through, whose value
is a table, the adapter's settings and its `credentials`, which the
profile SHALL carry as written and read nothing of (C.10, 136,
`timber-meets-each-system-through-an-adapter`). A `target` naming no
adapter or two, or whose adapter's value is not a table, SHALL be
unreadable naming the table and `target`.

#### Scenario: A target's settings carried as written

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site", closures = ["site"] }`
- **THEN** the installation's target is `nix_cache`, with those settings as written

#### Scenario: A target naming no profile

- **WHEN** `[installations.site]` names `channel = "stable"` and `target = {}`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `target`

#### Scenario: An adapter's settings and credentials carried as written

- **WHEN** `[installations.control-plane.production.target.alchemy]` names `stage = "production"` and `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`
- **THEN** the installation's target is `alchemy`, with `stage` and `credentials` as written

### Requirement: A line under a made channel naming approvers is unreadable

A line under a made channel naming `approvers` SHALL be unreadable
naming the table, saying that who may ask for it is written on the
installation, since the made channel takes its installation's (C.10, as
ruled at boomdrivedev/blueprints 088430c).

#### Scenario: Approvers under qa's channel

- **WHEN** the manual installation `qa` names `beta`, and `[channels.qa]` names `approvers = ["@release", "@ops"]`
- **THEN** the channels are unreadable naming `[channels.qa]`, saying who may ask for `qa` is written on `[installations.qa]`

### Requirement: A key the repository writes replaces the fragment's

A key the repository writes SHALL replace the fragment's key alone. The
fragment's `prereleases` SHALL be left out where the repository's
`policy` makes the channel manual or its `promotes_from` binds it, unless the
repository writes its own `prereleases` (C.10).

#### Scenario: stable made to move on each publish

- **WHEN** `[channels.stable]` names `policy = "auto"`
- **THEN** `stable` is listed auto and still bound to `beta`, so it moves at each `timber follow` that moves `beta`

#### Scenario: beta made manual

- **WHEN** `[channels.beta]` names `policy = "manual"`
- **THEN** `beta` is listed manual and bound to no channel

#### Scenario: A given that takes prereleases, bound by the repository

- **WHEN** the fragment holds `canary`, auto with `prereleases = true`, and `[channels.canary]` names `promotes_from = "beta"`
- **THEN** `canary` is listed auto and bound to `beta`, and the channels are read

### Requirement: A fragment that cannot be read makes every answer unreadable

A fragment that does not parse, or holds a table other than a
channel's, SHALL make every answer unreadable naming the givens; the
shipped fragment SHALL parse (C.10).

#### Scenario: A fragment holding another table

- **WHEN** the profile is given a fragment holding `[acceptance]` beside its channels' tables, and the channels are asked
- **THEN** the answer is unreadable naming the givens

### Requirement: The keeping time is read from `[cache]`, given thirty days

The profile SHALL answer the keeping time from `expire_after` under the
file's `[cache]` table, a length of time of `"0s"` or more, as written;
and where the file writes none, or the revision holds no file, the
fragment's `[cache] expire_after = "30d"`, as given (145, C.10,
`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: A time written

- **WHEN** the file at the revision holds `[cache]` with `expire_after = "14d"`
- **THEN** the profile answers fourteen days, written

#### Scenario: No time written

- **WHEN** the file at the revision holds no `[cache]` table
- **THEN** the profile answers thirty days, given

#### Scenario: A time of none

- **WHEN** the file writes `expire_after = "0s"`
- **THEN** the profile answers no time at all, written

#### Scenario: A time shorter than a day

- **WHEN** the file writes `expire_after = "36h"`
- **THEN** the profile answers 129600 seconds, written

### Requirement: A `[cache]` table outside its form is unreadable

A key under `[cache]` other than `expire_after`, and an `expire_after`
that is no length of time, SHALL make the keeping time unreadable naming
the key and the file, with what to write in place of the value (58,
C.10).

#### Scenario: Another key

- **WHEN** the file's `[cache]` writes `keep = 14`
- **THEN** the keeping time is unreadable naming `keep`

#### Scenario: A time of another form

- **WHEN** the file writes `expire_after = "1d12h"`, or `expire_after = 30`
- **THEN** the keeping time is unreadable naming `expire_after`, the first with `36h` to write, and the second saying that `30` has no unit

### Requirement: The profile answers the repository's declarations

The profile SHALL answer declarations from the file at the revision
asked: `outputs`, `[version]`, `[projections]` and `[[component]]` as
`landed-policy` reads them, and each output's build task from
`[build.outputs.<output>] task` (C.3, C.10). It alone SHALL read these
keys, and it SHALL refuse what the core refused of them
(`the-policy-seam-answers-the-repositorys-declarations`).

#### Scenario: Two components and a task

- **WHEN** the file at the revision declares the components `lib` and `app`, each with its outputs, paths, prefix and projections, and `[build.outputs.server]` names `task = "app:build"`
- **THEN** declarations at that revision answer both components as written, `server`'s task `app:build` and no task for the other output

#### Scenario: The one component

- **WHEN** the file at the revision holds `outputs = ["site"]`, `[projections] site = "file"`, `[version] prefix = "r"` and `[build.outputs.site] task = "web:build"`, and no `[[component]]`
- **THEN** declarations answer the one component `repository` over every path with the prefix `r`, the output `site` packed as `file`, and `site`'s task `web:build`

#### Scenario: No file at the revision

- **WHEN** the revision holds no policy file
- **THEN** declarations answer the one component `repository` over every path, with the given rule, no output and no task

#### Scenario: A task that is no text

- **WHEN** the file at the revision holds `[build.outputs.site] task = 3`
- **THEN** declarations answer unreadable naming the file and the revision, with the parser's words verbatim

#### Scenario: Two components with one prefix

- **WHEN** the file at the revision declares two components that carry the same tag prefix
- **THEN** declarations are refused naming both components and the prefix

### Requirement: A component lists the versions that it withdraws

A `[[component]]` MAY hold `withdrawn`, a list of entries of `version` and
`reason`, and declarations SHALL answer each entry under its component. An entry
whose `version` is no semantic version, one listed twice, and one whose `reason` is
white space alone or longer than 1,000 characters SHALL make the declarations
unreadable naming the file, the revision, the component and the entry
(`a-withdrawn-version-stays-published-and-no-channel-moves-to-it@1079a0da1f97`).

#### Scenario: Two versions withdrawn

- **WHEN** `lib` holds `withdrawn` with `1.0.0` and `1.0.1-pre.1`, each with a reason, and `web` holds none
- **THEN** declarations answer both for `lib` with their reasons, and none for `web`

#### Scenario: A version written as its tag

- **WHEN** an entry of `lib` names `version = "lib-v1.0.0"`
- **THEN** declarations are unreadable naming `lib` and `lib-v1.0.0`, and say that a version is written with no prefix

### Requirement: A word that is no kind is refused

A word that is no kind of a claim, `acceptance` and `carried` among them, in
a `[signers.<name>]` table's `kinds`, or as the `kind` of an entry of any
`require`, SHALL make the file unreadable naming the file, the revision, the
table and the word (timber-signs-under-the-public-catalogue-of-claim-kinds,
a-channel-move-is-signed-by-whoever-makes-it).

#### Scenario: Acceptance among a signer's kinds

- **WHEN** `[signers.gate]` names `kinds = ["acceptance", "promotion"]`
- **THEN** the answer is unreadable, naming the file, the revision, `[signers.gate]` and `acceptance`

#### Scenario: Acceptance a channel requires

- **WHEN** `[channels.stable]` writes `require = [{ kind = "acceptance", signers = ["ci"] }]`
- **THEN** the answer is unreadable naming `[channels.stable]` and `acceptance`

#### Scenario: A signer of moves

- **WHEN** `[signers.gate]` names `kinds = ["promotion"]` alone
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

The policy for a given or made channel in force SHALL require the
claims its installation's `require` names, then those a line under it
names, in order, then, for one an `after` makes, its installations'
reports or soaks, and nothing else; and SHALL name as its promoters
every signer but a member that `[signers]` lets claim a promotion,
whatever the line names (C.10). A hand-declared channel's promoters
SHALL be the signers but members its `require` names that may claim
one.

#### Scenario: beta with no line

- **WHEN** `[signers.ci]` names kinds `promotion`, `[signers.laptop]` kinds `provenance`, and no `[channels]`
- **THEN** the policy for `beta` requires no claim and names `ci` as its one promoter

#### Scenario: A member is no promoter

- **WHEN** `[signers.ci]` names kinds `promotion`, and `[signers.chuck]` lists a member under `acme` with kinds `promotion`
- **THEN** the policy for `beta` names `ci` as its one promoter, and `chuck` as one that may sign a person's move of `stable`

#### Scenario: A hand-declared channel's promoters

- **WHEN** `[channels.edge]` requires a provenance from `laptop`, a signer of kinds `provenance`, and `[signers.release]` with kinds `promotion` is named in its `require`
- **THEN** the policy for `edge` names `release` as its one promoter

#### Scenario: A given's line naming another signer

- **WHEN** `[signers.ci]` names kinds `promotion`, `[signers.box]` kinds `rebuild` alone, and `[channels.stable]` requires a rebuild from `box`
- **THEN** the policy for `stable` requires that rebuild alone, and names `ci` alone as its promoter

#### Scenario: A made channel's promoters

- **WHEN** `[signers.ci]` and `[signers.desk]` each name a key and kinds `promotion`, and the manual installation `prod` names `stable`
- **THEN** the policy for `prod` requires no claim and names `ci` and `desk` as its promoters

#### Scenario: An installation's require before its line's

- **WHEN** the manual installation `prod` names `require = [{ kind = "review", signers = ["qa"] }]`, and `[channels.prod]` requires a rebuild from `box`
- **THEN** the policy for `prod` requires the review by `qa`, then the rebuild by `box`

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

### Requirement: An `[adapters]` that is no table of tables is unreadable

An `[adapters]` that is not a table, or an `[adapters.<name>]` that is
not a table, SHALL make the channels and the installations unreadable,
naming the file, the revision and that table.

#### Scenario: A definition that is a string

- **WHEN** the file writes `[adapters]` with `fly = "flyctl deploy"`
- **THEN** the channels and the installations are unreadable naming `[adapters.fly]`

### Requirement: An installation's `runs` names one of four bindings

An installation's `runs` SHALL be a table of exactly one key, `ci`,
`kind`, `schedule` or `preview`, whose value is a string of at least one
character, and the profile SHALL answer it with the installation as
written: the repository's CI service, a kind, a scheduler, or what runs a
preview (`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: The repository's CI

- **WHEN** `[installations.control-plane.production]` names `channel = "stable"` and `runs = { ci = "github-actions" }`
- **THEN** the installations answer `production` of `control-plane`, applied by the CI service `github-actions`

#### Scenario: A kind

- **WHEN** `[installations.cache]` names `channel = "beta"` and `runs = { kind = "timber/apply" }`
- **THEN** the installations answer `cache`, applied by the kind `timber/apply`

#### Scenario: A scheduler

- **WHEN** `[installations.close]` names `channel = "stable"` and `runs = { schedule = "dagu" }`
- **THEN** the installations answer `close`, applied by the scheduler `dagu`

#### Scenario: A preview

- **WHEN** `[channels.control-plane."alpha/*"]` names `branches = "bolt/*"`, and `[installations.control-plane.preview]` names `channel = "alpha/*"` and `runs = { preview = "sluice" }`
- **THEN** the installations answer `preview` of `control-plane`, run as a preview by `sluice`

### Requirement: An installation that writes no `runs` names nothing that runs its apply

An installation whose table writes no `runs` SHALL be read as written,
and the installations answer SHALL carry it with nothing that runs its
apply, never a binding the profile chose for it.

#### Scenario: A table with no `runs`

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`, and no `runs`
- **THEN** the installations answer `site` with its target and nothing that runs its apply

### Requirement: A `runs` outside its form is unreadable

A `runs` that is no table, that names no key or two, that names a key
but `ci`, `kind`, `schedule` and `preview`, or whose value is no string or is
empty, SHALL make the channels and the installations unreadable, naming
the installation's table and the key, and saying that a binding names
`ci`, `kind`, `schedule` or `preview` and no workflow, token or host.

#### Scenario: A workflow inside the binding

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions", workflow = "deploy.yml" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `runs.workflow`, saying a binding names `ci`, `kind`, `schedule` or `preview` and no workflow, token or host

#### Scenario: A host as the binding

- **WHEN** `[installations.site]` names `runs = { host = "deneb" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `runs.host`, saying a binding names `ci`, `kind`, `schedule` or `preview` and no workflow, token or host

#### Scenario: Two bindings

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions", kind = "timber/apply" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]`, `runs.ci` and `runs.kind`

#### Scenario: A binding given a table

- **WHEN** `[installations.site]` names `runs = { ci = { workflow = "deploy.yml" } }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `runs.ci`

#### Scenario: A binding that is a string

- **WHEN** `[installations.site]` names `runs = "github-actions"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `runs`

#### Scenario: An empty binding

- **WHEN** `[installations.site]` names `runs = {}`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `runs`

#### Scenario: A scheduler of no name

- **WHEN** `[installations.site]` names `runs = { schedule = "" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `runs.schedule`

### Requirement: A `ci` binding names a CI service the cloud starts

A `ci` binding SHALL name `github-actions`, whose job the cloud starts, or
`codebuild`, a build in the team's own AWS account. Any other SHALL make the channels and the installations
unreadable, naming the installation's table and the service, and saying
that a CI service that nothing here starts is bound as a `schedule`
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: GitLab named as the CI

- **WHEN** `[installations.site]` names `runs = { ci = "gitlab" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `gitlab`, saying that a CI service that nothing here starts is bound as a `schedule`

#### Scenario: A build in the team's AWS account

- **WHEN** `[installations.site]` names `runs = { ci = "codebuild" }`, and `[ci.codebuild]` names a project and a region
- **THEN** the installations answer `site` applied by the CI service `codebuild`

### Requirement: The names of a kind, a scheduler and a preview are carried as written

The profile SHALL carry the name that a `kind`, a `schedule` or a
`preview` binding gives as written, and SHALL judge none but for being
empty: flume reads a kind's name when the cloud offers its launch, nothing
starts a scheduler, and a preview's name is the program's that answers to
it.

#### Scenario: A kind of another source at a version

- **WHEN** `[installations.cache]` names `runs = { kind = "acme/apply@2" }`
- **THEN** the installations answer `cache` applied by the kind `acme/apply@2`, as written

#### Scenario: A scheduler the profile does not know

- **WHEN** `[installations.box]` names `runs = { schedule = "systemd" }`
- **THEN** the installations answer `box` applied by the scheduler `systemd`, as written

### Requirement: A root is named by a file the repository holds

A `[roots.<name>]` table that names `trusted_root` SHALL name one
trusted root by it, the path of a file in the repository, relative to
its top, in Sigstore's trusted root form. The profile SHALL read that
file at the revision it reads the policy file at, never from a checkout
(143, `the-policy-is-read-from-a-landed-revision`). No signer SHALL be
listed under such a root.

#### Scenario: The account's root named

- **WHEN** the file at a revision holds `[roots.acme]` with `trusted_root = ".config/timber/roots/acme.json"`, and that revision holds the file
- **THEN** the policy reads, and what a signature of it is over names `acme` with that file's digest, as the revision holds it

#### Scenario: A root changed in the checkout alone

- **WHEN** the checkout's `.config/timber/roots/acme.json` differs from the one the landed revision holds
- **THEN** what a signature of the policy is over names the digest of the landed revision's file

### Requirement: A root table that cannot be read is unreadable

A `[roots.<name>]` table naming neither `trusted_root` nor `domain`,
both, or a key besides them; a `trusted_root` that is not a path inside
the repository, or names a file the revision does not hold or that does
not parse as a trusted root; or a `domain` that is not `sha256:` and 64
lowercase hexadecimal digits, SHALL make the policy unreadable naming
the file, the revision and the table, with the parser's words where it
read one (58, 59).

#### Scenario: A root file the revision lacks

- **WHEN** `[roots.acme]` names `.config/timber/roots/acme.json`, and the revision read holds no such file
- **THEN** the policy is unreadable naming the file, the revision, `[roots.acme]` and the path

#### Scenario: A path outside the repository

- **WHEN** `[roots.acme]` names `trusted_root = "../acme.json"`
- **THEN** the policy is unreadable naming `[roots.acme]`, saying the path leaves the repository

#### Scenario: A domain of no digest's form

- **WHEN** `[roots.local]` names `domain = "sha256:9BE0"`
- **THEN** the policy is unreadable naming `[roots.local]` and `domain`, saying a domain is `sha256:` and 64 lowercase hexadecimal digits

#### Scenario: A root that names both

- **WHEN** `[roots.local]` names both `trusted_root` and `domain`
- **THEN** the policy is unreadable naming `[roots.local]`, saying a root names one of the two

### Requirement: The installations' words are read

An installation's keys SHALL be C.10's words, `runs`, `setup`, `address`
and `agents`: its `channel`, `policy` (`auto` where unwritten), `after`,
installations of its component, `target`, `runs` (`an-apply-runs-wherever-the-operator-binds-it`),
`setup`, `address`, `agents`, `approvers` where it is manual, read as a
channel's are, `require` where it makes a channel, and `soak_time` where
it names `after`
(`a-canary-waits-for-the-first-installations-smoke-check-and-soak`).

#### Scenario: An installation naming its target

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming what runs its apply

- **WHEN** `[installations.site]` names `channel = "stable"`, `target.nix_cache = { attic = "fleet:site" }` and `runs = { kind = "timber/apply" }`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming its address

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `address = "https://site.acme.example"`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming its rules for agents' acts

- **WHEN** `[installations.site]` names `channel = "stable"`, and `[installations.site.agents]` names `policy = "auto"`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming its setup

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `setup = "proto"`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation with a target's own key

- **WHEN** `[installations.site]` names `channel = "stable"` and `bucket = "example-site"`
- **THEN** the channels are unreadable naming `[installations.site]` and `bucket`, and saying a target's settings sit in the target's table

#### Scenario: A target naming two profiles

- **WHEN** `[installations.site]` names `channel = "stable"` and a `target` table with the keys `nix_cache` and `bucket`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `target`

#### Scenario: A target whose profile names no table

- **WHEN** `[installations.site]` names `target = { nix_cache = "fleet:site" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `target`

#### Scenario: Approvers in a manual installation's table

- **WHEN** `[signers.ci]` is declared and `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`
- **THEN** the channels answer lists `prod` bound to `stable`, and the policy for `prod` names the team `@release` as its approvers

#### Scenario: Approvers on an installation that moves on its own

- **WHEN** `[installations.site]` names `channel = "stable"` and `approvers = ["@release"]`, and no `policy`
- **THEN** the channels are unreadable naming `[installations.site]` and `approvers`

#### Scenario: An unknown policy word

- **WHEN** `[installations.prod]` names `policy = "sometimes"`
- **THEN** the channels are unreadable naming `[installations.prod]` and `sometimes`

#### Scenario: A canary's second installation

- **WHEN** `[installations.us]` names `channel = "stable"`, and `[installations.eu]` names `channel = "stable"`, `after = ["us"]`, `soak_time = "1h"` and `require = [{ kind = "test", suite = "smoke", installation = "us", signers = ["deployer"] }]`
- **THEN** the channels answer is read, listing `eu` auto, bound to `stable` and coming after `us`

### Requirement: An installation's channel is named for it

The channel a manual or after installation is given SHALL take the
installation's name, in its component, and a line under it SHALL add the
claims it names (C.10). A channel so made that shares a name with a
channel the fragment holds, held or not, or with another made channel,
or a line under it naming another binding, a `policy` other than the one
its installation gives it, or `prereleases`, SHALL be unreadable naming
the table (C.10).

#### Scenario: A manual installation named beta

- **WHEN** `[installations.beta]` names `channel = "stable"` and `policy = "manual"`
- **THEN** the channels are unreadable naming `[installations.beta]`

#### Scenario: A line that restates prod's binding

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `promotes_from = "stable"`, `policy = "manual"` and a `require`
- **THEN** `prod` is listed manual and bound to `stable`, and its policy requires the line's claims

#### Scenario: A line that makes prod auto

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `policy = "auto"`
- **THEN** the channels are unreadable naming `[channels.prod]` and `policy`

#### Scenario: Approvers under a made channel

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `approvers = ["@release"]`
- **THEN** the channels are unreadable naming `[channels.prod]` and `approvers`, and saying who may ask for `prod` is written on `[installations.prod]`

#### Scenario: A manual installation named for a held given

- **WHEN** the fragment holds `lts` held, and `[installations.lts]` names `channel = "stable"` and `policy = "manual"`, and the file writes no `[channels.lts]`
- **THEN** the channels are unreadable naming `[installations.lts]`

### Requirement: The profile answers the installations the file declares

The policy file profile SHALL answer installations at a revision from the
file at that revision's tree and the table in force the channels are
read from, so the two never disagree (136, 65, rule core.22): each
installation, ordered by component and then name, the channel it follows,
the made one where it is manual or names `after`, whether it waits, its
`approvers` where manual, and its target's profile and settings, or
none.

#### Scenario: A cache installation in a component

- **WHEN** the file declares a component `swancloud-srv` and `[installations.swancloud-srv.cache]` names `channel = "beta"` and `target.nix_cache = { attic = "fleet:swancloud", closures = ["swancloud-srv"] }`
- **THEN** installations answers `cache` of `swancloud-srv`, following `beta` of `swancloud-srv`, not waiting, with the profile `nix_cache` and the settings `attic` and `closures` as written

#### Scenario: A manual installation follows its made channel

- **WHEN** `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`
- **THEN** installations answers `prod` following the channel `prod`, waiting on the team `@release`

#### Scenario: An installation with no target

- **WHEN** `[installations.prod]` names `channel = "stable"` and no `target`
- **THEN** installations answers `prod` with no target

#### Scenario: No installation declared

- **WHEN** the file at a revision declares no installation
- **THEN** installations answers an empty list

### Requirement: The installations are unreadable as the channels are

A file that declares no installation, or no file, SHALL answer
installations with an empty list. A file whose installations' tables are
unreadable SHALL answer installations unreadable naming the table, as it
answers the channels.

#### Scenario: No policy file

- **WHEN** the revision's tree holds no `.config/timber.toml`
- **THEN** installations answers an empty list

#### Scenario: A broken installation table

- **WHEN** `[installations.prod]` names `policy = "sometimes"`
- **THEN** installations answers unreadable naming `[installations.prod]`, as the channels do

### Requirement: An installation's words outside C.10 are unreadable

Any `policy` but `auto` or `manual`, or a `channel` the file does not
declare, give or make, SHALL be unreadable naming the table.
`approvers` on an installation that is not manual SHALL be unreadable
naming the table and the key. Any key but `channel`, `policy`, `after`,
`target`, `runs`, `setup`, `address`, `agents`, `approvers`, `require`
and `soak_time` SHALL be unreadable naming the table and the key, since
a target's own settings sit in the target's table and nowhere else
(C.10).

#### Scenario: A channel the file does not give

- **WHEN** `[installations.site]` names `channel = "nightly"`, which the file neither declares, gives nor makes
- **THEN** the channels are unreadable naming `[installations.site]`

#### Scenario: A workflow named beside the installation's words

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `workflow = "deploy.yml"`
- **THEN** the channels are unreadable naming `[installations.site]` and `workflow`

#### Scenario: A domain named beside the installation's address

- **WHEN** `[installations.site]` names `channel = "stable"`, `address = "https://site.acme.example"` and `domain = "site.acme.example"`
- **THEN** the channels are unreadable naming `[installations.site]` and `domain`

#### Scenario: A key of the agents' rules written on the installation

- **WHEN** `[installations.site]` names `channel = "stable"` and `access = "1h"`
- **THEN** the channels are unreadable naming `[installations.site]` and `access`

#### Scenario: A toolchain named beside the installation's setup

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }`, `setup = "proto"` and `toolchain = "devenv"`
- **THEN** the channels are unreadable naming `[installations.site]` and `toolchain`

### Requirement: An installation is declared under its component

An installation SHALL be declared as `[installations.<name>]` where no
component is declared and `[installations.<component>.<name>]` where
components are (C.10), or by an integration's release table
(`integrations`).

#### Scenario: An installation of one of two components

- **WHEN** the file declares `lib` and `web`, and `[installations.web.site]` names `channel = "stable"`
- **THEN** `site` is an installation of `web`, following `stable` of `web`

#### Scenario: An installation that a release table declares

- **WHEN** the file declares `cli`, and `[integrations.github.releases.cli]` names `channel = "stable"`
- **THEN** `github` is an installation of `cli`, following `stable` of `cli`

### Requirement: The repository defines the adapters its installations name under `[adapters.<name>]`

The profile SHALL read `[adapters]` as a table of tables, each an
adapter's definition, and SHALL carry with an installation's target the
definition of the adapter it names, as written, where the file writes
one, and none where it does not. Of a definition it SHALL judge the names
of the keys alone, and of one that names `release` its form too
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: An installation whose adapter the repository defines

- **WHEN** the file defines `[adapters.fly]` and `[installations.web.production]` names `target.fly = { app = "acme-web" }`
- **THEN** the installations answer `production` of `web` with its target `fly`, its settings, and the definition `[adapters.fly]` as written

#### Scenario: An adapter the repository does not define

- **WHEN** the file defines no `[adapters.alchemy]` and an installation names `target.alchemy`
- **THEN** the installation's target is `alchemy` with no definition carried

#### Scenario: A definition the profile does not judge

- **WHEN** the file defines `[adapters.fly]` holding `apply = "flyctl deploy"`, a known key whose value is not of its form
- **THEN** the installations answer carries that definition as written, and the profile answers no refusal of it

### Requirement: An installation's `address` is one https URL, carried as written

An installation's `address` SHALL be text naming one https URL where the
installation answers, and the profile SHALL answer it with the
installation exactly as written, never put into another form
(`an-installations-address-is-declared-in-its-policy`). Each installation
SHALL carry its own address, and the profile SHALL compare no
installation's address with another's.

#### Scenario: An address carried as written

- **WHEN** the file declares `web`, and `[installations.web.staging]` names `channel = "beta"` and `address = "https://staging.acme.example"`
- **THEN** the installations answer `staging` of `web` with the address `https://staging.acme.example`, as written, with no `/` added

#### Scenario: An address with a port, a path and a query

- **WHEN** `[installations.site]` names `channel = "stable"` and `address = "https://acme.example:8443/app?tenant=demo"`
- **THEN** the installations answer `site` with the address `https://acme.example:8443/app?tenant=demo`, as written

#### Scenario: Two installations of one component, each at its own address

- **WHEN** the file declares `web`, `[installations.web.staging]` names `channel = "beta"` and `address = "https://staging.acme.example"`, and `[installations.web.demo]` names `channel = "stable"` and `address = "https://demo.acme.example"`
- **THEN** the installations answer `demo` of `web` at `https://demo.acme.example` and `staging` of `web` at `https://staging.acme.example`

### Requirement: An installation that writes no `address` has none

An installation whose table writes no `address` SHALL be read as written,
and the installations answer SHALL carry it with no address, never one
the profile made from its name, its target or the repository.

#### Scenario: A table with no `address`

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`, and no `address`
- **THEN** the installations answer `site` with its target and no address

### Requirement: An `address` outside its form is unreadable

An `address` that is no text, that does not start `https://`, that holds
a space or a control character, that does not parse as a URL with a
host, or that names a user or a password SHALL make the channels and the
installations unreadable, naming the installation's table and `address`,
saying that an address is one https URL with a host and no user or
password, and never repeating the address as written
(`no-credential-in-the-repository`).

#### Scenario: Two addresses in a list

- **WHEN** `[installations.site]` names `address = ["https://a.acme.example", "https://b.acme.example"]`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`, saying an address is one https URL with a host and no user or password

#### Scenario: An address over http

- **WHEN** `[installations.site]` names `address = "http://site.acme.example"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address with no scheme

- **WHEN** `[installations.site]` names `address = "site.acme.example"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address holding a space

- **WHEN** `[installations.site]` names `address = "https://site.acme.example/a b"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address with no host

- **WHEN** `[installations.site]` names `address = "https://"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address that is no URL

- **WHEN** `[installations.site]` names `address = "https://[::1"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address holding a password

- **WHEN** `[installations.site]` names `address = "https://deploy:hunter2@site.acme.example"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`, and the words hold no `hunter2`

### Requirement: approvers under an auto channel is unreadable

`approvers` in the table in force of an auto channel SHALL be
unreadable naming the table and the key, saying that only a manual
channel waits for an approval, as on an installation whose policy is
`auto` (C.10,
`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`).

#### Scenario: approvers under beta

- **WHEN** `[channels.beta]` names `approvers = ["@release"]`
- **THEN** the channels are unreadable naming `[channels.beta]` and `approvers`, saying only a manual channel waits for an approval

#### Scenario: stable made auto, keeping its approvers

- **WHEN** `[channels.stable]` names `policy = "auto"` and `approvers = ["@release"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `approvers`

### Requirement: The profile answers what a signature of the policy is over

The profile SHALL answer the SHA-256 of the bytes of `.config/timber.toml`
at the revision asked, or of no bytes where the revision holds no file.
It SHALL answer each `[roots.<name>]` by its name and its `trusted_root`
path, with the SHA-256 of that file's bytes in the same tree, in order by
name. It SHALL answer each member that may claim a promotion, in the
file's order. Each file SHALL be read from the revision's tree, never from
a checkout.

#### Scenario: A file with one root

- **WHEN** the file at a revision names `[roots.acme] trusted_root = ".config/timber/roots/acme.json"` and `[roots.home] domain = "sha256:4c1f…"`, and lists `chuck` with `key = "sha256:7c2f…@home"` and `kinds = ["promotion"]`
- **THEN** the answer names the digest of the file's bytes, which hold the pinned domain, `acme` alone among the roots with its path and the digest of that root file's bytes, and `chuck` among the members

#### Scenario: A checkout's edit is not read

- **WHEN** a checkout's working tree holds a policy file or a root file that differs from the one at the revision asked
- **THEN** the digests answered are those of the files at the revision

#### Scenario: A root file that cannot be read

- **WHEN** a `[roots]` table names a file that the revision lacks
- **THEN** the answer is unreadable, naming the file, the revision and the table, as each answer of that revision is

### Requirement: The profile answers the first policy along the first-parent line

The profile SHALL answer, for a revision, the oldest revision on its
first-parent line, the revision itself among them, whose file lets a
member claim a promotion. It SHALL read only the revisions on that line
that change `.config/timber.toml`, oldest first, and stop at the first
whose file does. A revision whose file cannot be read SHALL let no member
claim a promotion. Where none does, the answer SHALL be none.

#### Scenario: Members added by a later commit

- **WHEN** the first commit adds a file that lists only `main`, a workflow, and a later commit on the first-parent line lists `chuck` as a member that may claim a promotion
- **THEN** the answer is the later commit

#### Scenario: A member added on a merged branch

- **WHEN** a commit on a side branch lists the first member, and the branch's merge commit brings it onto the first-parent line
- **THEN** the answer is the merge commit, and not the side branch's commit

#### Scenario: A malformed file before the first member

- **WHEN** a commit on the line holds a file that cannot be parsed, and a later one lists the first member
- **THEN** the answer is the later commit

### Requirement: policy_change is no kind a signer claims or a require names

`policy_change` in a `[signers.<name>]` table's `kinds`, or as the `kind`
of an entry of any `require`, SHALL make the file unreadable, naming the
file, the revision and the table. The words SHALL say that a member signs
a change of the policy as an approver of the counted policy, and that no
kind lets a signer do so
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

#### Scenario: policy_change among a signer's kinds

- **WHEN** `[signers.chuck]` names `kinds = ["promotion", "policy_change"]`
- **THEN** the answer is unreadable, naming the file, the revision and `[signers.chuck]`, and saying a member signs a change of the policy as an approver of the counted policy

#### Scenario: policy_change a channel requires

- **WHEN** `[channels.stable]` writes `require = [{ kind = "policy_change", signers = ["chuck"] }]`
- **THEN** the answer is unreadable naming `[channels.stable]`, in the same words

### Requirement: `[upstream]` lists the claims a public package requires

`[upstream]` SHALL hold `require`, a list of claims in the order the
verdict reads them, each with its `kind`, its `check` where it is a
verdict, and the `signers` by their names in `[signers]`, as `[layout]`
does, and SHALL name no channel (82, C.10,
`timber-reads-public-packages-through-a-pull-through-cache`). Each claim
SHALL be asked of the package's artifact.

#### Scenario: A fetch by the CI host required

- **WHEN** the file names `[signers.ci]` with `kinds = ["fetch"]` and `[upstream]` requires a fetch from `ci`
- **THEN** the policy for upstream packages requires that fetch alone, asked of the package's artifact, and is not marked as given

#### Scenario: `[upstream]` naming a channel

- **WHEN** `[upstream]` names `promotes_from`
- **THEN** the answer is unreadable, naming the file and the table

### Requirement: The given policy for upstream packages requires a fetch

A file with no `[upstream]` SHALL answer for upstream packages, marked as
given, one required claim: a fetch, by every signer its `[signers]` lets
claim a fetch, in the file's order, and by no signer where it names none
that may, so its reader reads the fetch through its host's trusted
signers (118, C.10). A revision with no policy file SHALL answer absent
naming the audience, as for a layout.

#### Scenario: No signer may claim a fetch

- **WHEN** the file names `[signers.ci]` with `kinds = ["promotion"]` alone, and no `[upstream]`
- **THEN** the policy for upstream packages requires a fetch naming no signer, marked as given, never absent and never unreadable

#### Scenario: A signer that may claim a fetch

- **WHEN** the file names `[signers.ci]` with `kinds = ["promotion", "fetch"]`, and no `[upstream]`
- **THEN** the policy for upstream packages requires a fetch by `ci`, marked as given

### Requirement: fetch is a kind a signer may claim

A `[signers.<name>]` table's `kinds` SHALL take `fetch`, letting that
signer claim the fetch of a public package (116). A `require` entry of
kind `fetch` SHALL be read in `[upstream]` alone; one in `[acceptance]`,
`[layout]` or a channel's table SHALL make the file unreadable naming
that table, since no version of the owner's carries a fetch.

#### Scenario: A host that fetches

- **WHEN** `[signers.box]` names `kinds = ["fetch"]`
- **THEN** a policy requiring a fetch names `box` as a signer that may claim one, and `box` may claim nothing else

#### Scenario: A fetch the layout line requires

- **WHEN** `[layout]` writes `require = [{ kind = "fetch", signers = ["box"] }]`
- **THEN** the answer is unreadable naming `[layout]`, saying a fetch is required under `[upstream]` alone

### Requirement: An `[upstream]` table outside its form is unreadable

A key under `[upstream]` other than `require`, or a `require` entry
outside its form as `[layout]`'s are, SHALL make the policy for upstream
packages unreadable naming the file, the revision and the table (58,
59).

#### Scenario: An unknown key

- **WHEN** the file's `[upstream]` writes `admit = ["left-pad"]`
- **THEN** the policy for upstream packages is unreadable, naming the file, the revision and `[upstream]`

### Requirement: The policy for upstream packages carries the file's signers

The policy for upstream packages, given or written, SHALL carry every
signer `[signers]` names, in the file's order, each with what it may
claim, so a consumer reads each claim through its file's signers alone
where the file names one for it, and through its host's trusted signers
only where the file names none (C.10, 118).

#### Scenario: The signers carried

- **WHEN** the file names `[signers.ci]` with `kinds = ["fetch"]` and `[signers.laptop]` with `kinds = ["provenance"]`, with or without an `[upstream]`
- **THEN** the policy for upstream packages carries `ci` then `laptop`, each with its verifier and the kinds the file lets it claim

### Requirement: A channel names the installations its followers see

A channel's table in force MAY name `followers_see`, a list of
installations of the channel's component that the file declares,
whichever channel each follows; its followers SHALL see those, in the
order written, each once, and none where it names none
(`a-follow-carries-where-the-publisher-runs-each-version`, C.10). A
line under a channel an installation makes MAY name it, as it changes
nothing of how that channel moves.

#### Scenario: Stable's followers see two installations

- **WHEN** the file declares `production`, following `stable`, and `staging`, following `beta`, and `[channels.stable]` names `followers_see = ["production", "staging"]`
- **THEN** the channels answer `stable` with `production` and `staging` as the installations its followers see, in that order, and `beta` with none

#### Scenario: A channel that names none

- **WHEN** the file declares `production`, following `stable`, and no channel's table names `followers_see`
- **THEN** every channel is answered with no installation its followers see

#### Scenario: A name written twice

- **WHEN** `[channels.stable]` names `followers_see = ["production", "production"]`
- **THEN** `stable` is answered with `production` once

#### Scenario: A component's channel

- **WHEN** the file declares `lib` and `web`, `[installations.web.site]` names `channel = "stable"`, and `[channels.web.stable]` names `followers_see = ["site"]`
- **THEN** `stable` of `web` is answered with `site`, and `stable` of `lib` with none

#### Scenario: A line under a manual installation's channel

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `followers_see = ["prod"]`
- **THEN** `prod` is listed manual and bound to `stable`, with `prod` as the installation its followers see

### Requirement: A `followers_see` outside its form is unreadable

A `followers_see` that is no list of text SHALL make the channels and
the installations unreadable naming the channel's table and
`followers_see`. A name in it that is no installation of the channel's
component that the file declares SHALL make them unreadable naming the
table, `followers_see` and the name (C.10).

#### Scenario: A word in place of a list

- **WHEN** `[channels.stable]` names `followers_see = "production"`
- **THEN** the channels are unreadable naming `[channels.stable]` and `followers_see`

#### Scenario: An installation the file does not declare

- **WHEN** the file declares no installation `demo`, and `[channels.stable]` names `followers_see = ["demo"]`
- **THEN** the channels are unreadable naming `[channels.stable]`, `followers_see` and `demo`

#### Scenario: An installation of another component

- **WHEN** the file declares `lib` and `web`, `[installations.web.site]` names `channel = "stable"`, and `[channels.lib.stable]` names `followers_see = ["site"]`
- **THEN** the channels are unreadable naming `[channels.lib.stable]`, `followers_see` and `site`

### Requirement: The givens' fragment names no installation a follower sees

A table of the givens' fragment that names `followers_see` SHALL make
every answer unreadable naming the fragment and the key, as any key a
given's table does not hold, since a fragment knows no repository's
installations; the givens' channels SHALL show their followers none
until the repository's line names some (C.10).

#### Scenario: A fragment naming followers_see

- **WHEN** the fragment's `[channels.stable]` names `followers_see = ["production"]`
- **THEN** the channels are unreadable naming the givens' `[channels.stable]` and `followers_see`

#### Scenario: The givens as shipped

- **WHEN** the file at the revision holds `[acceptance]` and no `[channels]`, over the fragment shipped
- **THEN** `beta` and `stable` are each answered with no installation their followers see

### Requirement: A test in a channel's require names its suite and its installation

A `require` entry of kind `test` in a channel's table, or an
installation's, MAY name `suite`, the suite it is of by the name the
policy gives it, text of one character or more, and `installation`, the
installation the suite passed on, and the policy for the channel SHALL
answer both
(`stable-moves-once-every-requirement-of-its-policy-holds`). An entry of
`[acceptance]`, `[layout]` or `[upstream]` naming either SHALL be
unreadable naming the table and the key.

#### Scenario: stable's suite on staging

- **WHEN** `[installations.staging]` follows `beta`, and `[channels.stable]` requires `{ kind = "test", suite = "e2e", installation = "staging", signers = ["qa"] }`
- **THEN** the policy for `stable` requires a test of the suite `e2e` on `staging` by `qa`

#### Scenario: A suite of no characters

- **WHEN** `[channels.stable]` requires `{ kind = "test", suite = "", signers = ["qa"] }`
- **THEN** the policy file is unreadable naming `[channels.stable]` and `suite`

#### Scenario: A suite the claims each version requires name

- **WHEN** `[acceptance]` requires `{ kind = "test", suite = "e2e", signers = ["qa"] }`
- **THEN** the policy file is unreadable naming `[acceptance]` and `suite`

### Requirement: A soak in a channel's require names its installation and its soak time

A `require` entry of kind `report` naming `installation` and `soak_time`
SHALL be a soak: that the installation ran the version, or a later one,
for the soak time with no failed apply and no move back
(`soak@8dc7f78bd4a9`,
`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`). The
policy for the channel SHALL answer it as a required report of that
installation with that soak time, by the signers it names.

#### Scenario: stable waits on staging's soak

- **WHEN** `[signers.deployer]` may claim a report, `[installations.staging]` follows `beta`, and `[channels.stable]` requires `{ kind = "report", installation = "staging", soak_time = "48h", signers = ["deployer"] }`
- **THEN** the policy for `stable` requires a soak of `staging` for `48h` by `deployer`

#### Scenario: A soak in acceptance

- **WHEN** `[acceptance]` requires `{ kind = "report", installation = "staging", soak_time = "48h", signers = ["deployer"] }`
- **THEN** the policy file is unreadable naming `[acceptance]`

### Requirement: A soak time is a whole number and one unit

A `soak_time` SHALL be a length of time: text of a whole number and one
of `s`, `m`, `h`, `d` and `w`, of `"1s"` or more, with no greatest time
of its own (`a-length-of-time-is-a-whole-number-and-one-unit`). The
profile SHALL answer it as written. Any other value SHALL be unreadable
naming the table, the key and the value, with what to write in its place
(58).

#### Scenario: Two days

- **WHEN** a soak names `soak_time = "2d"`
- **THEN** the policy answers the soak time `2d`, which is 172800 seconds

#### Scenario: A week and ninety seconds

- **WHEN** one soak names `soak_time = "1w"` and another `soak_time = "90s"`
- **THEN** the policy answers `1w`, which is 604800 seconds, and `90s`, which is 90

#### Scenario: A soak time of two parts

- **WHEN** a soak names `soak_time = "1h30m"`
- **THEN** the policy file is unreadable naming the table, `soak_time` and `1h30m`, with `90m` to write

#### Scenario: A soak time of no unit

- **WHEN** a soak names `soak_time = "48"`
- **THEN** the policy file is unreadable naming the table and `48`

#### Scenario: A soak time of zero

- **WHEN** a soak names `soak_time = "0h"`
- **THEN** the policy file is unreadable naming the table and `0h`, and the least time, `1s`

### Requirement: A suite's or a soak's installation is one of the channel's component

The `installation` a test or a soak names SHALL be one the file
declares in the channel's component, whichever channel it follows. An
installation the file does not declare there SHALL make the channels
and the policy for the channel unreadable, naming the table and the
installation.

#### Scenario: A soak of an installation not declared

- **WHEN** `[channels.stable]` requires a soak of `qa`, and the file declares no installation `qa`
- **THEN** the policy file is unreadable naming `[channels.stable]` and `qa`

### Requirement: A channel that takes each publish requires nothing of an installation

A test naming an installation, or a soak, in the table in force of an
auto channel bound to no other SHALL be unreadable naming the table,
since that channel takes each publish at once and no installation runs
a version before a channel names it (C.10). A manual channel, or one
bound to another, MAY require either.

#### Scenario: beta waiting on a soak

- **WHEN** `[channels.beta]` requires a soak of `staging` for `1h`
- **THEN** the policy file is unreadable naming `[channels.beta]` and the soak

#### Scenario: A manual channel's soak

- **WHEN** `[channels.stable]`, manual and bound to `beta`, requires a soak of `staging` for `48h`
- **THEN** the policy for `stable` requires that soak

### Requirement: A check is named on a verdict or a required check alone

A `require` entry naming `check` SHALL be of kind `verdict` or `check`;
one of any other kind naming `check` SHALL be unreadable naming the
table, the kind and `check`, since a check is the landing's name of a
verdict and no check of a move reads one on another kind.

#### Scenario: A review naming a check

- **WHEN** `[channels.stable]` requires `{ kind = "review", check = "cli:test", signers = ["qa"] }`
- **THEN** the policy file is unreadable naming `[channels.stable]`, `review` and `check`

### Requirement: An installation's require is its channel's own claims

An installation that makes a channel, manual or naming `after`, MAY
name `require`, a list of entries in a channel's form, and its channel
SHALL require them first among its own claims. `require` on an
installation that makes no channel SHALL be unreadable naming the table
and the key, saying that the channel it follows names what a move into
it requires
(`a-canary-waits-for-the-first-installations-smoke-check-and-soak`).

#### Scenario: eu waits for the smoke check on us

- **WHEN** `[installations.eu]` names `after = ["us"]` and `require = [{ kind = "test", suite = "smoke", installation = "us", signers = ["deployer"] }]`
- **THEN** the policy for `eu` requires the test of `smoke` on `us` by `deployer`, then a report of `us`

#### Scenario: require on an installation that makes no channel

- **WHEN** `[installations.site]` names `channel = "stable"` and `require = [{ kind = "review", signers = ["qa"] }]`
- **THEN** the channels are unreadable naming `[installations.site]` and `require`

### Requirement: An after installation's soak time makes each of its reports a soak

An installation naming `after` MAY name `soak_time`, in a soak time's
form, and the channel it makes SHALL require, in place of a report of
each installation it comes after, a soak of each for that time, by the
signers `[signers]` lets claim a report of it
(`a-canary-waits-for-the-first-installations-smoke-check-and-soak`).
`soak_time` on an installation naming no `after` SHALL be unreadable
naming the table and the key.

#### Scenario: eu soaks on us

- **WHEN** `[signers.deployer]` may claim a report, and `[installations.eu]` names `after = ["us"]` and `soak_time = "1h"`
- **THEN** the policy for `eu` requires a soak of `us` for `1h` by `deployer`

#### Scenario: A soak time with no after

- **WHEN** `[installations.site]` names `channel = "stable"` and `soak_time = "1h"`
- **THEN** the channels are unreadable naming `[installations.site]` and `soak_time`

### Requirement: An installation's `agents` holds its rules for agents' acts

An installation's table MAY hold `agents`, a table of its rules for an
agent's act through a connection that names the installation, in the
gate's words: `policy`, `auto` or `manual`, and, where manual,
`approvers`, teams read as an installation's are, and `access`, the
longest temporary access a yes may grant. The profile SHALL answer them
with the installation, and they SHALL change nothing of its channel
(`an-agents-act-passes-its-installations-rules`).

#### Scenario: Staging's acts go at once

- **WHEN** the file declares `control-plane`, `[installations.control-plane.staging]` names `channel = "beta"`, and `[installations.control-plane.staging.agents]` names `policy = "auto"`
- **THEN** installations answers `staging` of `control-plane` following `beta`, its agents' acts `auto`, naming no approver and no access

#### Scenario: Production's acts wait on a team of their own

- **WHEN** `[installations.control-plane.production]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`, and its `agents` table names `policy = "manual"`, `approvers = ["@ops"]` and `access = "1h"`
- **THEN** installations answers `production` waiting on `@release`, its agents' acts `manual`, waiting on `@ops`, with the access `1h`

#### Scenario: Rules written inline

- **WHEN** `[installations.site]` names `channel = "stable"` and `agents = { policy = "auto" }`
- **THEN** installations answers `site`, its agents' acts `auto`, as when the rules are written as a table of their own

#### Scenario: Acts that wait on an installation that moves on its own

- **WHEN** `[installations.site]` names `channel = "beta"`, and `[installations.site.agents]` names `policy = "manual"` and `approvers = ["@ops"]`
- **THEN** installations answers `site` following `beta`, not waiting, and `site` makes no channel, its agents' acts `manual`, waiting on `@ops`

### Requirement: An installation that writes no rules for agents' acts waits as manual does

An installation that writes no `agents`, or whose `agents` writes no
`policy`, SHALL answer its agents' acts `manual`. Where its `agents`
names no `approvers`, the profile SHALL answer the installation's own
`approvers`, or none named where it names none, so one set of approvers
serves its promotions and its agents' acts
(`an-agents-act-passes-its-installations-rules`).

#### Scenario: A manual installation that writes no rules

- **WHEN** `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`, and no `agents`
- **THEN** installations answers `prod`, its agents' acts `manual`, waiting on `@release`, with no access

#### Scenario: An installation that moves on its own and writes no rules

- **WHEN** `[installations.site]` names `channel = "beta"`, and no `agents`
- **THEN** installations answers `site`, its agents' acts `manual`, naming no approver, with no access

#### Scenario: Rules that write no policy

- **WHEN** `[installations.site.agents]` names `access = "30m"` alone
- **THEN** installations answers `site`, its agents' acts `manual`, naming no approver, with the access `30m`

#### Scenario: Rules that name no approver of their own

- **WHEN** `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`, and `[installations.prod.agents]` names `policy = "manual"` and `access = "15m"`
- **THEN** installations answers `prod`, its agents' acts `manual`, waiting on `@release`, with the access `15m`

### Requirement: An `access` is one hour or less, carried as written

An `access` SHALL be a length of time in whole minutes, from `"1m"` to
`"1h"` (`a-length-of-time-is-a-whole-number-and-one-unit`), since a yes
grants temporary access for at most one hour
(`a-yes-grants-temporary-access-for-one-task`). The profile SHALL carry
it as written, and answer none where it is unwritten, which reads as one
hour.

#### Scenario: Thirty minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "30m"`
- **THEN** installations answers `prod` with the access `30m`, as written

#### Scenario: Sixty minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "60m"`
- **THEN** installations answers `prod` with the access `60m`, as written, never `1h`

#### Scenario: No access written

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` alone
- **THEN** installations answers `prod` with no access, which reads as one hour

#### Scenario: Two hours

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "2h"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying a yes grants temporary access for at most one hour

#### Scenario: Sixty-one minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "61m"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying a yes grants temporary access for at most one hour

#### Scenario: A day

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "1d"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying a yes grants temporary access for at most one hour

#### Scenario: A number

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = 60`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying that `60` has no unit

#### Scenario: No time

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "0m"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access` and the least time, `1m`

#### Scenario: Seconds that are whole minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "120s"`
- **THEN** installations answers `prod` with the access `120s`, as written, which is two minutes

#### Scenario: Seconds that are not whole minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "90s"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]`, `access` and `90s`, saying that an access is in whole minutes, with `1m` or `2m` to write

#### Scenario: A text that means seconds that are not whole minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "1m30s"`, or `access = 90`
- **THEN** the channels and the installations are unreadable naming `access` and what was written, with `1m` or `2m` to write

### Requirement: Rules for agents' acts outside their form are unreadable

An `agents` that is no table, a `policy` but `auto` or `manual`,
`approvers` or `access` under `auto`, an empty `approvers` or one naming
no team, and any key but `policy`, `approvers` and `access` SHALL make
the channels and the installations unreadable, naming the installation's
`agents` table and the key. A `require` SHALL be refused saying an
agent's act carries no artifact that a claim is required of.

#### Scenario: Rules that are no table

- **WHEN** `[installations.site]` names `channel = "stable"` and `agents = "auto"`
- **THEN** the channels and the installations are unreadable naming `[installations.site.agents]`, saying it is a table of `policy`, `approvers` and `access`

#### Scenario: A policy word there is not

- **WHEN** `[installations.prod.agents]` names `policy = "sometimes"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `sometimes`

#### Scenario: Approvers of acts that go at once

- **WHEN** `[installations.site.agents]` names `policy = "auto"` and `approvers = ["@ops"]`
- **THEN** the channels and the installations are unreadable naming `[installations.site.agents]` and `approvers`, saying only a manual act waits for a yes

#### Scenario: An access for acts that go at once

- **WHEN** `[installations.site.agents]` names `policy = "auto"` and `access = "1h"`
- **THEN** the channels and the installations are unreadable naming `[installations.site.agents]` and `access`, saying only a manual act waits for a yes

#### Scenario: A person named as an approver

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `approvers = ["chuck"]`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `chuck`, saying approvers names teams of the account

#### Scenario: An empty approvers list

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `approvers = []`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]`

#### Scenario: A required claim for an act

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `require = [{ kind = "review", signers = ["qa"] }]`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `require`, saying an agent's act carries no artifact that a claim is required of

#### Scenario: Another key

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `ttl = "1h"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `ttl`, saying the rules hold `policy`, `approvers` and `access`

### Requirement: A channel pattern names the branches whose merges move it

A channel table whose name ends in `/*`, such as `[channels."alpha/*"]`,
or `[channels.<component>."alpha/*"]` where components are declared,
SHALL be read as a channel pattern of its component, naming in
`branches` the branches whose merges move it, one pattern `<prefix>/*`
(`each-bolt-moves-an-alpha-channel-of-its-own`,
`a-channel-is-its-component-and-its-name`).

#### Scenario: A pattern for each bolt

- **WHEN** the file declares no component, and `[channels."alpha/*"]` names `branches = "bolt/*"` and `prereleases = true`
- **THEN** the channels answer carries the pattern `alpha/*` naming `bolt/*`, and lists no channel `alpha/*`

#### Scenario: A pattern of a component

- **WHEN** the file declares `site` and `api`, and `[channels.site."alpha/*"]` names `branches = "bolt/*"`
- **THEN** the channels answer carries the pattern `alpha/*` of `site` naming `bolt/*`, and none of `api`

### Requirement: An installation follows a channel pattern of its component

An installation SHALL follow a channel pattern that a table of its own
component declares, by the pattern's name, as it follows a channel
(`a-bolts-preview-is-deployed-by-timber-or-run-by-sluice-as-its-installation-says`).
One that names a pattern no such table declares SHALL be unreadable, as one
that names no channel is.

#### Scenario: A preview of each bolt

- **WHEN** `[channels."alpha/*"]` names `branches = "bolt/*"`, and `[installations.a]` names `channel = "alpha/*"`
- **THEN** the installations answer `a` following `alpha/*`

#### Scenario: A pattern that no table declares

- **WHEN** `[installations.a]` names `channel = "alpha/*"`, and the file declares no channel pattern
- **THEN** the channels and the installations are unreadable naming `[installations.a]` and `alpha/*`

### Requirement: A channel pattern is no channel in force

The channels answer SHALL carry each channel pattern apart from the
channels in force and the held givens, once each, ordered by name and
then component, with its component and its branches, and SHALL list no
channel in force or held by a pattern's name.

#### Scenario: beta and stable beside a pattern

- **WHEN** the file writes `[channels."alpha/*"]` naming `branches = "bolt/*"` and no other channel
- **THEN** the channels in force are `beta` and `stable`, the held givens are none, and the patterns are `alpha/*` alone

#### Scenario: No pattern

- **WHEN** the file at the revision declares no channel pattern, or the revision holds no policy file
- **THEN** the channels answer carries no pattern

### Requirement: A channel that a pattern makes has a policy

The policy for a channel that no table names and a pattern of its component
makes SHALL be a given channel's: no claim of its own, and the same signers to
move it. Where the pattern's table names `require`, `approvers`,
`promotes_from`, a `policy` other than `auto` or `prereleases = false`, it SHALL
be unreadable naming the table and the key, since nothing holds that gate, and
each version of a bolt is a prerelease
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A bolt's channel

- **WHEN** the file writes `[channels."alpha/*"]` naming `branches = "bolt/*"`, and no `alpha/x`
- **THEN** the policy for `alpha/x` is the one for `beta`, and the policy for `alpha/*` is absent

#### Scenario: A gate on the pattern

- **WHEN** `[channels."alpha/*"]` also names `policy = "manual"`
- **THEN** the policy for `alpha/x` is unreadable naming `[channels."alpha/*"]` and `policy`, and the channels answer is read

### Requirement: A channel pattern outside its form is unreadable

A pattern that names no `branches`; `branches` that is not one string
`<prefix>/*` whose prefix is one or more segments of letters, digits,
`-`, `_` and `.`, none `.` or `..`, joined by `/`; or a pattern's name
holding a `*` before its `/*` SHALL make the channels and the
installations unreadable, naming the table and `branches` or the name.

#### Scenario: A pattern with no branches

- **WHEN** `[channels."alpha/*"]` names `prereleases = true` alone
- **THEN** the channels and the installations are unreadable naming `[channels."alpha/*"]` and `branches`

#### Scenario: Branches of another form

- **WHEN** `[channels."alpha/*"]` names `branches = "bolt/**"`, `branches = "bolt"` or `branches = ["bolt/*"]`
- **THEN** the channels and the installations are unreadable naming `[channels."alpha/*"]` and `branches`

#### Scenario: A star inside a pattern's name

- **WHEN** the file writes `[channels."al*ha/*"]` naming `branches = "bolt/*"`
- **THEN** the channels and the installations are unreadable naming `[channels."al*ha/*"]`

### Requirement: Branches on a channel that is no pattern are unreadable

A channel table whose name does not end in `/*` and that names
`branches` SHALL make the channels and the installations unreadable,
naming the table and `branches`, and saying that only a channel pattern,
a table whose name ends in `/*`, names branches.

#### Scenario: Branches under beta

- **WHEN** `[channels.beta]` names `branches = "bolt/*"`
- **THEN** the channels and the installations are unreadable naming `[channels.beta]` and `branches`, and saying only a channel pattern names branches

### Requirement: An installation applied in CI names its setup

An installation whose `runs` is a `ci` binding MAY name its setup with
`setup`: one name, or a list of names in the order of their install.
The profile SHALL answer the installation with each name in that order,
as written, and SHALL judge no name but for its form: the action that
installs a setup knows which it installs
(`an-installation-applied-in-ci-names-its-setup`).

#### Scenario: One setup

- **WHEN** `[installations.control-plane.staging]` names `channel = "beta"`, `runs = { ci = "github-actions" }` and `setup = "proto"`
- **THEN** the installations answer `staging` of `control-plane`, applied by the CI service `github-actions`, with the setup `proto`

#### Scenario: Two setups in the order of their install

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = ["mise", "proto"]`
- **THEN** the installations answer `site` with the setup `mise` and then `proto`

#### Scenario: A name the profile does not know

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = "acme-tools"`
- **THEN** the installations answer `site` with the setup `acme-tools`, as written

### Requirement: An installation that writes no `setup` names none

An installation whose table writes no `setup`, or writes `setup = []`,
SHALL be answered naming no setup, never a setup the profile chose for
it.

#### Scenario: A table with no `setup`

- **WHEN** `[installations.site]` names `channel = "stable"` and `runs = { ci = "github-actions" }`, and no `setup`
- **THEN** the installations answer `site` applied by the CI service `github-actions`, naming no setup

#### Scenario: An empty list

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = []`
- **THEN** the installations answer `site` naming no setup

### Requirement: A `setup` outside its form is unreadable

A `setup` that is neither a name nor a list, an empty name, a list
holding anything but names, or a list naming one setup twice SHALL make
the channels and the installations unreadable, naming the
installation's table and `setup`, and saying that a setup is one name
or a list of names in the order of their install, each named once.

#### Scenario: A setup that is a number

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = 1`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`, saying a setup is one name or a list of names, each named once

#### Scenario: A setup given a table

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = { proto = "0.63.1" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: A setup of no name

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = ""`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: A list holding a number

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = ["proto", 1]`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: One setup named twice

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = ["proto", "proto"]`
- **THEN** the channels and the installations are unreadable naming `[installations.site]`, `setup` and `proto`

### Requirement: Only an installation applied in CI names a setup

A `setup` that names a setup, on an installation whose `runs` does not name
`ci = "github-actions"` or that writes no `runs`,
SHALL make the channels and the installations unreadable, naming the
installation's table and `setup`, and saying that only an installation that
`github-actions` applies names a setup: a kind's host and a scheduler's machine
keep their own tools, and a build's image holds its own (`an-installation-applied-in-ci-names-its-setup`).

#### Scenario: A kind's installation naming a setup

- **WHEN** `[installations.cache]` names `runs = { kind = "timber/apply" }` and `setup = "proto"`
- **THEN** the channels and the installations are unreadable naming `[installations.cache]` and `setup`, saying only an installation that `github-actions` applies names a setup

#### Scenario: A build's installation naming a setup

- **WHEN** `[installations.site]` names `runs = { ci = "codebuild" }` and `setup = "proto"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: An installation naming a setup and no `runs`

- **WHEN** `[installations.site]` names `channel = "stable"` and `setup = "proto"`, and no `runs`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: A scheduler's installation naming no setup

- **WHEN** `[installations.close]` names `runs = { schedule = "dagu" }` and `setup = []`
- **THEN** the installations answer `close` applied by the scheduler `dagu`, naming no setup

### Requirement: A `[version]` key that would bump a 0.x component otherwise is refused

The profile SHALL refuse declarations whose `[version]` gives
`breaking_always_bump_major = true` or `features_always_bump_minor =
false`, naming the key and
`a-breaking-change-bumps-the-minor-version-while-the-major-is-0`.
`breaking_always_bump_major = false` and `features_always_bump_minor =
true` SHALL read, and the rule SHALL be the one a file that names
neither gives.

#### Scenario: A breaking change bumping the major version

- **WHEN** the file at the revision gives `[version] breaking_always_bump_major = true`
- **THEN** declarations are refused, naming `breaking_always_bump_major = true` and `a-breaking-change-bumps-the-minor-version-while-the-major-is-0` (the case `a-breaking-change-bumping-the-major-version.toml` of the policy file's `wrong/` table)

#### Scenario: A feature bumping the patch version

- **WHEN** the file at the revision gives `[version] features_always_bump_minor = false`
- **THEN** declarations are refused, naming `features_always_bump_minor = false` and the claim (the case `a-feature-bumping-the-patch-version.toml`)

#### Scenario: The family's bump named

- **WHEN** the file at the revision gives `[version] features_always_bump_minor = true` and `breaking_always_bump_major = false`, as timber's own `.config/timber.toml` does
- **THEN** declarations read, under the rule its prefix, initial version and prerelease give ("the_one_component_is_read_from_the_top_level_under_its_rule" and "timbers_own_policy_reads")

### Requirement: `[workflow] action` names timber's action's commit while timber's release is stuck

The profile SHALL answer `[workflow] action`, at a revision and in the
workflow's policy: the commit of
`boomdrivedev/timber-action`, by its full 40-hex hash, that `timber.yml`
names in place of `v1`; none where the file names no `[workflow]`
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).
A `[workflow]` outside that form SHALL answer unreadable, naming the
file, the revision or the checkout, and `[workflow]`.

#### Scenario: A fix build's commit

- **WHEN** the file holds `[workflow]` with `action = "ac1f56638787cfcb935fb41984584ae95ca201f5"`
- **THEN** the profile answers the commit `ac1f56638787cfcb935fb41984584ae95ca201f5`

#### Scenario: No workflow table

- **WHEN** the file names no `[workflow]`
- **THEN** the profile answers none

#### Scenario: A short hash

- **WHEN** the file holds `[workflow]` with `action = "ac1f566"`
- **THEN** the answer is unreadable, naming the file, the revision or the checkout, `[workflow]` and `ac1f566`

#### Scenario: A key besides action

- **WHEN** the file holds `[workflow]` with `action` and `release = "v1"`
- **THEN** the answer is unreadable, naming `[workflow]` and `release`

### Requirement: A channel requires a check of a version by its name

A `require` entry of kind `check` SHALL name the check by its task, its
project and its name, as a verdict's check does, and the signers that count for it. One naming no `check` SHALL be
unreadable naming the table, the kind and `check`, and one naming
`suite`, `installation` or `soak_time` SHALL be unreadable naming the
table, the kind and that key.

#### Scenario: stable's two checks

- **WHEN** `[channels.stable]` requires `{ kind = "check", check = "cli:test-tools", signers = ["forge"] }` and then the same of `cli:test-e2e`
- **THEN** the policy for `stable` answers two required checks, `cli:test-tools` and `cli:test-e2e`, in that order, each counted from `forge`

#### Scenario: An entry naming no check

- **WHEN** `[channels.stable]` requires `{ kind = "check", signers = ["forge"] }`
- **THEN** the policy file is unreadable naming `[channels.stable]`, the kind `check` and the key `check`

#### Scenario: A check naming an installation

- **WHEN** `[channels.stable]` requires a `check` entry that names `installation = "staging"`
- **THEN** the policy file is unreadable naming `[channels.stable]`, the kind `check` and `installation`

### Requirement: A required check names a task and never a tag

A `require` entry of kind `check` whose `check` starts with `#` SHALL be
unreadable naming the table and the name, and saying that a check is
named by its task, since a signed result names tasks and never a tag
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version`).

#### Scenario: A check naming a tag

- **WHEN** `[channels.stable]` requires `{ kind = "check", check = "#check-tools", signers = ["forge"] }`
- **THEN** the policy file is unreadable naming `[channels.stable]` and `#check-tools`, and says that a check is named by its task

### Requirement: A required check is answered as asked of the version once

The profile SHALL answer each required check as asked of the version once
and of no artifact, read from its kind alone. The file SHALL gain no key
for it.

#### Scenario: A check beside a rebuild

- **WHEN** `[channels.stable]` requires the check `cli:test-tools` from `forge` and then a rebuild from `box`
- **THEN** the policy for `stable` answers the check asked of the version once and the rebuild asked of built artifacts alone, in that order

### Requirement: A check is required by a channel alone

An entry of kind `check` SHALL be read in a channel's table and in the
`require` of an installation that makes a channel. In `[acceptance]`,
`[layout]` or `[upstream]` it SHALL be unreadable naming the table and
the kind, since each of those is judged of a version's files.

#### Scenario: Acceptance requiring a check

- **WHEN** `[acceptance]` requires a `check` entry of `cli:test-tools` from `forge`
- **THEN** the policy file is unreadable naming `[acceptance]` and the kind `check`

#### Scenario: A canary's check

- **WHEN** the installation `eu` comes after `us` and its `require` holds a `check` entry of `cli:test-e2e` from `forge`
- **THEN** the policy for the channel `eu` requires that check

### Requirement: A channel that takes each publish requires no check

A `check` entry in the table in force of an auto channel bound to no
other SHALL be unreadable naming the table and the check, since that
channel takes each publish at once, before a check of the version runs. A
manual channel, or one bound to another, MAY require one.

#### Scenario: beta requiring a check

- **WHEN** `[channels.beta]`, auto and bound to no other, requires the check `cli:test-tools`
- **THEN** the policy file is unreadable naming `[channels.beta]` and `cli:test-tools`

### Requirement: No signer is named for the kind check

A signer whose `kinds` hold `check` SHALL be unreadable naming the
signer's table and the kind: a signer makes a verdict, and `check` is
what a channel requires. The signers of a required check SHALL be read as
those of a verdict are, each counted by its own `kinds` and `checks`.

#### Scenario: A signer of the kind check

- **WHEN** `[signers.forge]` holds `kinds = ["check"]`
- **THEN** the policy file is unreadable naming `[signers.forge]` and `check`

#### Scenario: A signer that may claim the verdict

- **WHEN** `[signers.forge]` holds `kinds = ["verdict"]` and `checks = ["cli:test-tools"]`, and `stable` requires the check `cli:test-tools` from `forge`
- **THEN** the policy for `stable` names `forge` for it, who may claim a verdict of `cli:test-tools`

### Requirement: `[secrets]` names where a repository's keys are and what opens them

The profile SHALL answer `[secrets]` at the revision asked: `store`, an
address `<scheme>://<rest>` that SecretSpec reads and writes, as written,
and `sign_in`, the names that SecretSpec gives to what opens it, in their
order. It SHALL answer none where the file holds no `[secrets]`, and SHALL
know no scheme and no name of a provider's
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: A store and its sign-in

- **WHEN** the file holds `[secrets]` with `store = "onepassword+token://acme-{installation}"` and `sign_in = ["service_account_token"]`
- **THEN** the profile answers that address, `{installation}` in it, and the one name `service_account_token`

#### Scenario: A provider with a session of its own

- **WHEN** the file holds `store = "awssm://eu-west-1"` and `sign_in = []`
- **THEN** the profile answers that address and no name

#### Scenario: No table

- **WHEN** the file holds no `[secrets]`
- **THEN** the profile answers none

### Requirement: A `[secrets]` outside its form is unreadable

A `[secrets]` SHALL hold `store` and `sign_in`, and any other key is an
unknown key. A `store`
that is no `<scheme>://<rest>`, or holds a `{` or `}` outside
`{installation}`, SHALL be unreadable, as SHALL a name in `sign_in` that is
not ASCII letters, digits and `_` beginning with a letter, or that another
equals ignoring case. The answer SHALL name the file, the revision,
`[secrets]` and the key.

#### Scenario: A key besides the two

- **WHEN** the file's `[secrets]` holds `store`, `sign_in` and `token`
- **THEN** the answer is unreadable naming `[secrets]` and `token`, says that the table holds `store` and `sign_in`, and holds no value of the table

#### Scenario: No sign_in

- **WHEN** the file's `[secrets]` holds `store` alone
- **THEN** the answer is unreadable naming `sign_in`, and says that a provider with a session of its own takes `sign_in = []`

#### Scenario: Another word in braces

- **WHEN** `store` is `"vault://kv/{component}"`
- **THEN** the answer is unreadable naming `store` and `{installation}`

#### Scenario: Two names that differ by case

- **WHEN** `sign_in` is `["token", "TOKEN"]`
- **THEN** the answer is unreadable naming `sign_in`, since one secret would hold both

### Requirement: A store that holds a password is unreadable, and is not repeated

A `store` whose address holds a password, as `<user>:<password>@` before
its host does, SHALL be unreadable naming the file and `store`, with no
part of the address in the answer (`no-credential-in-the-repository`,
`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A password in the address

- **WHEN** `store` is `"vault://ci:s3cret@vault.acme.dev/kv"`
- **THEN** the answer is unreadable naming `store`, says that an address holds no password, and does not hold `s3cret`

#### Scenario: An account in the address

- **WHEN** `store` is `"onepassword://work@Production"`
- **THEN** the profile answers it as written

### Requirement: An installation's place is the store filled with its joined name

The address of an installation's place SHALL be `store` with each
`{installation}` replaced by the installation's joined name,
`<component>-<installation>`, whose component is `repository` where the
repository declares none. Where `store` holds no `{installation}`, every
installation's place SHALL be the one address.

#### Scenario: A place of its own

- **WHEN** `store` is `"onepassword+token://acme-{installation}"`, and `site` declares `production`
- **THEN** the address of its place is `onepassword+token://acme-site-production`

#### Scenario: No component declared

- **WHEN** the repository declares no component, and its installation is `live`
- **THEN** the address of its place is `onepassword+token://acme-repository-live`

#### Scenario: One place for all

- **WHEN** `store` is `"awssm://eu-west-1"`
- **THEN** every installation's place is `awssm://eu-west-1`

### Requirement: policy_landing is no kind a signer claims or a require names

`policy_landing` in a `[signers.<name>]` table's `kinds`, or as the `kind`
of an entry of any `require`, SHALL make the file unreadable, naming the
file, the revision and the table. The words SHALL say that the
repository's timber workflow alone signs the record of a policy's landing
(`a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it`).

#### Scenario: policy_landing among a signer's kinds

- **WHEN** `[signers.main]` names `kinds = ["provenance", "policy_landing"]`
- **THEN** the answer is unreadable, naming the file, the revision and `[signers.main]`, and saying that the repository's timber workflow alone signs the record of a policy's landing

#### Scenario: policy_landing a channel requires

- **WHEN** `[channels.stable]` writes `require = [{ kind = "policy_landing", signers = ["main"] }]`
- **THEN** the answer is unreadable naming `[channels.stable]`, in the same words

### Requirement: The workflow's policy is read from the working tree

Asked what the policy declares for timber's workflow, the profile SHALL
read `.config/timber.toml`, and each root file it names, from the
checkout's working tree, committed or not. From that one read it SHALL
answer the channel patterns, the installations, the commit of
timber's action and `[secrets]`. It SHALL give no other answer of the seam from a
working tree
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A file not committed

- **WHEN** a repository with no commit holds a policy file declaring `[channels."alpha/*"]` with `branches = "bolt/*"`, and the workflow's policy is asked
- **THEN** the answer names the pattern `alpha/*` with `bolt/*`

#### Scenario: No file in the working tree

- **WHEN** the working tree holds no `.config/timber.toml`, and the workflow's policy is asked
- **THEN** the answer names no pattern, no installation, no commit and no store, and is not absent

### Requirement: A working tree's policy that cannot be read is unreadable

Where the working tree's policy file, a root file it names, its
channels, its installations, its declarations, its `[workflow]` or its
`[secrets]` cannot be read, the workflow's policy SHALL be the answer that the same file
gets at a revision, naming the file and the checkout in place of the
revision.

#### Scenario: A malformed file in the checkout

- **WHEN** the working tree's policy file is not well formed, and the workflow's policy is asked
- **THEN** the answer is unreadable naming `.config/timber.toml` and the checkout, with the parser's words verbatim

#### Scenario: A root file the checkout lacks

- **WHEN** `[roots.acme]` names `.config/timber/roots/acme.json`, and the working tree holds no such file
- **THEN** the answer is unreadable naming the policy file, the checkout, `[roots.acme]` and the path

### Requirement: A report signer may name the installations its reports count for

A `[signers.<name>]` table whose `kinds` hold `report` MAY name
`installations`, a list of installations the file declares, each written
`<name>` where the file declares no component and `<component>.<name>`
where it declares components
(`a-report-signer-that-names-installations-counts-only-for-them`). The
list SHALL narrow the signer's reports alone, and its other kinds SHALL
keep their reach. A signer with no list SHALL count for every
installation.

#### Scenario: The staging job

- **WHEN** the file declares the component `control-plane` with the installations `staging` and `production`, and `[signers.timber]` names a workflow, `kinds = ["provenance", "promotion", "report"]` and `installations = ["control-plane.staging"]`
- **THEN** `timber` may claim a report of `staging` and none of `production`, and may claim a provenance and a promotion as with no list

#### Scenario: A list on each form of signer

- **WHEN** four signers, listed by an SSH key, a workflow identity, a KMS key and a member's passkey, each name `kinds = ["report"]` and `installations = ["srv"]`, and the file declares `[installations.srv]` and no component
- **THEN** each is answered with its verifier as written and `srv` as the one installation its reports count for

#### Scenario: A signer with no list

- **WHEN** `[signers.deployer]` names `kinds = ["report"]` and no `installations`
- **THEN** `deployer` may claim a report of every installation the file declares, and the policy is answered with no list

### Requirement: A signer's list of installations out of form is unreadable

The policy file SHALL be unreadable in every answer, naming the file,
the revision, the signer's table and `installations`, where a signer's
`installations` is no list of text, is empty, is on a signer whose
`kinds` lack `report`, or holds an entry that names no installation the
file declares, naming that entry too (58).

#### Scenario: An installation the policy does not declare

- **WHEN** `[signers.mac]` names `kinds = ["report"]` and `installations = ["prod"]`, and the file declares `[installations.production]` alone
- **THEN** the policy for acceptance, the channels and the installations are each unreadable, naming `[signers.mac]`, `installations` and `prod`

#### Scenario: An entry without its component

- **WHEN** the file declares the component `control-plane` with the installation `staging`, and a signer names `installations = ["staging"]`
- **THEN** the file is unreadable naming `staging`, and saying an entry is written `<component>.<name>`

#### Scenario: An empty list

- **WHEN** `[signers.mac]` names `kinds = ["report"]` and `installations = []`
- **THEN** the file is unreadable naming `[signers.mac]` and `installations`

#### Scenario: A list on a signer that may not report

- **WHEN** `[signers.ci]` names `kinds = ["provenance"]` and `installations = ["srv"]`
- **THEN** the file is unreadable naming `[signers.ci]` and `installations`, and saying the list narrows reports alone

### Requirement: A soak names only signers that count for its installation

Where a soak in a `require` names a signer whose `installations` lack the
soak's installation, the channel's policy SHALL be unreadable naming the
table, the signer and the installation
(`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`).

#### Scenario: A soak of staging by production's signer

- **WHEN** `[signers.mac]` names `kinds = ["report"]` and `installations = ["production"]`, and `[channels.stable]` requires `{ kind = "report", installation = "staging", soak_time = "48h", signers = ["mac"] }`
- **THEN** the policy for `stable` is unreadable naming `[channels.stable]`, `mac` and `staging`

#### Scenario: A soak of staging by staging's signer

- **WHEN** `[signers.job]` names `kinds = ["report"]` and `installations = ["staging"]`, and `[channels.stable]` requires `{ kind = "report", installation = "staging", soak_time = "48h", signers = ["job"] }`
- **THEN** the policy for `stable` requires a soak of `staging` for `48h` by `job`

### Requirement: The profile answers the signers the file names

The profile SHALL answer the signers of `[signers]` at a revision, in the
file's order, each as the claims that name it carry it, and none where
the revision holds no file. A file that cannot be read SHALL answer
unreadable naming the file and the revision, with the parser's words.

#### Scenario: Signers in the file's order

- **WHEN** the file names `[signers.main]` and then `[signers.laptop]`, and a channel's claim names `laptop`
- **THEN** the profile answers `main` and then `laptop`, and `laptop` is the entry that the channel's claim carries

#### Scenario: No layout table that reads

- **WHEN** the file's `[layout]` cannot be read, and its `[signers]` can
- **THEN** the profile answers the signers

#### Scenario: A file that cannot be read

- **WHEN** the file at the revision is not well formed
- **THEN** the answer is unreadable naming the file and the revision

### Requirement: A key that timber does not know makes the policy in force unreadable

Where the file holds a key or a table that timber does not know, every
answer of the policy in force, and of the checkout for timber's workflow,
SHALL be unreadable, naming the file, where it was read, the table and the
key. One answer SHALL name every such key, in the file's tables by name
(`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

#### Scenario: A misspelled key in a channel

- **WHEN** `[channels.stable]` names `aprovers = ["@release"]`
- **THEN** the policy for `stable` is unreadable, naming `[channels.stable]`, `aprovers` and `approvers`, and so are acceptance, the installations and the declarations

#### Scenario: Two keys in two tables

- **WHEN** `[version]` names `prefx` and `[cache]` names `expire_aftr`
- **THEN** one answer names both keys, each with its table and its closest key

#### Scenario: A table that is misspelled

- **WHEN** the file holds `[chanels.stable]`
- **THEN** the answer names `[chanels]` and `[channels]` to write in its place

### Requirement: Every table of the file is held to the keys it knows

The profile SHALL hold these tables to the keys that timber reads there: the
top level, each signer's, each root's, `[acceptance]`, `[layout]`,
`[upstream]`, each `require` entry, `[cache]`, each channel's, each
installation's, its `runs` and `agents`, each `[[component]]`, its `withdrawn`
entries, each projection's, `[version]`, `[build]`, each build output's, each
adapter definition's, `[workflow]` and `[secrets]`. An integration's and a
release's are held as `integrations` says.

#### Scenario: A misspelled key in each table

- **WHEN** each of these tables in turn holds one key that is a known key of it with one letter left out
- **THEN** each answer names that table, that key and the known key

#### Scenario: A signer's verifier misspelled

- **WHEN** `[signers.main]` names `wrokflow` and `kinds`
- **THEN** the answer names `[signers.main]`, `wrokflow` and `workflow`

#### Scenario: A key in an adapter's definition

- **WHEN** `[adapters.fly]` holds `setings`, and no installation names `fly`
- **THEN** the answer names `[adapters.fly]`, `setings` and `settings`

#### Scenario: A key of what runs a release

- **WHEN** `[integrations.github.releases.cli]` names `runs = { cii = "github-actions" }`
- **THEN** the answer names that table's `runs`, `cii` and `ci`

### Requirement: A name that the writer chooses is never an unknown key

A name that the writer chooses SHALL NOT be judged: a channel's, an
installation's, an integration's, a component's, a signer's, a root's, an output's, an
adapter's, and in an adapter's definition a setting's, a variable's and a
program's. What an installation writes under `target.<adapter>`, and
each setting of a release's or an integration's table, SHALL be left to the
adapter that reads it.

#### Scenario: A channel of the writer's own

- **WHEN** the file holds `[channels.stabel]` with `policy = "manual"`
- **THEN** the channels answer lists `stabel`, and nothing is refused

#### Scenario: A setting that the adapter refuses

- **WHEN** an installation's `target.nix_cache` holds a setting that the adapter does not read
- **THEN** the policy is answered, and the adapter's reading refuses the setting

### Requirement: The refusal of an unknown key says what to write

The words SHALL name the closest key of the same table where one is close.
Where none is, they SHALL name every key that the table holds. A key that
timber reads only to refuse SHALL never be named as one to write.

#### Scenario: A close key

- **WHEN** `[channels.stable]` names `aprovers`
- **THEN** the words are `[channels.stable] names aprovers, which timber does not know: write approvers in its place`

#### Scenario: No close key

- **WHEN** `[cache]` names `colour`
- **THEN** the words name `[cache]` and `colour`, and say that the table holds `expire_after`

#### Scenario: A key close to one read only to refuse it

- **WHEN** `[channels.stable]` names `heldd`
- **THEN** the words list the channel's keys, and `held` is not among them

### Requirement: The refusal of a key's former name says the line to write

`bound_to` is the former name of a channel's `promotes_from`, and `keep_days`
that of `expire_after` in `[cache]`. The refusal of each SHALL name the new key and say
the line to write, with the file's value in the new key's form. Where that
value gives no line, the words SHALL say what the new key takes, and where the
table holds the new key too, to remove the old one. No value SHALL be read
under the new key.

#### Scenario: A channel's former key

- **WHEN** `[channels.stable]` names `bound_to = "beta"`
- **THEN** the words are `[channels.stable] names bound_to, which is promotes_from now: write promotes_from = "beta" in its place`

#### Scenario: The cache's former key

- **WHEN** `[cache]` names `keep_days = 14`
- **THEN** the words are `[cache] names keep_days, which is expire_after now: write expire_after = "14d" in its place`

#### Scenario: A former key beside the new one

- **WHEN** `[channels.stable]` names `bound_to = "beta"` and `promotes_from = "beta"`
- **THEN** the words say to remove `bound_to`, since the table names `promotes_from` too

#### Scenario: A former key whose value says nothing to write

- **WHEN** `[cache]` names `keep_days = -1`
- **THEN** the words say to write `expire_after`, a whole number and one unit

### Requirement: A setting that timber does not read yet says so

`approvals` in a channel's, an installation's, a release's or an `agents`
table SHALL be refused as an unknown key, in words that say that this timber
does not know the setting yet, and to remove it until the timber that runs
reads it. No closest key SHALL be named for it.

#### Scenario: Integrations

- **WHEN** `[integrations.github.releases.cli]` names `approvals = 2`
- **THEN** the answer names `[integrations.github.releases.cli]` and `approvals`, and says that this timber does not know it yet

#### Scenario: A number of approvals

- **WHEN** `[channels.stable]` names `approvals = 2`
- **THEN** the answer names `[channels.stable]` and `approvals`, says that this timber does not know it yet, and does not name `approvers`

### Requirement: A key read only to refuse it keeps its own words

A key or a table that timber reads only to refuse SHALL be refused in the
words of its own requirement, never as an unknown key, at a revision in
force and at an older one alike.

#### Scenario: Acceptance bound to a channel

- **WHEN** `[acceptance]` names `promotes_from = "beta"`
- **THEN** the answer says that only a channel is bound to another, and does not say that timber does not know `promotes_from`

#### Scenario: A component's table that the file does not declare

- **WHEN** the file declares `web`, and holds `[channels.lib.stable]`
- **THEN** the answer says that the file does not declare the component `lib`

### Requirement: An older revision's policy reads without its unknown keys

Asked for the policy of an older revision, the profile SHALL leave each
unknown key out and answer from the rest of the file, as though the key
were not written. An unknown key that stands where a signer's only verifier
stands SHALL be read as that verifier. The profile SHALL answer, for that
revision, each unknown key, with its table and the closest key where one is
close.

#### Scenario: A misspelled key at an older revision

- **WHEN** the policy of an older revision is asked, whose `[channels.stable]` names `aprovers` and `policy = "manual"`
- **THEN** the policy for `stable` is answered manual, with no approvers named, and the keys left out are `aprovers` of `[channels.stable]`, with `approvers` as the closest

#### Scenario: A misspelled verifier at an older revision

- **WHEN** the policy of an older revision is asked, whose `[signers.main]` names `wrokflow` and `kinds`
- **THEN** its signers list `main`, verified by the text of `wrokflow`, and the keys answered are `wrokflow` of `[signers.main]`, with `workflow` as the closest

#### Scenario: A file that is not well formed

- **WHEN** the policy of an older revision is asked, whose file does not parse
- **THEN** the answer is unreadable in the parser's words

### Requirement: An unknown key does not move the repository's first policy

The profile SHALL read each revision for the repository's first policy as
an older one, so an unknown key in a file SHALL NOT keep that file from
letting a member claim a promotion
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

#### Scenario: The first policy holds an unknown key

- **WHEN** the first revision that lists a member also holds an unknown key, and a later revision removes that key
- **THEN** the first policy is that first revision

### Requirement: A channel names the times that its checks are asked for

A channel's table in force MAY name `check_schedule`, the times that the
checks it requires are asked for, in five-field cron, and `timezone`, the
IANA name of the time zone that the times are in, which SHALL be UTC where
it names none. A line under a channel that an installation makes MAY name
both
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version`).

#### Scenario: Each night in New York

- **WHEN** `[channels.live]` names `promotes_from = "beta"`, `check_schedule = "0 2 * * *"` and `timezone = "America/New_York"`, and requires `shop:load-test`
- **THEN** the file is read, and `live` is listed bound to `beta`

#### Scenario: A given channel

- **WHEN** `[channels.stable]` names `check_schedule = "0 2 * * *"` alone
- **THEN** the file is read, since the given `stable` is bound to `beta`

#### Scenario: A line under a made channel

- **WHEN** the installation `eu` names `after = ["us"]`, and `[channels.eu]` names `check_schedule = "0 2 * * *"`
- **THEN** the file is read, and `eu` moves as its installation's words say

### Requirement: Times or a zone outside their form are unreadable

A `check_schedule` that is no five-field cron and a `timezone` that names
no time zone SHALL each make the channels unreadable, naming the table,
the key, what was written and why. A zone SHALL be judged by the time zone
names that timber itself holds, so each host, CI job and page answers one
file alike.

#### Scenario: Words in place of times

- **WHEN** `[channels.live]` names `check_schedule = "every night"`
- **THEN** the channels are unreadable naming `[channels.live]`, `check_schedule` and `every night`, and saying that a schedule is five fields

#### Scenario: An hour that no day has

- **WHEN** `[channels.live]` names `check_schedule = "0 25 * * *"`
- **THEN** the channels are unreadable naming `check_schedule`, the hour and `25`

#### Scenario: A nickname

- **WHEN** `[channels.live]` names `check_schedule = "@daily"`
- **THEN** the channels are unreadable naming `check_schedule` and `@daily`

#### Scenario: No such zone

- **WHEN** `[channels.live]` names `timezone = "New York"`
- **THEN** the channels are unreadable naming `[channels.live]`, `timezone` and `New York`

### Requirement: A schedule is refused on a channel that promotes from no other

A `check_schedule` in the table in force of a channel bound to no other
SHALL make the channels unreadable, naming the table and the key and
saying that the channel promotes from no other, whether the channel is
auto or manual.

#### Scenario: An auto channel bound to none

- **WHEN** `[channels.edge]` names `policy = "auto"` and `check_schedule = "0 2 * * *"`, and no `promotes_from`
- **THEN** the channels are unreadable naming `[channels.edge]` and `check_schedule`, and saying that `edge` promotes from no other channel

#### Scenario: A manual channel bound to none

- **WHEN** `[channels.edge]` names `policy = "manual"` and `check_schedule = "0 2 * * *"`, and no `promotes_from`
- **THEN** the channels are unreadable naming `[channels.edge]` and `check_schedule`

### Requirement: A schedule changes nothing of how a channel moves

`check_schedule` and `timezone` SHALL change no answer of how a channel
moves or of what it requires, and timber SHALL start nothing by them.

#### Scenario: With the keys and without

- **WHEN** one file names both keys on `live` and another is the same without them
- **THEN** the channels and the policy for `live` are answered the same for both

### Requirement: A root may pin a trust domain by its first entry

A `[roots.<name>]` table MAY pin a trust domain by `domain`, the
domain's digest, `sha256:` and the lowercase hex of its first entry's
leaf. The profile SHALL read it at the revision it reads the policy
file at, never from a checkout, and the policy SHALL answer it among
the domains it pins
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A local domain pinned

- **WHEN** the file at a revision holds `[roots.local]` with `domain = "sha256:9be0…"`, 64 hexadecimal digits in all
- **THEN** the policy at that revision pins the domain `sha256:9be0…` under the root `local`

#### Scenario: A pin changed in the checkout alone

- **WHEN** the checkout's `.config/timber.toml` pins another digest under `[roots.local]` than the landed revision does
- **THEN** the policy pins the landed revision's digest

### Requirement: A signer names every machine of a pinned domain

A `[signers.<name>]` table MAY name `machines`, the name of a `[roots]`
table that pins a trust domain, in place of a key. The profile SHALL
answer that signer as every machine principal of the domain the root
pins, with the root's name and the domain's digest, read at the
revision it reads the policy file at
(`a-policy-signer-names-every-machine-of-its-domain-for-reports`).

#### Scenario: Every machine of the local domain

- **WHEN** the file holds `[roots.local]` with `domain = "sha256:9be0…"`, and `[signers.machines]` with `machines = "local"` and `kinds = ["report"]`
- **THEN** the policy for a layout carries the signer `machines`, naming every machine of the domain `sha256:9be0…` under the root `local`, who may claim a report and nothing else

#### Scenario: A pin changed in the checkout alone

- **WHEN** the checkout's `.config/timber.toml` pins another digest under `[roots.local]` than the landed revision does, and `[signers.machines]` names `machines = "local"`
- **THEN** the signer `machines` names the machines of the landed revision's domain

### Requirement: A signer of every machine names a root that pins a domain

A `machines` value that names no `[roots]` table, or a root whose table
names a `trusted_root` file, SHALL make the policy unreadable naming the
file, the revision, the signer's table and the root, saying that a
signer of every machine is named under a root that pins a trust domain
(58).

#### Scenario: A root no table names

- **WHEN** `[signers.machines]` names `machines = "other"`, and the file holds no `[roots.other]`
- **THEN** the policy is unreadable naming `[signers.machines]` and `other`

#### Scenario: A root of a trusted root's file

- **WHEN** `[signers.machines]` names `machines = "acme"`, and `[roots.acme]` names `trusted_root = ".config/timber/roots/acme.json"`
- **THEN** the policy is unreadable naming `[signers.machines]` and `acme`, saying the root pins no trust domain

### Requirement: A signer of every machine claims a report alone

A `[signers.<name>]` table that names `machines` SHALL let its signer
claim a report and no other kind, since a machine's key signs only for
its machine. A `kinds` that holds any kind but `report`, or a `checks`,
SHALL make the policy unreadable naming the table and the kind or the
key (`only-an-owner-adds-or-revokes-a-machines-key`).

#### Scenario: A promotion given to every machine

- **WHEN** `[signers.machines]` names `machines = "local"` and `kinds = ["report", "promotion"]`
- **THEN** the policy is unreadable naming `[signers.machines]` and `promotion`, saying a signer of every machine claims a report alone

#### Scenario: A check given to every machine

- **WHEN** `[signers.machines]` names `machines = "local"`, `kinds = ["report"]` and `checks = ["cli:test"]`
- **THEN** the policy is unreadable naming `[signers.machines]` and `checks`

### Requirement: No require names a signer of every machine

A `require` entry, of `[acceptance]`, `[layout]` or a channel's table,
whose `signers` name a signer of every machine SHALL make the policy
unreadable naming the table and the signer, since that signer claims a
report alone and no `require` names a report (C.10).

#### Scenario: Every machine asked for provenance

- **WHEN** `[signers.machines]` names `machines = "local"` and `kinds = ["report"]`, and `[acceptance]` writes `require = [{ kind = "provenance", signers = ["machines"] }]`
- **THEN** the policy is unreadable naming `[acceptance]` and `machines`

### Requirement: A person is listed by their principal's id under a pinned domain

A `[signers.<name>]` table MAY list a person by `key`, the id of their
principal, `sha256:` and 64 lowercase hexadecimal digits, then `@`, then
the name of a `[roots]` table that pins a trust domain. The profile SHALL
hand that signer with the root's name and the domain it pins
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A person listed

- **WHEN** `[signers.chuck]` names `key = "sha256:7c2f…@acme"` and `kinds = ["promotion"]`, and `[roots.acme]` names `domain = "sha256:4c1f…"`
- **THEN** the policy names a signer `chuck`, the principal `sha256:7c2f…` of the domain `sha256:4c1f…` under the root `acme`, who may claim a promotion

### Requirement: A person's listing outside its form is unreadable

A `key` with no `@`, whose id is of no digest's form, or that names a
root that no `[roots]` table holds or one that pins no trust domain, SHALL
make the policy unreadable, naming the file, the revision, the signer's
table and what is wrong with it (58).

#### Scenario: A root no table names

- **WHEN** `[signers.chuck]` names `key = "sha256:7c2f…@other"`, and the file holds no `[roots.other]`
- **THEN** the policy is unreadable naming `[signers.chuck]` and `other`

#### Scenario: A root of a trusted root's file

- **WHEN** `[signers.chuck]` names `key = "sha256:7c2f…@acme"`, and `[roots.acme]` names a `trusted_root` file
- **THEN** the policy is unreadable naming `[signers.chuck]` and `acme`, saying the root pins no trust domain

#### Scenario: An id of no digest's form

- **WHEN** `[signers.chuck]` names `key = "mbr_7Q2@acme"`
- **THEN** the policy is unreadable naming `[signers.chuck]`, saying a person is listed by their principal's id

### Requirement: What the refusal of a length of time says to write is taken

Each value that the refusal of a `soak_time` or of an `access` tells a
person to write SHALL be one that the same key takes
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: Each value told

- **WHEN** a `soak_time` or an `access` is refused, and each value that the refusal gives to write is written in its place
- **THEN** each reads
