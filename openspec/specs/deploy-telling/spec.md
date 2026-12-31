# deploy-telling Specification

## Purpose
Says how an apply tells each tool that a repository turned on of a deploy: when, with what words and what key, for how long, and that a tool which takes nothing changes no deploy.

## Requirements

### Requirement: The machine that makes a deploy tells each tool of it

`timber apply` SHALL tell each integration that is on, and whose
`deployments` takes the installation, that its deploy started, succeeded or
failed, wherever the apply runs. An apply of a release SHALL tell no tool,
and neither SHALL a publish or a follow, since none is a deploy
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@9fecc35b2274`).

#### Scenario: A deploy that a host makes

- **WHEN** `[integrations.tracker]` names `deployments = true`, and an apply on a host deploys `1.2.0` to `site/production`
- **THEN** `tracker` is told `started` and then `succeeded` of `1.2.0` on `site/production`

#### Scenario: An installation that only leaves out

- **WHEN** `[integrations.tracker]` names `deployments = { only = ["site/production"] }`, and an apply deploys to `site/staging`
- **THEN** `tracker` is told nothing

#### Scenario: A release

- **WHEN** `[integrations.github]` names `deployments = true` and holds `releases.cli`, and an apply of `cli/github` makes a release
- **THEN** no tool is told of it

### Requirement: The landed head names the tools that a deploy tells

An apply SHALL read each tool that it tells, with its definition and the name
of its key, at the default branch's landed head alone, and SHALL take none of
them from the version's judging revision or from the checkout's own file. So
no branch sends a tool's key or a deploy's news to another server
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@9fecc35b2274`,
`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A branch names another tool

- **WHEN** the landed head turns on `tracker` with the credential `TRACKER`, the version's judging revision names another program and the credential `OTHER` for `tracker`, and the checkout's own file turns on `chat` in its place
- **THEN** the apply tells `tracker` alone, by the landed head's program, with the key `TRACKER`, and reads no `OTHER`

### Requirement: A deploy starts once its version is judged

An apply SHALL tell `started` after the head's move and its version are
judged and the apply's keys are read, just before the target is asked to
apply. An apply that is refused before its version is judged SHALL tell no
tool, since it knows no version that it may name
(`a-reconciler-verifies-before-every-apply`).

#### Scenario: Started before the target

- **WHEN** an apply deploys `1.2.0`
- **THEN** each tool is told `started` before the target's apply is asked

#### Scenario: A move that a stolen key signed

- **WHEN** the head's move is refused for its signer
- **THEN** no tool is told anything

### Requirement: A deploy succeeded once its report is recorded

An apply SHALL tell `succeeded` once it signed its report and the drive store
recorded it, whether or not the store then takes the attach. An apply that
finds the version running and its report recorded SHALL tell nothing. One
that finds the version running and records a report that was missing SHALL
tell `succeeded`
(`timbers-forge-entry-names-the-version-it-applied@d6d3ced141a1`,
`timber-records-a-report-before-it-attaches-it@138b591e69d1`).

#### Scenario: After the report

- **WHEN** an apply deploys `1.2.0` and signs its report
- **THEN** each tool is told `succeeded` after the report is signed and recorded

#### Scenario: Applied again

- **WHEN** the installation runs the head already, and its newest report names it
- **THEN** no tool is told anything

#### Scenario: A report made again

- **WHEN** the installation runs the head already, no report names it, and the apply signs one
- **THEN** each tool is told `succeeded` and no `started`

#### Scenario: A report that the store refuses

- **WHEN** an apply deploys `1.2.0` and records its report, and the store refuses the attach
- **THEN** each tool is told `started` and `succeeded`, once each, and the apply's answer holds the store's words

#### Scenario: A recorded report attached later

- **WHEN** the store refused the attach of a recorded report, and the next apply finds the version running and attaches that report
- **THEN** no tool is told anything, and no second report is signed

### Requirement: A deploy that is refused or fails is told as failed

Once its version is judged, an apply that is refused or fails, or that
deploys and records no report, SHALL tell `failed` with why. An apply that
finds the version running SHALL tell no `failed`.

#### Scenario: A target that fails

- **WHEN** the target's apply answers unreadable with `no such stage` and further lines
- **THEN** each tool is told `failed` with `the target's apply did not finish (site/production)`, and the apply's answer is the target's, verbatim

