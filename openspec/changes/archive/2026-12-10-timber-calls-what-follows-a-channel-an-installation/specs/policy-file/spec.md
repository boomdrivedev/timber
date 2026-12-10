## RENAMED Requirements

- FROM: `### Requirement: A channel an after makes lists its environments`
- TO: `### Requirement: A channel an after makes lists its installations`

- FROM: `### Requirement: The policy for an after channel requires a report of each environment`
- TO: `### Requirement: The policy for an after channel requires a report of each installation`

- FROM: `### Requirement: An environment's target is one adapter's table, carried as written`
- TO: `### Requirement: An installation's target is one adapter's table, carried as written`

- FROM: `### Requirement: An environment's `runs` names one of three bindings`
- TO: `### Requirement: An installation's `runs` names one of three bindings`

- FROM: `### Requirement: An environment that writes no `runs` names nothing that runs its apply`
- TO: `### Requirement: An installation that writes no `runs` names nothing that runs its apply`

## MODIFIED Requirements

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

### Requirement: A channel is bound within its component

A `bound_to` SHALL name a channel of the same component that the table
in force lists, given, switched on, declared by hand or made by an
installation; one that names a channel of no
such kind SHALL be unreadable naming the table and the channel it names
(37, 125). A channel's component and how it moves SHALL be read the same way
whether the channels are listed or one channel's policy is asked, so
the two never disagree (83).

#### Scenario: A binding across components

- **WHEN** `[channels.lib.next]` names `bound_to = "edge"`, and only `[channels.web.edge]` declares an `edge`
- **THEN** the channels are unreadable, naming `[channels.lib.next]` and `edge`, and so is the policy for `next` of `lib`

#### Scenario: A binding to a channel not declared

- **WHEN** `[channels.next]` names `bound_to = "edge"` and neither the file nor the fragment declares an `edge` and no installation makes one
- **THEN** the channels are unreadable, naming `[channels.next]` and `edge`

#### Scenario: A binding to a given channel

- **WHEN** `[channels.next]` names `bound_to = "beta"` and the file writes no line under `beta`
- **THEN** `next` is bound to the given `beta`

### Requirement: The profile lists the channels the file declares

The profile SHALL answer channels with every channel the table in force
lists, the givens of every component among them, and each channel an
installation's words make, once each, ordered by name and then
component, each with its component and how it moves (131, C.10). Where
the revision holds no policy file the answer SHALL be the givens the
fragment declares, of the one component.

#### Scenario: Two components' channels

- **WHEN** the file declares `lib` and `web`, `[channels.lib.next]` bound to `beta`, and `[channels.web.edge]` with `on_each_publish = true`
- **THEN** the channels answer `beta` of `lib` and of `web` on each publish, `edge` of `web` on each publish, `next` of `lib` bound to `beta`, and `stable` of each bound to its `beta`, in that order

#### Scenario: No channel declared

- **WHEN** the file at the revision holds `[acceptance]` and no `[channels]` or `[installations]`, or the revision holds no policy file
- **THEN** the channels answer `beta` moving on each publish and `stable` bound to `beta`

#### Scenario: A checkout's channel is not read

- **WHEN** the working tree's policy file declares a channel the file at the revision does not
- **THEN** the channels at that revision do not list it (65, core.22)

### Requirement: approvers names who may ask

A channel's table MAY name `approvers`, a list of signers by their
names in `[signers]`, and the policy for the channel SHALL answer them
as the signers that may sign a person's move of it; for a channel a
manual installation makes, the policy SHALL answer the `approvers` the
installation's table names; where neither names `approvers`, the policy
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

### Requirement: report is a kind a signer may claim

A `[signers.<name>]` table's `kinds` SHALL take `report`, letting that
signer claim reports of any installation the file declares (116). No
signer SHALL be let claim a report by any rule of the profile's own:
a file whose `[signers]` lists no signer with `report` lets none
(C.10, 116).

#### Scenario: The deployer may report

- **WHEN** `[signers.deployer]` names `kinds = ["provenance", "report"]`
- **THEN** a policy requiring a report names `deployer` as a signer that may claim one

#### Scenario: The one host and no report

- **WHEN** `[signers.laptop]` names `kinds = ["provenance"]` alone, and no other signer is named
- **THEN** `laptop` may claim provenance alone, and no promotion and no report

### Requirement: A require names no report

