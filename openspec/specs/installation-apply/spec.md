# installation-apply Specification

## Purpose
`timber apply` of one installation: found at the governed branch's landed
head, its target reached by the binding it names, the head of its
channel's chain judged under the channel's policy and handed to the
target as the verified version, nothing applied that the installation
already runs, an answer naming what was applied and what the target
reports, and no name moved and no store made (40, 42, 88 to 90).

## Requirements

### Requirement: Apply finds the installation at the landed head

The core's apply SHALL take as the landed head the governed branch's newest
landing, as the landing answers it from its source, also where the checkout's
own branch is behind it. It SHALL read the component it is asked for there
(65, 77, 123), and SHALL find the installation of that name in that component
among the installations the policy answers at that revision (136, rule
core.22).

#### Scenario: An installation the policy does not declare

- **WHEN** apply is asked for `cache` of `web`, and the policy at the landed head declares no installation `cache` in `web`
- **THEN** the answer is absent naming `cache` and `web`, and no target is asked anything

#### Scenario: A merge by another clone

- **WHEN** another clone landed a revision that declares `preview` and published it, and apply of `preview` runs in a clone whose own `main` is at the landing before
- **THEN** the policy is read at the newer landing, and the version that `preview`'s channel names is applied

### Requirement: Apply for a branch puts out that branch's own preview alone

Where apply is asked for another branch than the default one, it SHALL go on only
for the branch's preview, where the default branch's policy places it
(`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`). Any other
installation of that policy SHALL be refused before a key is read or a target is
asked, naming the channel that it follows, and one that it lacks SHALL be absent.

#### Scenario: An installation that follows main's channel

- **WHEN** `main`'s policy has `live` follow `beta`, and `timber apply live --branch bolt/x` runs
- **THEN** it is refused with `live follows main's beta. bolt/x may only put out its own preview.`, no key is read, and no target is asked anything

#### Scenario: A bolt's policy that gives it a channel of the bolt's

- **WHEN** `main`'s policy has `live` follow `beta`, and `bolt/x`'s has it follow `alpha/x` or `alpha/*`
- **THEN** `timber apply live --branch bolt/x` is refused in the same words

#### Scenario: The bolt's own preview

- **WHEN** `main`'s policy has `preview` follow `alpha/*`, `bolt/x`'s gives it another target, and `alpha/x` is at 0.3.0
- **THEN** `timber apply preview --branch bolt/x` hands 0.3.0 to the target that `main`'s policy names, with the settings and the key that it gives

#### Scenario: An installation that the bolt's policy alone declares

- **WHEN** `bolt/x`'s policy declares `own`, which `main`'s does not, and `timber apply own --branch bolt/x` runs
- **THEN** it is absent, naming `main`'s policy and saying that a preview has to land there before a branch can put it out

#### Scenario: A default branch that is not the one released from

- **WHEN** the remote's default branch is `develop`, whose policy has `cache` follow `stable`, and `timber apply cache` runs for `main`
- **THEN** it is refused naming `develop`'s `stable`, and says that `develop`'s policy decides and how to make `main` the remote's default branch

### Requirement: Apply by the default branch puts out each open branch's preview

Where apply is asked by the default branch for an installation that follows a
pattern, it SHALL be made once for each branch that the pattern names, that the
repository holds and whose own channel holds a version that landed on it, each
answered on its own: one that fails SHALL stop no other. Where there is none, it
SHALL be absent, naming the pattern
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: Two bolts

- **WHEN** `preview` follows `alpha/*`, `bolt/x` and `bolt/y` each published a version, and `timber apply preview` runs
- **THEN** each version is put out for its own channel, `alpha/x` and `alpha/y`

#### Scenario: A deleted bolt

- **WHEN** `bolt/x` is deleted, and `timber apply preview` runs again
- **THEN** `alpha/y` alone is applied

#### Scenario: A bolt made anew

- **WHEN** `bolt/x` is deleted once it published, another `bolt/x` is made of `main` and published nothing, and `timber apply preview` runs
- **THEN** `alpha/x` is not applied, and `alpha/y` is, with exit 0

#### Scenario: A bolt that fails

- **WHEN** the deploy of `bolt/x` fails, and that of `bolt/y` goes well
- **THEN** `alpha/y` runs its version, the answer names the failure at `alpha/x`, and the exit is not 0

#### Scenario: No bolt

- **WHEN** no open bolt has a version, and `timber apply preview` runs
- **THEN** it is absent naming `alpha/*`, exits as absent, and no target is asked anything

### Requirement: A CI job puts out no bolt's preview

In a CI job, whichever service's, the apply under a start of an installation that follows a
pattern, or a channel that a pattern makes, SHALL be refused by whichever branch it
goes, before a key is read or a program started. The refusal SHALL say in one line
which variable shows the job, and to run the apply from a computer. Every other
installation SHALL be applied there as elsewhere.

#### Scenario: A preview that the policy gives to a computer

- **WHEN** the policy names `runs = { preview = "sluice" }` for the preview, and a job of GitHub Actions is given its start
- **THEN** the job leaves the start to that computer, as `apply-runs` has it, and refuses nothing

#### Scenario: A job of the default branch's

- **WHEN** `CI` is `true`, `bolt/x` published, and `timber apply preview` or `timber apply preview --branch bolt/x` runs
- **THEN** no program is run: under a start it is refused naming `preview`, `CI` and `timber apply preview --branch bolt/x --again` from a computer, and with none it applies nothing, as each apply of a job (`apply-runs`)

#### Scenario: The live installation

- **WHEN** the same job runs `timber apply production`, which follows `beta`, under a start of it
- **THEN** its version goes out

#### Scenario: A computer

- **WHEN** no variable shows a job, and `timber apply preview` runs
- **THEN** the version of `bolt/x` goes out

### Requirement: An open branch whose name gives no channel is told

Where one apply is of each open branch's preview, it SHALL answer each open branch
that the pattern names and whose name gives no channel as refused, naming the
branch, beside the others, which go out. Its exit SHALL not be 0
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A sign that a shell reads

- **WHEN** `bolt/x` published, `bolt/fix#12` is open, and `timber apply preview` runs
- **THEN** `alpha/x` is applied, `bolt/fix#12` is answered as refused with the signs allowed, and the exit is not 0

### Requirement: Each open branch's preview goes out from its own revision

Where one apply is of each open branch's preview, each SHALL be made in a
detached worktree at its version's revision, in timber's state folder, removed
once that apply is over. The act SHALL open its drive's store
once for all of them. The checkout that the apply was asked in SHALL stay as it is
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: An adapter that needs the revision

- **WHEN** `preview` follows `alpha/*` through an adapter whose definition says `at_revision = true`, `bolt/x` and `bolt/y` each published, and `timber apply preview` runs in a checkout at `main`
- **THEN** both versions go out, each run in a checkout at its own revision

#### Scenario: The person's checkout

- **WHEN** that checkout holds a change to a tracked file
- **THEN** its head and that file are as they were, and `git worktree list` names no worktree that the apply made

### Requirement: An apply goes out once the branch moved on

An installation SHALL be applied as well where the branch landed more since its
version. The branch's newest landing SHALL say the installation, its channel,
its target, its settings but those that name outputs, its address and its keys
(`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`). An adapter that asks
for the version's revision SHALL take the program and its files from there
(`adapter-definitions`).

#### Scenario: Two landings later

- **WHEN** `production` follows `beta`, which is at a version of the commit `a`, `main` landed `b` with another deploy program and another place for `production`, and `timber apply production` runs in a checkout at `b`
- **THEN** the version goes out by the program of `a`, to the place that the policy of `b` names

### Requirement: A worktree that a killed apply left is removed by the next

An apply that makes a worktree SHALL first remove each one that an apply left
which was killed, and have git forget it. It SHALL leave the worktree of an apply
that goes on, one in which a program that an apply started still runs, one whose
lock it cannot read, and any other of the repository's.