#### Scenario: An apply's key that is missing

- **WHEN** the version is judged, and a key that the target names is not in the installation's place
- **THEN** each tool is told `failed` and no `started`, with `the read of the deploy's keys did not finish (site/production)`

#### Scenario: No report recorded

- **WHEN** the target's apply ends, and its report names another index, or the drive store refuses to record the signed report
- **THEN** each tool is told `failed` with `the deploy ended with no recorded report (site/production)`

#### Scenario: The version's store does not open again

- **WHEN** the version is judged, and its store refuses to be opened after
- **THEN** each tool is told `failed` and no `started`, with `the read of the version's store was refused (site/production)`, and the target is asked nothing

### Requirement: Why a deploy failed is a line of timber's own

The line that is told with `failed` SHALL be one of a closed list, in
timber's own words, and the same for each tool. It SHALL name the step that
failed and how it ended, or that no report was recorded, and the installation.
It SHALL hold no command, path, address or word of a program, and no control
character (`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`).

#### Scenario: A target that prints its key

- **WHEN** a target's program is handed a key by value or by path, and prints it on the first line of its standard error, plain and in base64, and exits 3
- **THEN** each tool is told `the target's apply ended with exit code 3 (site/production)`, and no variable of a tool's program and no request to GitHub holds the key in either form

#### Scenario: A program's words that move a terminal

- **WHEN** the first line of the target's answer holds a carriage return and a terminal's escape codes
- **THEN** the line that each tool is told holds none of them

### Requirement: Each step and each end of a failed deploy has its name

The line SHALL name a step and an end from these lists. The steps are:

- the read of the version's store
- the read of the target's settings
- the check of the channel's version
- the read of the deploy's keys
- the check of the version's files
- the target's apply

The ends of a step are:

- its program's exit code
- its time limit, in seconds
- refused
- something missing
- not finished, for any other

#### Scenario: Each end of a step

- **WHEN** a step ends by an exit code, by its time limit, refused, with something missing or not finished
- **THEN** its line names the step and that end, whatever the answer holds

### Requirement: The apply's own answer keeps the target's words

The apply's answer SHALL stay as its source gave it, word for word, in the
output of the run, and `TIMBER_RUN` and the log address on GitHub SHALL lead
to that run where it has an address
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: The words of a target that failed

- **WHEN** a job's deploy fails, and the target's program said why on its standard error
- **THEN** the output of the run holds its words unchanged, and `TIMBER_RUN` is the address of that run

### Requirement: No tool decides anything

What a tool answers SHALL change neither the version deployed, the apply's
answer, its exit, its report nor any channel. timber SHALL read nothing that
a tool holds to decide what to deploy
(`a-forges-entry-of-a-deploy-decides-nothing`).

#### Scenario: A tool that is down

- **WHEN** `tracker` takes nothing, and an apply deploys `1.2.0`
- **THEN** `1.2.0` is deployed, its report is signed, and the answer and the exit are those of an apply that no tool is told of

#### Scenario: A publish with a tool that is down

- **WHEN** `tracker` is on for deploys and is down, and a version is published
- **THEN** `tracker` is asked nothing, and the publish answers as it does with no integration

### Requirement: timber tries for a minute to tell a tool of a state

timber SHALL try for one minute to tell a tool of one state, trying again
after a try that failed. A try that still runs when the minute ends SHALL be
ended, with each process that it started. A state that the tool never took
SHALL not be sent by a later run, and SHALL not stop the next state.

#### Scenario: Taken at the second try

- **WHEN** a tool's program exits 1 and then 0
- **THEN** the program is run twice for that state, and nothing is named as untold