A `require` entry of kind `report` SHALL make the file unreadable naming
its table. An entry has no key to name the installation a report is of,
and a report is required only of the installations an `after` names
(C.10).

#### Scenario: A report a require names

- **WHEN** `[channels.us]` writes `require = [{ kind = "report", signers = ["deployer"] }]`
- **THEN** the policy file is unreadable naming `[channels.us]` and the report

### Requirement: A channel an after makes lists its installations

The profile SHALL list a channel an installation's `after` makes as
bound to the channel the installations it names follow, coming after
those installations, in the order `after` names them (131, C.10). A
channel bound by `bound_to`, or by a manual installation, SHALL come
after none.

#### Scenario: eu after us

- **WHEN** `us` names `stable` with `policy = "manual"`, and `eu` names `stable` with `after = ["us"]`
- **THEN** the channels answer lists `eu` bound to `us` and coming after `us`, and `us` bound to `stable` and coming after none

### Requirement: The policy for an after channel requires a report of each installation

The policy for a channel an `after` makes SHALL require, after any
claim its line adds, one report of each installation it comes after, in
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

- **WHEN** `[installations.control-plane.production.target.alchemy]` names `stage = "production"` and `credentials = { CLOUDFLARE_API_TOKEN = "cf-production" }`
- **THEN** the installation's target is `alchemy`, with `stage` and `credentials` as written

### Requirement: A line under a made channel naming approvers is unreadable

A line under a made channel naming `approvers` SHALL be unreadable
naming the table, saying that who may ask for it is written on the
installation, since the made channel takes its installation's (C.10, as
ruled at boomdrivedev/blueprints 088430c).

#### Scenario: Approvers under qa's channel

- **WHEN** the manual installation `qa` names `beta`, and `[channels.qa]` names `approvers = ["ci", "desk"]`
- **THEN** the channels are unreadable naming `[channels.qa]`, saying who may ask for `qa` is written on `[installations.qa]`

### Requirement: A given or made channel's policy is its line, promoted by the file's promoters

The policy for a given channel in force, or one an installation's words
make, SHALL require the claims a line under it names, in order, then,
for one an `after` makes, its installations' reports, and nothing else;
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

- **WHEN** `[signers.ci]` and `[signers.desk]` each name kinds `promotion`, and the manual installation `prod` names `stable`
- **THEN** the policy for `prod` requires no claim and names `ci` and `desk` as its promoters

### Requirement: An `[adapters]` that is no table of tables is unreadable

An `[adapters]` that is not a table, or an `[adapters.<name>]` that is
not a table, SHALL make the channels and the installations unreadable,
naming the file, the revision and that table.

#### Scenario: A definition that is a string

- **WHEN** the file writes `[adapters]` with `fly = "flyctl deploy"`
- **THEN** the channels and the installations are unreadable naming `[adapters.fly]`

### Requirement: An installation's `runs` names one of three bindings

An installation's `runs` SHALL be a table of exactly one key, `ci`,
`kind` or `schedule`, whose value is a string of at least one
character, and the profile SHALL answer it with the installation as
written: the repository's CI service, a kind, or a scheduler
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: The repository's CI

- **WHEN** `[installations.control-plane.production]` names `channel = "stable"` and `runs = { ci = "github-actions" }`
- **THEN** the installations answer `production` of `control-plane`, applied by the CI service `github-actions`

#### Scenario: A kind

- **WHEN** `[installations.cache]` names `channel = "beta"` and `runs = { kind = "timber/apply" }`
- **THEN** the installations answer `cache`, applied by the kind `timber/apply`

#### Scenario: A scheduler

- **WHEN** `[installations.close]` names `channel = "stable"` and `runs = { schedule = "dagu" }`
- **THEN** the installations answer `close`, applied by the scheduler `dagu`

### Requirement: An installation that writes no `runs` names nothing that runs its apply

An installation whose table writes no `runs` SHALL be read as written,
and the installations answer SHALL carry it with nothing that runs its
apply, never a binding the profile chose for it.