#### Scenario: A kill

- **WHEN** `timber apply preview` is killed while the deploy of `bolt/x` runs, and then runs again
- **THEN** the version goes out, `git worktree list` names no worktree that an apply made, and the checkouts of the builds stay

#### Scenario: Two at once

- **WHEN** one apply's deploy runs, and another starts
- **THEN** the first one's worktree stays until that apply is over

#### Scenario: A deploy that outlives timber

- **WHEN** timber alone is killed, the deploy that it started goes on, and `timber apply preview` runs
- **THEN** that deploy's worktree stays, and the next apply after the deploy ends removes it

#### Scenario: A lock that cannot be read

- **WHEN** the lock of a worktree's folder is there and does not open
- **THEN** the folder stays, and git forgets nothing of it

### Requirement: No hook runs where timber has git write a tree

Where timber has git make a worktree, or read the status of the tree that an
adapter applies, git SHALL run no hook of the repository, neither one in the
folder of its hooks nor one that its configuration names, and no monitor of its
files, and SHALL see no `TIMBER_*` variable. For a tree that a bolt wrote, whose
attributes pick the filters that git runs, it SHALL see no more of the host's
variables than a program of that version does (`timber-keeps-no-credential`).

#### Scenario: A hook that writes a file

- **WHEN** the repository has a `post-checkout` hook in its hooks' folder and another in its configuration, each of which writes a file, and `timber apply preview` puts out `bolt/x`
- **THEN** the version goes out, and neither file is there

#### Scenario: A filter

- **WHEN** `AWS_PROFILE` is set, and git writes the tree of a bolt's version
- **THEN** git, and so each filter that it runs, sees no `AWS_PROFILE`

### Requirement: Apply sends no preview to a place that every channel shares