#### Scenario: A program that hangs

- **WHEN** a tool's program does not end
- **THEN** it is ended when the minute is over, and the apply goes on

#### Scenario: The state after one that was not taken

- **WHEN** a tool never took `started`, and the deploy succeeds
- **THEN** the tool is told `succeeded`

### Requirement: The version's files are read before the tool's minute

Before a tool's program is told a state other than `inactive`, timber SHALL
read the version's files for it, in a minute of their own that ends before the tool's minute begins. A
read that failed SHALL be tried again within that minute, and one that still
runs when the minute ends SHALL be ended, with nothing of it left running
after the command. The program SHALL then not be run for that state.

#### Scenario: Files that take 40 seconds

- **WHEN** the read of the version's files takes 40 seconds, and the tool is up
- **THEN** its program is run with the whole of its own minute

#### Scenario: Files that take longer than a minute

- **WHEN** the version's store answers nothing for longer than a minute
- **THEN** the read is ended when its minute is over, the program is not run, and the run says that the tool was told nothing of this state, since the version's files were not read in a minute

### Requirement: Files that were read serve each later state

The version's files are the same for each state of one apply. So files that
were read SHALL be kept for its later states, and a state SHALL read them
again only where no state before it had them.

#### Scenario: Files read for the first state

- **WHEN** the files were read for `started`, and the deploy succeeds
- **THEN** the program finds the same files for `succeeded`, and the store is not asked again

#### Scenario: The state after files that were not read

- **WHEN** the files were not read for `started`, and the deploy succeeds
- **THEN** the files are read again in a new minute, and the tool is told `succeeded` where they are read

### Requirement: Tools are told one after another

An apply SHALL tell its tools of a state one after another, in the order of
their integrations' names. The reading of the files and the telling SHALL
hold the apply for two minutes at most for each tool and state, and for one
minute where the tool is told by no program. So two tools SHALL hold it for
four minutes at most for one state.

#### Scenario: Two tools that hang

- **WHEN** `chat` and `tracker` are on, the files take a whole minute for each, and neither program ends
- **THEN** the target's apply is asked four minutes after the first tool's turn began, and `succeeded`, whose files are there, holds the apply for two minutes more

### Requirement: The run names what a tool never took

Where a tool did not take a state, the apply SHALL hand its binding the
integration, the installation, the version, the state and the tool's last
words, to be shown in the run's output. The value of a key SHALL be in none
of them (`timber-keeps-no-credential`). Where a tool took `started` and not
how the deploy ended, the run SHALL say that the tool still shows the deploy
as started, since no later state corrects it.

#### Scenario: Two states not taken

- **WHEN** `tracker` takes neither state of a deploy of `1.2.0` to `site/production`, answering `503`
- **THEN** two are named, `started` and `succeeded`, each with `tracker`, `site/production`, `1.2.0` and `503`

#### Scenario: The end alone not taken

- **WHEN** `tracker` takes `started`, and answers `503` to how the deploy ended
- **THEN** the run names that state with `503`, and says that `tracker` still shows the deploy as started

### Requirement: A tool's words hold no key and no line of it of eight characters or more

timber SHALL take the text of a tool's key out of the tool's last words, the
whole of it and each of its lines of eight characters or more
(`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`). A line of
seven characters or fewer can hold the end of a key, and SHALL stay, since a
text so short is found in common words.

#### Scenario: A key of three lines

- **WHEN** the tool's key is a private key of three lines, and its program fails with the second line on its standard error
- **THEN** the run's output names what was not told, and holds no line of the key

#### Scenario: A short last line

- **WHEN** the last line of that key is `end`, and its program fails with `bad key: end`
- **THEN** the run's output holds `bad key: end`

### Requirement: The key that tells a tool is no key of the deploy

timber SHALL read the key that an integration's `credential` names from the
place of the installation that it deploys, apart from the apply's keys. The
report SHALL hold no fingerprint of it, and the target SHALL not be handed
it. The key SHALL reach the telling alone
(`a-repository-names-once-where-its-deploys-keys-are`).