#### Scenario: A file from before `runs`

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`, and no `runs`
- **THEN** the installations answer `site` with its target and nothing that runs its apply

### Requirement: A `runs` outside its form is unreadable

A `runs` that is no table, that names no key or two, that names a key
but `ci`, `kind` and `schedule`, or whose value is no string or is
empty, SHALL make the channels and the installations unreadable, naming
the installation's table and the key, and saying that a binding names
`ci`, `kind` or `schedule` and no workflow, token or host.

#### Scenario: A workflow inside the binding

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions", workflow = "deploy.yml" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `runs.workflow`, saying a binding names `ci`, `kind` or `schedule` and no workflow, token or host

#### Scenario: A host as the binding

- **WHEN** `[installations.site]` names `runs = { host = "deneb" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `runs.host`, saying a binding names `ci`, `kind` or `schedule` and no workflow, token or host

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

A `ci` binding SHALL name `github-actions`, the one CI service whose job
the cloud starts. Any other SHALL make the channels and the installations
unreadable, naming the installation's table and the service, and saying
that a CI service the cloud does not start is bound as a `schedule`
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: GitLab named as the CI

- **WHEN** `[installations.site]` names `runs = { ci = "gitlab" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `gitlab`, saying that a CI service the cloud does not start is bound as a `schedule`

### Requirement: A kind's and a scheduler's names are carried as written

The profile SHALL carry a `kind` binding's name and a `schedule`
binding's name as written, and SHALL judge neither but for being empty:
flume reads a kind's name when the cloud offers its launch, and nothing
starts a scheduler.

#### Scenario: A kind of another source at a version

- **WHEN** `[installations.cache]` names `runs = { kind = "acme/apply@2" }`
- **THEN** the installations answer `cache` applied by the kind `acme/apply@2`, as written

#### Scenario: A scheduler the profile does not know

- **WHEN** `[installations.box]` names `runs = { schedule = "systemd" }`
- **THEN** the installations answer `box` applied by the scheduler `systemd`, as written

## REMOVED Requirements

### Requirement: The environments' words are read

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The installations' words are read".

### Requirement: An environment's channel is named for it

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "An installation's channel is named for it".

### Requirement: The profile answers the environments the file declares

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The profile answers the installations the file declares".

### Requirement: The environments are unreadable as the channels are

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The installations are unreadable as the channels are".

### Requirement: An environment's words outside C.10 are unreadable

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "An installation's words outside C.10 are unreadable".

### Requirement: An environment is declared under its component

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "An installation is declared under its component".

### Requirement: An approver that may not claim a promotion is unreadable

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "An approver of a channel or a manual installation that may not claim a promotion is unreadable".

### Requirement: The repository defines adapters under `[adapters.<name>]`

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The repository defines the adapters its installations name under `[adapters.<name>]`".

## ADDED Requirements

### Requirement: The installations' words are read

An installation's keys SHALL be C.10's words and `runs`, and no others:
its `channel`, `policy` (`auto` or `manual`, `auto` where unwritten),
`after`, a list of installation names of the same component, `target`,
`runs`, what runs its apply (`an-apply-runs-wherever-the-operator-binds-it`),
and, where the installation is manual, `approvers`, the signers that may
say yes, read as a channel's `approvers` is (C.10, as ruled at
boomdrivedev/blueprints 088430c).

#### Scenario: An installation naming its target

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming what runs its apply

- **WHEN** `[installations.site]` names `channel = "stable"`, `target.nix_cache = { attic = "fleet:site" }` and `runs = { kind = "timber/apply" }`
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

- **WHEN** `[signers.ci]` is declared and `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["ci"]`
- **THEN** the channels answer lists `prod` bound to `stable`, and the policy for `prod` names `ci` as the one signer that may ask

#### Scenario: Approvers on an installation that moves on its own

- **WHEN** `[installations.site]` names `channel = "stable"` and `approvers = ["ci"]`, and no `policy`
- **THEN** the channels are unreadable naming `[installations.site]` and `approvers`

#### Scenario: An unknown policy word

- **WHEN** `[installations.prod]` names `policy = "sometimes"`
- **THEN** the channels are unreadable naming `[installations.prod]` and `sometimes`

### Requirement: An installation's channel is named for it

The channel a manual or after installation is given SHALL take the
installation's name, in its component, and a line under it SHALL add the
claims it names (C.10). A channel so made that shares a name with a
channel the fragment holds, held or not, or with another made channel,
or a line under it naming another binding or `on_each_publish`, SHALL
be unreadable naming the table (C.10).

#### Scenario: A manual installation named beta

- **WHEN** `[installations.beta]` names `channel = "stable"` and `policy = "manual"`
- **THEN** the channels are unreadable naming `[installations.beta]`

#### Scenario: A line that restates prod's binding

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `bound_to = "stable"` and a `require`
- **THEN** `prod` is listed bound to `stable`, and its policy requires the line's claims

#### Scenario: Approvers under a made channel

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `approvers = ["ci"]`
- **THEN** the channels are unreadable naming `[channels.prod]` and `approvers`, and saying who may ask for `prod` is written on `[installations.prod]`

#### Scenario: A manual installation named for a held given

- **WHEN** `[installations.lts]` names `channel = "stable"` and `policy = "manual"`, and the file writes no `[channels.lts]`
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

- **WHEN** `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["ci"]`
- **THEN** installations answers `prod` following the channel `prod`, waiting on `ci`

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
naming the table and the key, since no one says yes to it. Any key but
`channel`, `policy`, `after`, `target`, `runs` and `approvers` SHALL be
unreadable naming the table and the key, since a target's own settings
sit in the target's table and nowhere else (C.10).

#### Scenario: A channel the file does not give

- **WHEN** `[installations.site]` names `channel = "nightly"`, which the file neither declares, gives nor makes
- **THEN** the channels are unreadable naming `[installations.site]`

#### Scenario: A workflow named beside the installation's words

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `workflow = "deploy.yml"`
- **THEN** the channels are unreadable naming `[installations.site]` and `workflow`

### Requirement: An installation is declared under its component

An installation SHALL be declared as `[installations.<name>]` where no
component is declared and `[installations.<component>.<name>]` where
components are (C.10).

#### Scenario: An installation of one of two components

- **WHEN** the file declares `lib` and `web`, and `[installations.web.site]` names `channel = "stable"`
- **THEN** `site` is an installation of `web`, following `stable` of `web`

### Requirement: An approver of a channel or a manual installation that may not claim a promotion is unreadable

A name in `approvers`, under a channel's table or a manual
installation's, whose `[signers]` table does not let it claim
`promotion` SHALL make the channels unreadable naming the table and the
name, since that signer could sign no move of the channel
(a-channels-line-narrows-who-asks-and-never-widens-who-signs).

#### Scenario: An approver that may claim provenance alone

- **WHEN** `[signers.laptop]` names `kinds = ["provenance"]`, and `[channels.stable]` names `approvers = ["laptop"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `laptop`

#### Scenario: A manual installation's approver that may not claim a promotion

- **WHEN** `[signers.deployer]` names `kinds = ["report"]`, and the manual installation `prod` names `approvers = ["deployer"]`
- **THEN** the channels are unreadable naming `[installations.prod]` and `deployer`

### Requirement: The repository defines the adapters its installations name under `[adapters.<name>]`

The profile SHALL read `[adapters]` as a table of tables, each an
adapter's definition, and SHALL carry with an installation's target the
definition of the adapter it names, as written, where the file writes
one, and none where it does not. It SHALL read nothing within a
definition (`timber-meets-each-system-through-an-adapter`).

#### Scenario: An installation whose adapter the repository defines

- **WHEN** the file defines `[adapters.fly]` and `[installations.web.production]` names `target.fly = { app = "acme-web" }`
- **THEN** the installations answer `production` of `web` with its target `fly`, its settings, and the definition `[adapters.fly]` as written

#### Scenario: An adapter the repository does not define

- **WHEN** the file defines no `[adapters.alchemy]` and an installation names `target.alchemy`
- **THEN** the installation's target is `alchemy` with no definition carried

#### Scenario: A definition the profile does not judge

- **WHEN** the file defines `[adapters.fly]` holding `command = "flyctl deploy"`
- **THEN** the installations answer carries that definition as written, and the profile answers no refusal of it

### Requirement: The table of before is refused naming the installations' table

A file that declares an installation under the table of before SHALL
make the channels, the installations and the policy for any channel
unreadable, naming the file, the revision, the table as written and
`[installations]` as the form to use, as a channel's table of a form
timber no longer reads is
(`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`).

#### Scenario: An installation declared under the table of before

- **WHEN** the file holds `[environments.site]` naming `channel = "stable"` <!-- boom: allow environment -->
- **THEN** the channels and the installations are unreadable, naming `[environments.site]` and `[installations.site]` as the form to use, and so is the policy for any channel <!-- boom: allow environment -->

#### Scenario: One declared under its component in the table of before

- **WHEN** the file declares `lib` and holds `[environments.lib.site]` <!-- boom: allow environment -->
- **THEN** the channels are unreadable, naming `[environments.lib.site]` and `[installations.lib.site]` as the form to use <!-- boom: allow environment -->