Where the default branch's policy has an installation follow a pattern, and its
settings fill to one place for two channels of it, or to one that the target's
system does not take, apply SHALL be refused before a key is read or the target
is asked what runs, naming the installation, the pattern, the place, and what
gives each channel its own (`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A Worker of one name

- **WHEN** `preview` follows `alpha/*` through timber's `cloudflare_workers`, and is applied for `bolt/x`
- **THEN** it is refused naming `preview`, `alpha/*` and the Worker that the Wrangler configuration names, and no program is run

#### Scenario: The channel in the name

- **WHEN** `preview` follows `alpha/*` through the repository's own definition, with `name = "site-{{channel_slug}}"`, and is applied for `bolt/x`
- **THEN** the version goes out, and the run is given `site-alpha-x`

#### Scenario: Another installation

- **WHEN** the policy also declares `live` on `beta`, and `live` is applied
- **THEN** the preview's place stops nothing

### Requirement: Apply sends no preview out over another open bolt's

Where the channels that a pattern gives two open branches have one
`{{channel_slug}}`, the preview of each SHALL be refused, before a key is read or
the target is asked what runs, naming both channels, the other's branch and the
slug (`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: Two names of one hash

- **WHEN** `bolt/reaDS-ITs-StoRe-Of-Every` published, `bolt/REAds-itS-StOrE-OF-Every` is open, and the first one's preview is applied
- **THEN** it is refused naming both and `alpha-reads-its-store-of-every-d238c876`, and once the other is deleted it goes out

### Requirement: Apply sends no preview out over another installation

A preview, an installation that follows a pattern or a channel that a pattern
makes, SHALL be refused, before a key is read or the target is asked what runs,
where its target puts it at the place of another installation of the policy,
whichever branch it goes by. The places SHALL be compared as the settings fill to
them, never as a setting or a channel is written, and the refusal SHALL name both
and the place (`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: One channel by its name

- **WHEN** `main`'s policy writes `[channels."alpha/x"]`, `preview` follows it, and `live` follows `beta`, both through `cloudflare_workers` with one folder
- **THEN** `timber apply preview` is refused by `main` and by `bolt/x`, naming `preview`, `live` and the Worker, and no program is run

#### Scenario: Two stages that fill to one

- **WHEN** `live` names `stage = "alpha-x"`, `preview` names `stage = "{{channel_slug}}"`, and it is applied for `bolt/x`
- **THEN** it is refused naming `live` and the stage `alpha-x`, and for `bolt/y` it goes out

#### Scenario: Another stack of one program

- **WHEN** `live` and `preview` name one `stage`, `folder` and `program` through `alchemy`, and `preview` another `stack`, which no deploy reads
- **THEN** it is refused naming `live`, the stage and the program

#### Scenario: A place that the target cannot tell

- **WHEN** both go out through a definition of the repository's
- **THEN** nothing is refused for their places, since timber cannot judge its runs

### Requirement: A preview's reports are read for its own channel

What a branch's preview runs SHALL be read from the reports that name the
branch's own channel, since one installation has a preview for each branch.

#### Scenario: A newer report of another bolt

- **WHEN** `alpha/x` was applied, then `alpha/y`, and `timber apply preview --branch bolt/x` runs with nothing new
- **THEN** it answers the report made for `alpha/x`, and signs none

### Requirement: A branch's apply needs the default branch's newest landing

An apply for another branch than the default one SHALL be unreadable where the
landing's remote does not answer, whoever gives the yes, since where the preview
goes is then not known. Where the default branch lands between what a person is
shown and their yes, the apply SHALL read its policy again.

#### Scenario: No remote

- **WHEN** the landing's remote does not answer, and a person types their yes to `timber apply preview --branch bolt/x`
- **THEN** it is unreadable in the remote's words, and nothing is applied

#### Scenario: Another place, landed before the yes

- **WHEN** `main` lands another place for `preview` while the person answers
- **THEN** nothing goes to the place that its policy named before

### Requirement: An apply that no person answers needs the newest landing

Where the landing answers the newest landing as last fetched, an apply that
asks nobody SHALL be unreadable naming that landing with the landing's words:
one in a job or a script, with `--yes` or with `--json`. Where the newest
landing lacks the checkout's own landed head, every apply SHALL be refused
saying what to do, as a publish is. In each case no target SHALL be asked
anything.

#### Scenario: A remote that does not answer

- **WHEN** `timber apply --yes` runs and the landing's remote does not answer
- **THEN** it exits 3 naming the newest landing of `main` and the remote's words, and nothing is applied

### Requirement: A person may apply by the policy as last read

Where the remote does not answer, an apply before a person at a terminal SHALL
read the policy at the newest landing last read. The question SHALL also show
the remote's words, and the line `The policy and its roots are from <commit>,
read <time>. A newer one may have merged.` A yes typed there SHALL put the
version live. The answer SHALL warn of the same, also a refusal and an absence.
No JSON SHALL hold it, since `--json` asks nobody.

#### Scenario: A yes with the remote away

- **WHEN** the landing's remote does not answer, `timber apply` runs at a terminal, and the person types `y`
- **THEN** the version is put live, and the question and the answer each hold the remote's words and the policy's commit and time

#### Scenario: An installation that the policy as last read lacks

- **WHEN** the remote does not answer, and `timber apply preview` runs at a terminal where the policy as last read declares no `preview`
- **THEN** it exits as absent, and warns with the remote's words and the policy's commit and time

#### Scenario: A remote that stops answering before the yes

- **WHEN** the remote answers before the question, and no longer answers after the yes
- **THEN** the person is asked again, with both lines, before anything is put live

### Requirement: The newest landing last read is one that the remote gave

The newest landing last read SHALL be the one of timber's copy of the remote's
branch or of git's `refs/remotes/<remote>/<branch>`, whichever holds the other,
and never the clone's own branch. Where neither holds the other, or the
version's commit is in neither, the act SHALL be refused. The line SHALL say
`read <time>` of timber's copy of that branch, and `merged <time>`, the
commit's, where git's alone holds the landing.

#### Scenario: A pull, and then no remote

- **WHEN** a pull brought a landing that timber's copy lacks, the clone's `main` holds a commit over it that never landed, the remote goes away, and `timber apply` runs at a terminal
- **THEN** the person is asked over the policy at the pulled landing, `merged` at its commit's time

#### Scenario: Copies that part

- **WHEN** the remote is away, and neither timber's copy nor git's holds the other's commit
- **THEN** the apply is refused naming both, and the person is asked nothing

#### Scenario: A version that neither copy holds

- **WHEN** the remote is away, and the clone has the tag of a version whose commit neither copy holds
- **THEN** the apply is refused as not landed as last fetched, and the person is asked nothing

### Requirement: A newer landing that could not be read is named

Where the remote named a newer landing and then did not give it, the line SHALL
end with `A newer one has merged, <commit>, and could not be read.` in place of
`A newer one may have merged.` A person who said yes before that was known SHALL
be asked again.

#### Scenario: A listing with no fetch

- **WHEN** a plain branch's remote lists a head that the clone lacks, and the fetch of it fails
- **THEN** the person is asked over the policy as last read, and the line names that commit as merged and not read

### Requirement: An apply by the policy as last read reads no chain so

An apply that a person answers while the remote is away SHALL still be
unreadable where the drive store answers the channel's chain, or a signed
policy, as last read (`nothing-acts-on-a-chain-read-as-last-read`). It SHALL
take the version's tag and the roots that the repository was published under
from the clone, and SHALL be unreadable where the clone lacks that tag.

#### Scenario: Cut off from the store too

- **WHEN** neither the landing's remote nor the drive store answers, and `timber apply` runs at a terminal
- **THEN** it exits 3 with the drive store's words, and the person is asked nothing

#### Scenario: A clone that lacks the version's tag

- **WHEN** the remote does not answer, the clone lacks the version's tag, and `timber apply` runs at a terminal
- **THEN** it exits 3, and the person is asked nothing

### Requirement: Apply reaches the target the installation names

An installation that names no target SHALL be absent naming the
installation's `target`. Where the policy at the landed head carries the
repository's definition of the adapter the target names, the core SHALL
ask the binding's maker for a target from it; otherwise it SHALL find
the target bound by that name, and absent naming the adapter where none
is (92). In each case no target SHALL be asked before what it runs, or
to apply.

#### Scenario: A target profile no binding holds

- **WHEN** the installation's target names the profile `bucket` and the binding holds no target of that profile
- **THEN** the answer is absent naming `bucket`, and no target is asked anything

#### Scenario: An installation with no target

- **WHEN** the installation names no target
- **THEN** the answer is absent naming the installation's `target`, and no target is asked anything

#### Scenario: The repository's definition first

- **WHEN** the installation's target names `alchemy`, the binding holds a target bound as `alchemy`, and the policy at the landed head carries the repository's definition of `alchemy`
- **THEN** the binding's maker is handed `alchemy` and that definition, and the target it makes is asked; the target bound as `alchemy` is asked nothing

#### Scenario: A definition the maker cannot read

- **WHEN** the policy carries the repository's definition of `fly`, and the maker answers it unreadable naming `[adapters.fly]` and `command`
- **THEN** the apply answers unreadable with those words, and no target is asked anything

### Requirement: Apply reads what the installation should run from its channel's chain

The core SHALL hand the target, as the head `desired` is given, the
digest of the index the head promotion of the installation's channel
moved to, read from its promotion chain, never from resolving the
channel's store name (88, rules core.4, core.50). An empty chain SHALL
answer absent naming the channel, and no target SHALL be asked to apply
(31).

#### Scenario: An empty channel

- **WHEN** the installation follows `beta` of `web`, and the chain of `beta` of `web` holds no promotion
- **THEN** the answer is absent naming `beta` of `web`, and the target is asked to apply nothing

### Requirement: A target's desired must be the chain's head

A `desired` the target answers other than the chain's head SHALL be
refused naming both, and nothing SHALL be applied (40, rule core.16).

#### Scenario: A target that answers another digest than the head

- **WHEN** the chain's head moved `beta` to index `i2` and the target's desired answers `i1`
- **THEN** the apply is refused naming `i1` and `i2`, and the target is asked to apply nothing

### Requirement: Apply judges the head's claims before it hands over the version

The core SHALL judge (`move-checks`) the head's index by the claims each
version requires, and then by those the policy for the installation's
channel requires at the landed head, once every other check of its move
is made and before the target is handed anything. A claim found wanting
SHALL refuse the apply naming it, the target asked to apply nothing
(42, 58, rule core.29, `a-reconciler-verifies-before-every-apply`). No
apply path SHALL skip the judgment.
#### Scenario: A head whose claim is wanting

- **WHEN** the policy for `stable` requires a rebuild by `box`, and the index `stable`'s head names carries none
- **THEN** the apply is refused naming the rebuild and `box`, and the target was asked to apply nothing

#### Scenario: A head wanting a claim each version requires

- **WHEN** `[acceptance]` at the judging revision of the version `stable`'s head names requires provenance by `laptop`, and the index carries a promotion that `gate` signed and no provenance by `laptop`
- **THEN** the apply is refused naming the provenance and `laptop`, and the target was asked to apply nothing

### Requirement: Apply judges a person's move back as its maker's check did

Of a person's move to a version that the channel held before, an apply SHALL
judge the version's own proof, and SHALL read in the channel's chain that an
earlier move to the version counted (`move-checks`,
`each-apply-checks-the-whole-move-it-runs@f1408988df89`).

#### Scenario: A move back while its soak is ended

- **WHEN** `stable` requires a soak of `staging`, held `1.4.1` and is moved back to it by `casey` after a failed apply ended the soak, and an installation on `stable` is applied
- **THEN** the target is handed `1.4.1`

### Requirement: Apply hands the target the verified version

Only once every claim is judged satisfied SHALL the core make the
verified version, the head's index, the version its promotion names, the
version's tag, its name in the shared history, the component's prefix
followed by the version, and the store that the index's record names
(`version-stores`), and hand it to the target's apply (22, 90, 123).

#### Scenario: The channel's head applied

- **WHEN** the chain of `beta` of `web` has its head at `1.2.0`, every claim its policy requires is held, and the installation runs another version
- **THEN** the target is asked to apply `1.2.0` at its index, after the claims are judged, and the answer names the installation, `beta` of `web`, `1.2.0`, its index and the target's report

#### Scenario: The version's tag handed over

- **WHEN** the component `web` declares the prefix `web-v`, and the target is asked to apply the head `1.2.0`
- **THEN** the verified version it is handed names the tag `web-v1.2.0`

#### Scenario: The version's store handed over

- **WHEN** the head `1.2.0`'s index is recorded in the store `registry localhost:5000/r1`, and the target is asked to apply it
- **THEN** the verified version it is handed names the store `registry localhost:5000/r1`

### Requirement: Apply lets the drive store go while the target applies

The target's apply MAY wait on a person, who answers what its runs ask at
the terminal. So once every check has read the drive store, the core
SHALL let the drive store go before it hands the target the version, and
SHALL write the report through the drive store opened again after
(`a-tool-holds-no-store-or-connection-while-it-waits-on-a-person`). An
apply that applies nothing SHALL let nothing go.

#### Scenario: The store let go for the target's apply

- **WHEN** the target is asked to apply `1.2.0`, and its apply waits on the person at the terminal
- **THEN** the drive store is let go after the target's desired and current are asked and before its apply, and the report is recorded after through the drive store opened again

#### Scenario: The serving process ends while the target applies

- **WHEN** the serving process answers the apply's reads, and ends idle while the target's apply waits on the person
- **THEN** the report is recorded through a way to the store taken after the wait, and the apply answers its report

### Requirement: Apply asks once every check passed

The core SHALL offer an apply that asks, once every check passed and before
the target is handed the version, with the drive store let go while the
person answers (`each-apply-checks-the-whole-move-it-runs`,
`a-tool-holds-no-store-or-connection-while-it-waits-on-a-person`). A refusal,
and a version that the installation runs already, SHALL ask nothing. A no
SHALL put nothing live, record nothing and tell no tool.

#### Scenario: A yes

- **WHEN** every check of `0.2.0` passes, and the person says yes
- **THEN** the target is handed `0.2.0` after the yes, and the report is of that moment

#### Scenario: A no

- **WHEN** the person says no
- **THEN** the target is handed nothing, and nothing is signed, recorded or told

#### Scenario: A refusal

- **WHEN** the head lacks a claim that its channel requires
- **THEN** the apply is refused, and no question is asked

### Requirement: An apply's question shows what the apply changes

The question SHALL show the version, the version that the newest counted
report names, each signer that the policy names whose build record the
version carries, and each line of the policy that changed between the
revision of the version that runs and the landed head
(`the-policy-is-read-from-a-landed-revision`). Where no report counts, it
SHALL show the tables of the installation and of its channel. It SHALL show
no build as sealed for what its provenance states of its executor.

#### Scenario: A policy that did not change

- **WHEN** the policy is the same at the revision of `0.1.0`, which runs, and at the landed head
- **THEN** the question shows no changed line

#### Scenario: A build that says it was confined

- **WHEN** the provenance of `studio`, a signer that the policy names, states a confined executor
- **THEN** the question shows `studio`, not sealed

#### Scenario: No version before

- **WHEN** nothing ran on the installation yet
- **THEN** the question shows its tables and those of its channel

### Requirement: An apply makes exactly what a yes was given to

After a yes the core SHALL read the newest landing, the channel's chain and
the newest report again, and SHALL check the head's move again as it did
before the question, the channel's policy, its counted approvers and the
standing of the move's key included. A head that counts no more SHALL refuse
the apply. Where one moved, it SHALL make the whole apply
again, and SHALL ask again unless the move, the policy, the report and what
is shown are the same.

#### Scenario: A head that moved before the yes

- **WHEN** the head of `stable` moves from `0.2.0` to `0.1.0` between the question and the yes
- **THEN** nothing is put live by that yes, and the person is asked of `0.1.0`

#### Scenario: An approver taken off before the yes

- **WHEN** the head of `stable` is `casey`'s move, and a signed policy that takes `casey` off `stable`'s approvers is recorded between the question and the yes
- **THEN** nothing is put live, and the apply is refused naming `casey` and who may sign

#### Scenario: A head that counts no more

- **WHEN** the head of `stable` counted at the question, and a change of the counted approvers takes its signer out before the yes
- **THEN** the apply is refused naming the signer, and the target is asked to apply nothing

### Requirement: Apply does not apply what the installation already runs

Where the target's `current` answers the digest the chain's head names,
the core SHALL ask no apply, and the answer SHALL say the installation
runs that version already (89, 90).

#### Scenario: Already converged

- **WHEN** the target's current answers the index `beta`'s head names
- **THEN** no apply is asked, and the answer says the installation runs that version

### Requirement: Apply's answer

Apply's answer SHALL name the installation, its component, the channel
it follows, the version and index applied, what `current` answered
before, as a digest or its unread answer with the reason, and the
target's report after, or its answer where it gives none, in the one
form every surface renders (43, 57, 91, rule core.19). What stops the
target's apply SHALL be the answer, in the target's words verbatim (59).

#### Scenario: A target that cannot apply

- **WHEN** every claim is held and the target's apply answers unreadable with words of its own
- **THEN** the apply's answer is unreadable carrying those words verbatim

#### Scenario: A target that keeps no marker

- **WHEN** the head is applied to an installation whose target answers current and report unreadable, saying it holds no marker
- **THEN** the apply is asked, and the answer names the version applied with current before and the report after as those unreadable answers, never as converged

### Requirement: A first deploy says in one line that nothing is live yet

Where the target's `current` answers absent, apply SHALL print `before:
nothing is live yet` and go on. A target SHALL answer so only where what it
reads through says that nothing is there; any other failure is unreadable
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A site's first deploy

- **WHEN** `live` follows `beta` with `cloudflare_workers`, and Cloudflare answers that it holds no such Worker
- **THEN** apply prints `  before: nothing is live yet`, deploys, and prints no other line of what ran before

#### Scenario: A key that Cloudflare does not take

- **WHEN** the read before the deploy fails with `Authentication error [code: 10000]`
- **THEN** what ran before is an error of two lines, the second those words with what to check, and no line says that nothing is live

### Requirement: Apply moves no name and makes no store

Apply SHALL move no name (rules core.6, core.16), and SHALL make no
store, reading through a store binding that is opened and never made.

#### Scenario: No name moved

- **WHEN** an installation is applied
- **THEN** every name the store holds is at the digest it was at before

#### Scenario: No store made

- **WHEN** an installation is applied on a host whose bound layout does not exist
- **THEN** no layout is made

### Requirement: A refused apply is recorded

An apply the core answers refused SHALL be recorded through the drive store
as a refusal of the act `apply`, naming the installation, its component,
the channel it follows, the version and index it was to apply, the
refusing source and its words verbatim. An apply answered unreadable
SHALL record none. A drive store that cannot record it SHALL leave apply's
answer as it is, with the drive store's words beside it.

#### Scenario: A head whose claims are wanting

- **WHEN** apply judges the head of `srv`'s channel and a claim its policy requires is wanting
- **THEN** apply answers refused naming the claim, nothing is handed to the target, and the fake drive store records one refusal of the act `apply` naming `srv`, the version and the claim's words

#### Scenario: A head whose signer may not sign its kind

- **WHEN** apply checks the head of `srv`'s channel and its signer is not one the channel's policy names for its kind of move
- **THEN** apply answers refused naming the signer and who may sign, nothing is handed to the target, and the fake drive store records one refusal of the act `apply` naming `srv`, the version and the signer

#### Scenario: A head that moves from elsewhere, recorded

- **WHEN** the head of `srv`'s channel names an index it moved from other than the one the claim before it moved to
- **THEN** apply answers refused naming both indexes, nothing is handed to the target, and the fake drive store records one refusal of the act `apply` naming `srv`, the version and both indexes

### Requirement: Apply checks the head's signer for its kind

Before the target is asked anything, the core SHALL check the head's
signer against those the channel's policy names for its kind of move
(`move-checks`, `a-channel-move-is-signed-by-whoever-makes-it`): the
promoters for the policy's move, whose cause fits how the channel
moves; for a person's move the members the policy lets claim a
promotion, none where the channel names teams. Any other SHALL refuse
the apply naming the signer and who may sign.

#### Scenario: A policy's move by no promoter

- **WHEN** `[signers]` lets `main` alone claim a promotion, and the head of `beta`'s chain is a policy's move signed by `laptop`
- **THEN** the apply is refused naming `laptop` and `main`, and the target is asked nothing

#### Scenario: A person's move by no approver

- **WHEN** `stable` names no approvers and lets `casey` alone among members sign a person's move of it, and the head of its chain is a person's move that `dana`, another member under `acme`, signed
- **THEN** the apply is refused naming `dana` and `casey`, and the target is asked nothing

#### Scenario: A policy's move whose cause does not fit

- **WHEN** `beta` follows each publish, and the head of its chain is a policy's move signed by one of its promoters whose cause is reports
- **THEN** the apply is refused naming the cause and how `beta` moves, and the target is asked nothing

### Requirement: The refusal of a policy's move names how the channel is moved anew

Where apply refuses the policy's move for who signed it, the refusal SHALL
name the command by which another signer that the policy lists for promotions
moves the channel anew, to the same version.

#### Scenario: A policy's move whose key does not stand

- **WHEN** the head of `beta`'s chain is `studio`'s move of `lib` to `0.2.0`, whose key was revoked with no head before the revocation that holds the move
- **THEN** the apply is refused naming the revocation's entry and `timber follow 0.2.0 --component lib`, and the target is asked nothing

### Requirement: Apply checks the head moves from where its predecessor moved to

Before the target is asked anything, the core SHALL check that the head
promotion moves from the index the claim before it in the chain moved
to, or from nothing where it is the chain's first (35, 105,
`move-checks`). A head that names another SHALL refuse the apply naming
the index it should move from and the one it names, the target asked
to apply nothing.

#### Scenario: A head that moves from elsewhere

- **WHEN** `beta`'s chain holds a move to `i1` and then a head that names `i0` as the index it moved from
- **THEN** the apply is refused naming `i1` and `i0`, and the target is asked nothing

#### Scenario: A first move that names where it moved from

- **WHEN** `beta`'s chain holds one claim, which names `i0` as the index it moved from
- **THEN** the apply is refused naming nothing as where it should move from, and `i0`, and the target is asked nothing

#### Scenario: A first move from nothing

- **WHEN** `beta`'s chain holds one claim, moving it from nothing to `i1`, its signer counts and every claim the policy requires is held
- **THEN** the target is handed `i1`

### Requirement: Apply moves no channel and starts nothing after its report

Apply SHALL move no channel. After it signs its report it SHALL start
nothing and tell no channel: it tells the tools that are on that the deploy
succeeded (`deploy-telling`), and ends. A channel an `after` makes SHALL move
only at the policy's move, `timber follow`
(`an-after-channel-moves-only-to-what-every-environment-last-reported`, <!-- boom: allow environment -->
`the-core-starts-nothing-after-an-offer-or-a-landing`). Its answer SHALL
carry no `after` member.

#### Scenario: A report that a channel comes after

- **WHEN** `second` comes after `first`, and apply converges `first` and signs its report
- **THEN** the drive store holds no new promotion of any channel, `second` stays where it was, and apply's answer carries no `after` member

### Requirement: Apply checks a policy's move's run and the version's build record

Where the head of the installation's channel is a `ci` move, the core
SHALL check, before the target is asked anything and after its signer
counts for its kind, that it was made in a run on the governed branch,
and that the version's build record counts (`move-checks`). The first
that fails SHALL refuse the apply naming why, recorded as a refusal of
the act `apply`.

#### Scenario: A head main's workflow signed for a version it built

- **WHEN** `beta`'s head is a `ci` move `main` signed in a run on `main`, each artifact of its version carries `main`'s provenance made in a run on `main` at the version's revision, and every claim the policy requires is held
- **THEN** the target is handed the head's version

#### Scenario: A head signed with a promoter's key

- **WHEN** `beta`'s head is a `ci` move signed by a promoter listed by a host key
- **THEN** the apply is refused naming the signer and that the move was made in no run, the target is asked nothing, and the drive store records a refusal of the act `apply`

#### Scenario: A head whose version was built elsewhere

- **WHEN** `beta`'s head is a `ci` move `main` signed in a run on `main`, and its version's notes carry provenance from `laptop` alone
- **THEN** the apply is refused naming the notes and the build record, and the target is asked nothing

### Requirement: Apply refuses a person's move made in a CI job's run

Where the head of the installation's channel is a `person` move whose
signature was made in a CI job's run, the core SHALL refuse the apply
naming its signer and the run, before the target is asked anything,
whatever list the signer is on
(`a-channels-line-narrows-who-asks-and-never-widens-who-signs`). One a
workflow identity signed is no member's, and SHALL be refused naming its
signer before its run is asked (`move-checks`).

#### Scenario: main's workflow signed stable's person's move

- **WHEN** `stable` names no approvers, `main` may claim a promotion and is listed by main's workflow, `casey`, a member, may claim one, and `stable`'s head is a `person` move `main` signed in a run on `main`
- **THEN** the apply is refused naming `main` and `casey` as who may sign a person's move of `stable`, and the target is asked nothing

#### Scenario: A member's person's move told as made in a run

- **WHEN** `stable`'s head is a `person` move that `casey`, its approver and a member, signed, and the signer seam tells it as made in a run on `main`
- **THEN** the apply is refused naming `casey` and the run, and the target is asked nothing

### Requirement: Apply checks that a bound channel held the head's version

Where the installation's channel is bound to another, the core SHALL
check, before the target is asked anything, once the head's signer and
where it moves from are checked and before its version is judged, that
the bound channel's chain holds a promotion that counts, to the index the
head moved to (37, `move-checks`, `a-reconciler-verifies-before-every-apply`). A
head it never held SHALL refuse the apply naming the channel and the
channel it is bound to, recorded as a refusal of the act `apply`.

#### Scenario: A head stable's bound channel never held

- **WHEN** `stable` is bound to `beta`, and the head of `stable`'s chain, signed by a signer the policy names for its kind and moving from where its predecessor moved to, moves it to an index no promotion in `beta`'s chain moved to
- **THEN** the apply is refused naming `stable` and `beta`, the target is asked nothing, and the fake drive store records one refusal of the act `apply` naming the installation, the version and the refusal's words

#### Scenario: A head beta held and has since left

- **WHEN** `stable` is bound to `beta`, `beta`'s chain moved to `i1` and then to `i2`, the head of `stable`'s chain moves it to `i1` and counts for its kind, and every claim the policy requires is held
- **THEN** the target is handed `i1`

#### Scenario: The head of a channel an after makes

- **WHEN** `second` comes after `first`, and the head of `second`'s chain is a policy's move to an index no promotion in `first`'s chain moved to
- **THEN** the apply of `second` is refused naming `second` and `first`, and the target is asked nothing

#### Scenario: Where the head moves from is checked first

- **WHEN** `stable` is bound to `beta`, and the head of `stable`'s chain both names an index it moved from other than the one its predecessor moved to and moves to an index `beta`'s chain never held
- **THEN** the apply is refused naming the index the head should move from and the one it names, and `beta`'s chain is not read

#### Scenario: A channel bound to none reads no other chain

- **WHEN** the installation follows `beta`, which moves on each publish, and its head counts
- **THEN** the apply reads no chain but `beta`'s

### Requirement: Apply is the same whatever runs it

The core's apply SHALL read nothing of what runs the installation's
apply: for an installation applied by a CI service, a kind or a
scheduler, or naming none, it SHALL ask the same seams in the same
order, apply the same version and answer the same, its report signed by
the host that ran it (`an-apply-runs-wherever-the-operator-binds-it`,
`a-report-is-signed-only-by-the-applying-host-beside-its-index`).

#### Scenario: An installation applied by CI, applied on a host

- **WHEN** apply is asked on a host for `cache`, whose policy names it applied by the CI service `github-actions`, and its channel's head carries every claim its policy requires
- **THEN** the target records the same calls and the same apply as for `cache` naming nothing that runs its apply, and the answer names the same version and report

### Requirement: No command starts what runs an apply

No command of timber SHALL start a CI job, offer a kind's launch or run
a scheduler for an installation, and no core crate SHALL hold a watcher
or a timer that applies one: what runs an installation's apply runs
`timber apply` (`the-core-starts-nothing-after-an-offer-or-a-landing`).

#### Scenario: A publish while an installation is applied by a kind

- **WHEN** a version is published over the fakes, and `cache`, following `beta`, is applied by the kind `timber/apply`
- **THEN** the fake target records no call, and the publish's answer names no apply of `cache`

### Requirement: Apply verifies a person's head under the root at the landed head

Where the head of the installation's channel is a person's move, the core
SHALL tell its signature through the members who may sign a person's move
of the channel, each under the domain that their root pins, before the
target is asked anything, and SHALL refuse the apply where it is no
member's, naming the signer (143,
`a-reconciler-verifies-before-every-apply`).

#### Scenario: A member's move applied

- **WHEN** the head of `stable`'s chain is a move `casey` signed with a key of `acme`'s domain, which counts for good, and the landed head's policy lists `casey` under `acme` as a member that may claim a promotion, `stable` naming no approvers
- **THEN** the target is handed the head's version

#### Scenario: A root that no longer names the authority

- **WHEN** the ledger of the domain that `acme` pins never held the key of `casey`'s move at the head of `stable`
- **THEN** the apply is refused naming the key's fingerprint and who may sign a person's move of `stable`, and the target is asked nothing

#### Scenario: A person's move by a key at the head

- **WHEN** the head of `stable`'s chain is a person's move that a host key signed
- **THEN** the apply is refused naming its signer, saying a person's move is signed by a member, and the target is asked nothing

### Requirement: Apply's answer names who moved the channel

Apply's answer SHALL name the head's asker's kind, the signer the signer
seam told its signature by and, for a person's move, the member that
signer is, in the one form every surface renders
(`a-reconciler-verifies-before-every-apply`).

#### Scenario: A member's move applied names who asked

- **WHEN** the head of `stable`'s chain is a person's move that `casey`, listed as the member `sha256:7c2f…` under `acme`, signed and which counts for good, and the apply hands the target its version
- **THEN** the answer names `person` as the head's asker's kind, `casey` as its signer and `sha256:7c2f…` as its member, in its text and its JSON

#### Scenario: The policy's move applied names its signer

- **WHEN** the head of `beta`'s chain is the policy's move `main` signed, and the apply hands the target its version
- **THEN** the answer names `ci` as the head's asker's kind and `main` as its signer, and no member

### Requirement: Apply counts a person's head through the counted approvers

Apply SHALL count the person's move at its channel's head through the
counted approvers, read from the policy seam and the drive store with no
service. Its answer SHALL name a change that waits, in its text beneath
its first line and in its JSON
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`,
`a-reconciler-verifies-before-every-apply`).

#### Scenario: A counted approver's head applied while a change waits

- **WHEN** `stable`'s counted approver is `casey`, the head adds `alice` with no signed policy over it, and the head of `stable`'s chain is a move `casey` signed
- **THEN** the apply hands the target the head's version, and its answer names the head's revision, `alice` added and `casey` as who may sign the change that waits

#### Scenario: A head an approver of the head alone signed

- **WHEN** the same change waits, and the head of `stable`'s chain is a move `alice` signed
- **THEN** the apply is refused naming `alice`, `casey` and the change that waits, and the target is asked nothing

### Requirement: Apply refuses an address that is not the kept one

Where the policy at the landed head names a store, and the target names a
credential that is a key, the core SHALL compare the address of the
installation's place with the one kept where the apply runs, once desired
answered the head and before a credential is read or current is asked.
Where they differ, or none is kept, it SHALL refuse, with nothing applied
and no report signed
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: The kept address

- **WHEN** the policy's store gives `site/live` the address that the setup kept
- **THEN** the apply goes on as before

#### Scenario: Another address in the file

- **WHEN** the setup kept `vault://a.acme.dev/kv` for `site/live`, and the landed policy's store is `vault://b.acme.dev/kv`
- **THEN** the apply is refused, no credential is read, the target is asked neither current, apply nor report, and no report is signed

#### Scenario: None kept

- **WHEN** no address is kept for `site/live` where the apply runs
- **THEN** the apply is refused, and no credential is read

#### Scenario: A kept address that cannot be read

- **WHEN** weir's store answers that it cannot be read
- **THEN** the apply is unreadable in its words, and no credential is read

### Requirement: The refusal of an address says what to run

The refusal SHALL name the installation, the file's address, the kept one
or that none is kept, and `timber init` as what to run, and where: at a
sign-in to GitHub for an installation that `github-actions` runs, and
otherwise on the machine that applies it.

#### Scenario: A deploy on GitHub

- **WHEN** the address of `site/live`, run by `ci = "github-actions"`, differs from the kept one
- **THEN** the refusal names `site/live`, both addresses and `timber init`

#### Scenario: A deploy on a host

- **WHEN** `docs/live` is run by a kind, and this host keeps no address for it
- **THEN** the refusal names `docs/live`, the file's address, that this machine keeps none, and `timber init` on this machine

### Requirement: An apply that reads no key needs no kept address

An apply whose target names no credential, or only the job's own token,
SHALL need no store and SHALL ask for no kept address. A `github_release` target's
credential SHALL be the job's own token where `github-actions` runs the
installation, and a key elsewhere.

#### Scenario: A target of no credential

- **WHEN** the policy names a store, no address is kept, and the target names no credential
- **THEN** the apply goes on as before

#### Scenario: A GitHub release in a job

- **WHEN** `github`, run by `ci = "github-actions"`, names a `github_release` target with a credential, and no address is kept
- **THEN** the apply goes on as before

#### Scenario: A GitHub release on a host

- **WHEN** `github`, run by a kind, names a `github_release` target with a credential, the policy names a store, and no address is kept
- **THEN** the apply is refused

### Requirement: The kept address is read where the apply runs

In a GitHub Actions job the kept address SHALL be the job's variable
`SECRETSPEC_PROVIDER`, an empty one being none. On any other host it SHALL
be the one in weir's store that `timber init` kept on that host for the
installation. A job SHALL not read weir's store, and a host SHALL not read
the variable.

#### Scenario: A job

- **WHEN** a job applies `site/live` with `SECRETSPEC_PROVIDER` empty
- **THEN** no address is kept, and weir's store is not asked

#### Scenario: A host with the variable set

- **WHEN** a host applies `docs/live` with `SECRETSPEC_PROVIDER` set in its shell, and weir's store holds no address for it
- **THEN** no address is kept

### Requirement: Apply reads the whole policy first, as timber check does

Once the branch's head is landed, the core's apply SHALL run the reading
of `policy-check` over the policy at that head, before it looks for the
installation, reads a chain, opens a credential or asks a target what it
runs. Where the reading refuses, apply SHALL answer its first refusal, in
the words `timber check` gives of the same file.

#### Scenario: The same policy, the same words

- **WHEN** `[installations.web.live]` of a policy names `runs = { ci = "jenkins" }`, `timber check` reads it in the checkout, and an apply of `live` reads it landed
- **THEN** each refuses naming `[installations.web.live]`, the words of one are the words of the other, and the apply asked the drive store, the store, the signer and the target nothing

#### Scenario: Another installation's settings

- **WHEN** an apply of `live` of `web` is asked, and the installation `docs` of `web` gives `cloudflare_workers` a setting it does not read
- **THEN** apply answers unreadable naming `docs` and the setting, and nothing is applied

#### Scenario: A workflow table that cannot be read

- **WHEN** an apply of `live` is asked, and `[workflow]` names `action = "v1"`
- **THEN** apply answers unreadable naming `[workflow]`, and no chain is read

### Requirement: Apply passes over another installation's adapter that its host lacks

Where an installation other than the one asked for names an adapter that
neither the repository nor the binding gives, apply SHALL read no settings
of it and go on, since the host that applies it may define the adapter.
The host's own definition of a name SHALL be what reads the settings of an
installation that names it.

#### Scenario: Another host's adapter

- **WHEN** an apply of `live` is asked, and `lab` names `target.fly`, which the repository does not define and this host does not bind
- **THEN** `live` is applied

#### Scenario: The host's definition reads its settings

- **WHEN** the host defines `[adapters.nix_cache]` with a setting `bucket`, and the installation asked for gives it
- **THEN** the reading refuses nothing

### Requirement: Reading a target's settings asks it nothing of what it runs

The reading SHALL judge an installation's settings by asking its target
the credentials they name, which opens none. That question alone SHALL be
no ask of a target where a spec says a target is asked nothing, or is
asked something first: such words are of its desired, its current, its
report and its apply.

#### Scenario: A chain that cannot be read

- **WHEN** the policy reads, and the drive store answers the chain of `live`'s channel as last read
- **THEN** apply answers unreadable, and the target was asked for no desired, current, report or apply

### Requirement: Apply's answer says where its report does not count

Where an apply signed a report and the policy at the landed head does not
let the host's signer claim a report of that installation, apply's answer
SHALL name the signer as one whose report is not counted, beside the
report's digest. The report SHALL be signed, recorded and attached as any
is (`a-report-is-signed-only-by-the-applying-host-beside-its-index`), and
the exit SHALL not change. Where the policy cannot say, the answer SHALL
carry its words (58).

#### Scenario: Production applied by staging's signer

- **WHEN** the host signs as `job`, which names `staging` alone, and applies `production`
- **THEN** `production` converges, its report is attached beside its index, and the text and the JSON name `job` as a signer whose report of `production` is not counted, with exit 0

#### Scenario: A report that counts

- **WHEN** the host signs as `mac`, which names `production`, and applies `production`
- **THEN** the answer names the report's digest and nothing uncounted

#### Scenario: Applied again

- **WHEN** `job` applies `production` a second time with `--again`, and no counted report names the head's index
- **THEN** the target is asked no apply, a report is signed again, and the answer names `job` as before

### Requirement: Apply reads every credential before the target's tool starts

Once the head's claims are judged and desired answered the head, the
core SHALL read every credential that the target names, once for the
apply, before it asks current, apply or report. One that cannot be read
SHALL be the apply's answer, unreadable, with current, apply and report
not asked and no report signed. A target that names none SHALL read no
store (`an-apply-that-cannot-read-its-credential-changes-nothing@3d131708456e`).

#### Scenario: The second of two credentials unreadable

- **WHEN** a target names `AWS_STAGING` and `CF_PRODUCTION`, and the store holds `AWS_STAGING` alone
- **THEN** apply answers unreadable naming `CF_PRODUCTION`, the target is asked neither current, apply nor report, and no report is signed

#### Scenario: A head that does not count

- **WHEN** a claim the policy requires is not held
- **THEN** the apply is refused as before, and no credential is read

#### Scenario: A target of no credential

- **WHEN** the target names no credential
- **THEN** the apply runs with no store read and no fingerprint key made

### Requirement: An apply that reads a key needs `[secrets]`

Where the target names a credential that is a key, and the policy at the
landed head holds no `[secrets]`, apply SHALL be refused naming the
installation, `[secrets]`, its `store` and its `sign_in`, and `timber init`
as what to run once they are landed. The reading of the whole policy SHALL
refuse it for the installation asked for alone, in the words `timber check`
gives, before a chain is read
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: No table

- **WHEN** `site/live` names the credential `CLOUDFLARE_SITES`, and the landed policy holds no `[secrets]`
- **THEN** the apply is refused naming `site/live`, `[secrets]` and `timber init`, the target is asked no desired, current, apply or report, and the kept address is not asked for

#### Scenario: Another installation reads a key

- **WHEN** the landed policy holds no `[secrets]`, `github`, a GitHub release run by `github-actions`, is applied, and `live` beside it names a key
- **THEN** `github` is applied, and an apply of `live` is refused

#### Scenario: No table and no key

- **WHEN** the landed policy holds no `[secrets]`, and the target names no credential
- **THEN** the apply goes on, and nothing is refused

### Requirement: Apply reads `[secrets]` at the landed head alone

Apply SHALL take the address of an installation's place and its sign-in
from the policy at the branch's landed head, whatever the judging revision
of the version applied says
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: Another store at the judging revision

- **WHEN** the version's judging revision names the store `vault://a.acme.dev/kv`, and the landed head names `vault://b.acme.dev/kv`, the kept address
- **THEN** the credentials are read from `vault://b.acme.dev/kv`

#### Scenario: A misspelled key of an older table

- **WHEN** the judging revision's `[secrets]` holds `stroe`, and the landed head's reads
- **THEN** the version is applied, and the answer names `stroe` among the keys left out

### Requirement: Apply reads each setting that names an output at the judging revision

Where the judging revision of the version applied declares the
installation with the target the landed head gives it, the core SHALL
hand the target each setting that names an output as that revision gives
it, and each other setting as the head gives it. The judging revision is
the one the version's landing names, or the version's own where it names
none (`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`).

#### Scenario: A landing that adds a file to a GitHub release

- **WHEN** a landing adds the output `app-arm64.tar.gz` and names it among the files that `github` of `app` attaches, beside `app-x64.tar.gz`, the landing's judging revision names `app-x64.tar.gz` alone, and the landing's version is applied to `github`
- **THEN** the target is handed `app-x64.tar.gz` alone, and the release is made

#### Scenario: One output's name

- **WHEN** `live` of `site` names `archive = "site.tar.gz"` at the judging revision and `archive = "pages.tar.gz"` at the head, both with `cloudflare_workers`
- **THEN** the target is handed the archive `site.tar.gz`

#### Scenario: A setting the judging revision leaves to its default

- **WHEN** `live` of `site` names no `archive` at the judging revision and `archive = "pages.tar.gz"` at the head
- **THEN** the target is handed no `archive`, and reads its default, `site.tar.gz`

#### Scenario: Each other setting at the head

- **WHEN** `production` of `dashboards` names the dataset `old` and the dashboards `overview` at the judging revision, and the dataset `new` and the dashboards `overview` and `queue` at the head
- **THEN** the target is handed the dataset `new` and the dashboards `overview`

#### Scenario: A landing that names no judging revision

- **WHEN** the version's landing names no judging revision, and the head changes the list of `cache` of `flake` after that version's revision
- **THEN** the target is handed the list as the version's own revision gives it

#### Scenario: A target whose settings name no output

- **WHEN** the installation's target answers that no setting of it names an output
- **THEN** the policy's installations are asked at the landed head alone

### Requirement: Apply reads the output settings at the head where the judging revision has none

Where the judging revision declares no such installation of the
component, or declares it with another target, the core SHALL hand the
target the settings that name outputs as the landed head gives them. A
setting that the target requires, and that the judging revision's table
does not give, SHALL be read at the head too.

#### Scenario: An installation that a landing adds

- **WHEN** a landing adds the installation `docs` of `site`, whose judging revision does not declare it, and `docs` is applied
- **THEN** the target is handed the archive as the head gives it

#### Scenario: Another target at the judging revision

- **WHEN** the judging revision declares `live` of `site` with `alchemy`, and the head declares it with `cloudflare_workers`
- **THEN** every setting is handed as the head gives it

#### Scenario: No policy file at the judging revision

- **WHEN** the judging revision holds no policy file
- **THEN** every setting is handed as the head gives it

#### Scenario: A required setting that is renamed

- **WHEN** the head's target requires `files`, the head names `files = ["app.tar.gz"]`, and the judging revision's table names `assets = ["app.tar.gz"]` and no `files`
- **THEN** the target is handed `files = ["app.tar.gz"]` and no `assets`

### Requirement: Output settings that cannot be read stop the apply

Where the policy at the judging revision cannot be read, or gives an
output setting that the head's target cannot read, apply SHALL answer
unreadable, naming that revision, with the policy's or the target's words
(58, 59). It SHALL not read the setting at the head in its place, and the
target SHALL be asked for no desired, current, report or apply.

#### Scenario: A judging revision whose policy cannot be read

- **WHEN** the policy answers the installations at the judging revision unreadable
- **THEN** apply answers unreadable with those words, and the target is asked to apply nothing

#### Scenario: A value of another form

- **WHEN** the judging revision's table gives an output setting a value that the head's target cannot read
- **THEN** apply answers unreadable naming the installation, the setting and the judging revision, and the target is asked to apply nothing

### Requirement: Apply answers absent where the version lacks an output its settings name

Before the target is handed the version, the core SHALL find in the
version's index the file of each output that the settings name. Where the
index holds none, apply SHALL answer absent, naming the output, the
version, the installation, the setting and the revision the setting was
read at, and the target SHALL be asked to apply nothing (42,
`a-github-release-target-runs-gh-with-a-token-read-at-use@6911c2c07610`).

#### Scenario: An added installation ahead of its output

- **WHEN** a landing adds the output `docs.tar.gz` and the installation `docs` that names it, and `docs` is applied while its channel's head is a version without that output
- **THEN** apply answers absent naming `docs.tar.gz`, the version, `docs` and the landed head, and the target is asked to apply nothing

#### Scenario: A release that attaches no file

- **WHEN** a GitHub release's list of files is empty
- **THEN** apply answers no absence for it, and the target is asked to apply

#### Scenario: An installation that runs the version already

- **WHEN** the target's current answers the version's index, and the settings, read at the head, name an output the version lacks
- **THEN** apply answers that the installation runs that version, as before, and not absent

### Requirement: An acceptance landed after a move stops no apply

An apply SHALL ask the version at its channel's head no claim that
`[acceptance]` adds in a landing after the version's own
(`each-check-of-a-move-works-out-the-acceptance`).

#### Scenario: A check added after the move

- **WHEN** `stable` moved to `0.2.0`, and the branch then lands a revision whose `[acceptance]` adds a verdict `0.2.0` lacks
- **THEN** an apply of an installation on `stable` hands the target `0.2.0`

### Requirement: The version that an apply hands over carries its issues

The verified version that an apply hands its target and each tool SHALL carry
the version's issues (`version-issues`), or the answer given in their place
where its commits cannot be read. That answer SHALL stop no apply by itself. A
publish, a promotion and a follow SHALL read no issue.

#### Scenario: Issues handed over

- **WHEN** an apply hands over `1.2.0`, whose commits name `SHOP-142`
- **THEN** the target and each tool are handed the version with `SHOP-142`

#### Scenario: A commit that the history lacks

- **WHEN** the history lacks a commit of `1.2.0`
- **THEN** the target is handed the version with that unread answer, and is asked to apply it

### Requirement: The refusal of a key's place is held word for word

A test SHALL hold the whole sentence of each refusal that an apply gives
where it cannot tell the place of a key: the policy holds no `[secrets]`, no
address is kept, or the kept one is another. It SHALL hold each for an
installation that `github-actions` runs and for one that a host applies, as
the command line prints it.

#### Scenario: No store, in a job

- **WHEN** `web/live`, run by `ci = "github-actions"`, reads a key, and the policy holds no `[secrets]`
- **THEN** `timber apply` and `timber check` each say "web/live reads a key, and the policy holds no [secrets], which says where its keys are: write [secrets] with store, their address, and sign_in, the names of what opens it, land it, and run timber init on a machine that is signed in to GitHub"

#### Scenario: No store, on a host

- **WHEN** `web/live`, run by a kind, reads a key, and the policy holds no `[secrets]`
- **THEN** `timber apply` and `timber check` each say the same sentence, ending "and run timber init on the machine that applies it"

#### Scenario: None kept, in a job

- **WHEN** the policy gives `web/live`, run by `ci = "github-actions"`, the address `vault://b/web-live`, and none is kept
- **THEN** the apply says "the policy says that the keys of web/live are at vault://b/web-live, and GitHub keeps none for it: check that address, and run timber init on a machine that is signed in to GitHub, which keeps it"

#### Scenario: Another kept, in a job

- **WHEN** the same installation has `vault://a/web-live` kept for it
- **THEN** the apply says "the policy says that the keys of web/live are at vault://b/web-live, and the one kept where it runs is vault://a/web-live: check that address, and run timber init on a machine that is signed in to GitHub, which keeps it"

#### Scenario: None kept, on a host

- **WHEN** a kind runs `web/live`, the policy gives it `vault://b/web-live`, and none is kept
- **THEN** the apply says "the policy says that the keys of web/live are at vault://b/web-live, and this machine keeps none for it: check that address, and run timber init on this machine, which keeps it"

### Requirement: Apply runs a person's move only once it counts for good

Where the head of the installation's channel is a person's move, apply
SHALL hand its target the version only once the move counts for good, and
SHALL otherwise refuse naming the move and why, before the target is
asked anything, and record the refusal
(`a-release-moves-only-on-a-yes-that-counts-for-good`).

#### Scenario: Applied once the head is in the ledger

- **WHEN** `stable`'s head is `casey`'s move, an apply was refused while it waited, a head that holds it then enters the ledger, and the installation is applied again
- **THEN** the target is handed the head's version, and the answer names the ledger's entry

#### Scenario: Refused while it waits

- **WHEN** the same apply runs before that head is in the ledger
- **THEN** it is refused naming the move and the store's head it waits for, the target is asked nothing, and the drive store holds the refusal

### Requirement: An apply hands over the version's proof

Once it knows what the installation runs and which move its deploy tool last took, and before it asks a person or tells
a tool that the deploy starts, an apply SHALL gather the version's proof
(`version-proof`) from the version's store and from the chain whose head it
judged. The verified version that it hands its target and each tool SHALL carry
that proof. An apply that hands nothing over SHALL gather none.

#### Scenario: The proof handed over

- **WHEN** `production` runs `1.1.0`, and an apply hands over `1.2.0`
- **THEN** the target and each tool are handed the version with its index, its claims, and the moves to `1.1.0` and `1.2.0`

#### Scenario: The version runs already

- **WHEN** the installation runs the head's index already, and its target keeps no moves
- **THEN** the store is asked for no bytes of the index, and nothing is handed over

#### Scenario: A move appended while a person decides

- **WHEN** the channel is moved again after the proof was gathered
- **THEN** no version is handed over with a proof that lacks its own move or holds a later one

### Requirement: A proof that cannot be read stops no apply by itself

Where a part of the proof cannot be read, the verified version SHALL carry that
answer in the proof's place, whole, and never a proof that lacks the part. The
answer SHALL stop no apply by itself: each target and each tool that needs the
proof judges it (`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A target that needs no proof

- **WHEN** the index's bytes cannot be read a second time, and the installation's target is timber's own for Dash0
- **THEN** the target is handed the version with that unread answer, and is asked to apply it

### Requirement: An apply hands over every move of the channel

The verified version that an apply hands its target SHALL carry, beside its
proof, every move of the installation's channel under the address that the last
one names, oldest first, up to and including the move that the apply judged,
whatever the installation runs. The proof's own moves SHALL stay as
`version-proof` gives them.

#### Scenario: Three moves, and the second runs

- **WHEN** a channel moved to `1.0.0`, `1.1.0` and `1.2.0`, and an installation that runs `1.1.0` applies `1.2.0`
- **THEN** the target is handed the three moves, and the proof holds the last two

### Requirement: A target that keeps the moves is handed the version that runs

Where the target's `current` answers the head and the target says that it keeps
the version's moves, the core SHALL gather the proof and hand the target the
version to bring them up to date, with no apply and no tool told. What stops the
target SHALL stand in its report's place in the answer, and no report SHALL be
signed.

#### Scenario: A way back that no apply followed

- **WHEN** a release's table names `proof = true`, its version runs, and the channel moved away and back since its last apply
- **THEN** the target is handed the version with every move, no apply is asked, and the answer says that the version runs already

#### Scenario: A target that cannot

- **WHEN** the target answers unreadable with words of its own
- **THEN** the apply's answer holds those words where the target's report stands, no report is signed, and no tool is told of a deploy

#### Scenario: Any other target

- **WHEN** the target keeps no moves, and its version runs already
- **THEN** the store is asked for no bytes of the index, and nothing is handed over