#### Scenario: A report that names the apply's keys alone

- **WHEN** the target names `CF_PRODUCTION`, `[integrations.tracker]` names `credential = "TRACKER"`, and the deploy succeeds
- **THEN** the report names `CF_PRODUCTION` and no `TRACKER`, and the target is handed no `TRACKER`

### Requirement: A missing key stops the telling alone

Where a tool needs a key, and the integration's table names no
`credential`, the policy names no `[secrets]`, the place's address is not
the one kept, or the place does not hold the key, the apply SHALL go on and
SHALL not tell that tool. It SHALL name once what is missing. A tool that is
told nothing of the deploy whatever its key SHALL be named for that alone,
with no key read.

#### Scenario: Not in the place

- **WHEN** `[integrations.tracker]` names `credential = "TRACKER"`, and the place of `site-production` holds no `TRACKER`
- **THEN** the deploy succeeds, `tracker` is asked nothing, and the run names `tracker` and `TRACKER` once

#### Scenario: Not in the table

- **WHEN** the definition of `tracker` names a `credential`, and `[integrations.tracker]` names none
- **THEN** the deploy succeeds, and the run names `[integrations.tracker]` and `credential`

### Requirement: A tool's program gets the deploy in variables

A tell's program SHALL be run as written, with no shell and no terminal. It SHALL see what an apply's run sees, of the host's the few and
those that `pass_env` of its integration's table names, and `TIMBER_DRIVE`,
`TIMBER_INSTALLATION` as `<component>/<installation>`, `TIMBER_CHANNEL`,
`TIMBER_STATE` as `started`, `succeeded`, `failed` or `inactive`, `TIMBER_ADDRESS`,
`TIMBER_RUN`, the address of the run, and `TIMBER_WHY`, why it failed. One
that has no value SHALL be unset.

#### Scenario: A deploy that succeeded in a job

- **WHEN** a job of GitHub Actions deploys `1.2.0` of `site`, whose channel is `stable`, to `production` at `https://acme.example`
- **THEN** the program sees `TIMBER_VERSION=1.2.0`, `TIMBER_INSTALLATION=site/production`, `TIMBER_CHANNEL=stable`, `TIMBER_STATE=succeeded`, `TIMBER_ADDRESS=https://acme.example`, the drive, and in `TIMBER_RUN` the address of that job's run

#### Scenario: A variable that the integration names

- **WHEN** `[integrations.tracker]` names `pass_env = ["TRACKER_SITE"]`, and timber runs with `TRACKER_SITE` and `TRACKER_REGION` set
- **THEN** the program sees `TRACKER_SITE` and no `TRACKER_REGION`

#### Scenario: A host with no address to give

- **WHEN** a host deploys to an installation that names no `address`, and `TIMBER_RUN` is set where timber runs
- **THEN** the program sees no `TIMBER_ADDRESS`, no `TIMBER_RUN` and no `TIMBER_WHY`

#### Scenario: A repository with no component

- **WHEN** the file declares no component, and an apply deploys to `production`
- **THEN** the program sees `TIMBER_INSTALLATION=repository/production`

#### Scenario: Braces in an argument

- **WHEN** a tell names `program = ["tracker", "{{version}}"]`
- **THEN** the program is given `{{version}}` as written

### Requirement: A tool's program of a bolt's version sees no credential of the policy

For a version that a bolt wrote, neither a tell's program nor the git that writes
its folder SHALL see a variable of the name of a credential that the policy
names, whoever names it in `pass_env` (`timber-keeps-no-credential`).

#### Scenario: A preview that a tool is told of

- **WHEN** `flake` names the credential `FLAKE_RELEASES`, `[integrations.tracker]` names `pass_env = ["TRACKER_SITE", "FLAKE_RELEASES"]`, both are set, and the preview of `bolt/x` is deployed
- **THEN** the program sees `TRACKER_SITE` and no `FLAKE_RELEASES`

### Requirement: A tool's program runs in the version's folder

A tell's program SHALL run in a worktree at the revision that the index of the
version deployed names, at each state, `inactive` among them, and never in the
checkout. It SHALL be made before the program's first run and removed once the
tool is told. Where the version names no revision, or no worktree can be made,
the program SHALL NOT be run, and the run SHALL say why; the deploy goes on.

#### Scenario: A checkout at a later commit

- **WHEN** the version is of `r2`, the checkout is at `r3`, whose `tracker.sh` is another, and an apply deploys the version
- **THEN** `tracker` is told by the `tracker.sh` of `r2`, and the checkout stays as it is

#### Scenario: A version with no revision

- **WHEN** the index of the version names no revision
- **THEN** the program is not run, the run names `tracker` and the index, and the deploy succeeds

### Requirement: A tell's program that finds no file is said with what its folder holds

Where a tell's program failed and said that a file or a package is not there, or a
script of the version's folder cannot start, what the run says SHALL hold after the
last words that the folder holds what git tracks alone: no installed package, and no
file that git ignores. It SHALL claim no cause. Any other failure SHALL be said
without it.

#### Scenario: A package that a tell imports

- **WHEN** `tracker.ts` imports the package `left-pad`, which the checkout has installed, and fails since the version's folder has none
- **THEN** the run says that `tracker` was not told, its last words, and that no installed package is in the folder

#### Scenario: A service that is down

- **WHEN** `tracker.sh` fails, and its last words are `503`, which the service answered
- **THEN** the run says that `tracker` was not told, and `503`, and nothing of the folder

### Requirement: A tool's program gets the version's issues

A tell's program SHALL see `TIMBER_ISSUES`, the keys of the version's issues
(`version-issues`) in order with one space between them. It SHALL be unset
where the version has none. Where the version's commits cannot be read, it
SHALL be unset, the program SHALL be run, and the run SHALL say once that the
tool was told no issues, naming why.

#### Scenario: Two issues

- **WHEN** an apply deploys `1.2.0`, whose commits name `SHOP-142` and `SHOP-9`
- **THEN** the program sees `TIMBER_ISSUES=SHOP-9 SHOP-142` at each state

#### Scenario: No issue

- **WHEN** the version's commits name none, and `TIMBER_ISSUES` is set where timber runs
- **THEN** the program sees no `TIMBER_ISSUES`

#### Scenario: Commits that cannot be read

- **WHEN** the history lacks a commit of the version
- **THEN** the program is run for `started` and `succeeded` with no `TIMBER_ISSUES`, and the run names that commit once

### Requirement: A tool's program is told that the version before is inactive

After it told `succeeded`, and only then, an apply SHALL tell each tool that a
repository's own program tells `inactive` for the version before: the one that
the newest counted report before its own names, among those of the same
installation and channel. Where there is none, or it names the version
deployed, it SHALL tell no `inactive`
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@2e9ed38abb8b`).

#### Scenario: A newer version

- **WHEN** `site/production` runs `1.1.0` from `stable` with its report recorded, and an apply deploys `1.2.0`
- **THEN** `tracker` is told `started` and `succeeded` of `1.2.0`, and then `inactive` of `1.1.0`

#### Scenario: A move back

- **WHEN** `stable` moves back from `1.2.0` to `1.1.0`, and an apply deploys it
- **THEN** `tracker` is told `succeeded` of `1.1.0`, and then `inactive` of `1.2.0`

#### Scenario: The same version applied again

- **WHEN** `site/production` runs `1.2.0` with its report recorded, and an apply runs again, or deploys `1.2.0` again
- **THEN** no tool is told `inactive`

#### Scenario: A first deploy

- **WHEN** no counted report of `site/production` on `stable` is recorded, and an apply deploys `1.2.0`
- **THEN** `tracker` is told `started` and `succeeded` alone

#### Scenario: A deploy that fails

- **WHEN** `1.1.0` runs, the deploy of `1.2.0` fails, and the next apply deploys it
- **THEN** the first apply tells no `inactive`, and the second tells it of `1.1.0`

#### Scenario: Another channel

- **WHEN** the newest report of `site/production` is of a version from `beta`, and an apply deploys the first version from `stable`
- **THEN** no tool is told `inactive`

#### Scenario: A tool that timber's own code tells

- **WHEN** `github` and `jira` are told of a deploy by timber's own code, and a version ran before
- **THEN** neither is told `inactive`, and the run says nothing of it

### Requirement: The state inactive names the version before

At `inactive` the program SHALL see `TIMBER_VERSION`, `TIMBER_TAG`,
`TIMBER_INDEX` and `TIMBER_ISSUES` of the version before, and nothing of the
new version. It SHALL see no `TIMBER_FILES` and no `TIMBER_PROOF`, and timber
SHALL read no file and no proof of that version. The other variables SHALL be as at `succeeded`.

#### Scenario: The version before, in variables

- **WHEN** `1.2.0` succeeded on `site/production` after `1.1.0`, whose commits name `SHOP-9`
- **THEN** the program sees `TIMBER_STATE=inactive`, `TIMBER_VERSION=1.1.0`, `TIMBER_TAG=site-v1.1.0`, the index of `1.1.0`, `TIMBER_ISSUES=SHOP-9` and `TIMBER_INSTALLATION=site/production`, no `TIMBER_PROOF`, and no variable holds `1.2.0`

#### Scenario: Commits of the version before that cannot be read

- **WHEN** the history lacks a commit of `1.1.0`
- **THEN** the program is run for `inactive` with no `TIMBER_ISSUES`, and the run says once that the tool was told no issues of `1.1.0`

### Requirement: An inactive that was not told changes no deploy

A tool that does not take `inactive` SHALL be tried for its minute and named
in the run's output with the version before, as for any other state. Where the
version before cannot be read, the program SHALL not be run for `inactive`,
and the run SHALL say so once for each such tool, with why. Neither SHALL
change the apply's answer or its exit.

#### Scenario: Not taken

- **WHEN** `tracker` takes `started` and `succeeded`, and answers `503` to `inactive`
- **THEN** the run names `tracker`, `site/production`, `1.1.0`, `inactive` and `503`, does not say that `tracker` still shows the deploy as started, and exits as it would

#### Scenario: Reports that cannot be read

- **WHEN** `1.2.0` succeeded, and the drive store does not answer the installation's reports
- **THEN** `tracker` is told no `inactive`, and the run says that it was not told which version `1.2.0` replaced, with the drive store's words

### Requirement: A tool's program gets the version's proof

At `started`, `succeeded` and `failed` a tell's program SHALL see
`TIMBER_PROOF`, the path of a file with the proof that the deploy's version
carries (`version-proof`). The file SHALL be the same for each of those states,
and SHALL be removed once the tool is told the last one. timber SHALL ask the
store nothing for it.

#### Scenario: The proof at each state

- **WHEN** an apply deploys `1.2.0`, and it succeeds
- **THEN** the program sees at `started` and at `succeeded` one path in `TIMBER_PROOF`, whose file holds the index of `1.2.0`, and the file is gone once the apply ends

### Requirement: A tool is told of a deploy that has no proof

Where the version carries an unread answer in its proof's place, or the apply
ended before it gathered one, `TIMBER_PROOF` SHALL be unset and the program
SHALL be run. For an unread answer the run SHALL say once that the tool was
given no proof, naming why.

#### Scenario: A proof that cannot be read

- **WHEN** the proof of `1.2.0` cannot be read, `TIMBER_PROOF` is set where timber runs, and a target that needs no proof deploys it
- **THEN** the program is run for `started` and `succeeded` with no `TIMBER_PROOF`, and the run says once why

#### Scenario: An apply that ended before the proof

- **WHEN** the installation's credential cannot be read, so the apply ends before it gathers the proof
- **THEN** the program is run for `failed` with no `TIMBER_PROOF`
