# policy-check Specification

## Purpose
`timber check`: a checkout read offline and with no key, and refused,
before a merge, for each thing in its `.config/timber.toml` that an apply
would refuse, and for each rule of a release that timber owns and the
checkout breaks.

## Requirements

### Requirement: timber check reads the checkout alone

`timber check` SHALL read, from the working tree that holds its folder,
`.config/timber.toml`, each root's file that it names, `.config/sluice.toml`,
moon's own files where a rule rests on them, and workflows, and from git's copy
of the remote the default branch. It SHALL govern no act
(`the-policy-is-read-from-a-landed-revision`), read no bindings file, open no
key, credential or store, reach no network and run no program
(`a-plugins-check-is-a-program-that-its-project-pins-and-runs`).

#### Scenario: A host that binds nothing

- **WHEN** `timber check` runs in a checkout whose policy reads, with no bindings file, an empty `PATH` and a home folder that holds nothing
- **THEN** it exits 0, and the home folder holds nothing after

#### Scenario: An edit not yet committed

- **WHEN** the checkout's head holds a policy that reads, and the working tree's file names an installation with no `channel`
- **THEN** it refuses the installation, naming it

#### Scenario: A checkout with no policy

- **WHEN** the working tree holds no `.config/timber.toml`
- **THEN** it answers absent naming `.config/timber.toml`, and exits 4

### Requirement: timber check refuses each part of a policy that an apply reads

`timber check` SHALL read the policy's declarations, its channels and
installations, the claims that `[acceptance]` and each followed channel
require, its `[workflow]` and `[secrets]` tables and each installation's
target, and SHALL
refuse each part that cannot be read. It SHALL answer every part it
refuses, each once, and a part that is refused SHALL hide no other.

#### Scenario: A bad installation

- **WHEN** `[installations.web.live]` names `runs = { ci = "jenkins" }`
- **THEN** it refuses, naming `[installations.web.live]` and `runs.ci`

#### Scenario: A workflow table that cannot be read

- **WHEN** `[workflow]` names `action = "v1"`
- **THEN** it refuses, naming `[workflow]` and the full commit that `action` takes

#### Scenario: Two parts refused

- **WHEN** `[workflow]` names `action = "v1"`, and the installation `live` of `web` gives its target a setting that the adapter does not read
- **THEN** it answers two refusals, one naming `[workflow]` and one naming `live` and the setting

#### Scenario: A claim by a signer not named

- **WHEN** `[acceptance]` requires provenance by `laptop`, and the file names no signer `laptop`
- **THEN** it refuses, naming `[acceptance]` and `laptop`

### Requirement: timber check passes no policy that would be refused in force

`timber check` SHALL refuse as well each part that no apply reads and that
another command asks of the policy in force: the claims that `[layout]`,
`[upstream]` and each channel require, whether an installation follows the
channel or not, and the keeping time of `[cache]`. One run SHALL name each such
part, in the words that a read of the policy in force gives.

#### Scenario: A layout that requires a signer not named

- **WHEN** `[layout]` requires provenance by `laptop`, and the file names no signer `laptop`
- **THEN** it refuses, naming `[layout]` and `laptop`, and exits 3

#### Scenario: Upstream packages

- **WHEN** `[upstream]` requires provenance by `laptop`, and the file names no signer `laptop`
- **THEN** it refuses, naming `[upstream]` and `laptop`

#### Scenario: Two wrong channels that nothing follows

- **WHEN** `[channels.web.edge]` and `[channels.web.night]` each require provenance by `laptop`, whom the file does not name, and no installation follows either
- **THEN** it answers two refusals, one naming each channel's table

#### Scenario: A keeping time of two parts

- **WHEN** `[cache]` names `expire_after = "1h30m"`
- **THEN** it refuses, naming `expire_after` and `90m`

#### Scenario: Each wrong policy file of the reader's cases

- **WHEN** it runs over each wrong policy file that the policy's reader is tested with
- **THEN** it refuses each one that a read of the policy in force refuses, in the same words

### Requirement: timber check reads each target's settings by its adapter

`timber check` SHALL read each installation's target settings as the
adapter it names reads them: the repository's definition of that name,
else timber's own adapter. An adapter that neither gives SHALL be answered
absent naming it, since the check cannot judge its settings
(`a-gate-check-fails-what-it-cannot-read`).

#### Scenario: A setting the adapter does not read

- **WHEN** the installation `live` of `web` names `target.cloudflare_workers = { floder = "site" }`
- **THEN** it refuses, naming `floder`, `live` and `web`

#### Scenario: The repository's definition

- **WHEN** the file defines `[adapters.fly]` with no `apply`, and an installation names `target.fly`
- **THEN** it refuses, naming `[adapters.fly]` and `apply`

#### Scenario: An adapter that only a host defines

- **WHEN** an installation names `target.fly`, and neither the file nor timber defines `fly`
- **THEN** it answers absent naming `fly`, and exits 4

### Requirement: timber check refuses an installation that is applied and names no target

An installation that names `runs` and no `target` SHALL be answered
absent, naming the installation's target, as its apply answers it. One
that names neither SHALL pass, since nothing applies it.

#### Scenario: Runs with no target

- **WHEN** the installation `live` of `web` names `runs = { ci = "github-actions" }` and no `target`
- **THEN** it answers absent naming the target of `live` of `web`

#### Scenario: Neither runs nor a target

- **WHEN** the installation `staging` of `web` names `channel = "beta"` alone
- **THEN** it exits 0

### Requirement: timber check refuses an installation that reads a key where the policy holds no `[secrets]`

Where the policy holds no `[secrets]`, `timber check` SHALL refuse each
installation whose target names a key, whatever runs its apply and where
nothing does, in the words its apply gives
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`). A
GitHub release's credential in a job of `github-actions` is the job's own
token, and no key. It SHALL say nothing of the address that `timber init`
kept, which it does not read.

#### Scenario: A release in a job beside a site

- **WHEN** the policy holds no `[secrets]`, `github` is a GitHub release run by `ci = "github-actions"`, and `live` names a credential of `cloudflare_workers`
- **THEN** it refuses `live` alone, naming `[secrets]` and `timber init`

#### Scenario: A release that a host runs

- **WHEN** the policy holds no `[secrets]`, and `github`, a GitHub release with a credential, is run by a kind
- **THEN** it refuses `github`

#### Scenario: A provider with a session of its own

- **WHEN** `[secrets]` names a `store` and `sign_in = []`
- **THEN** nothing is refused for it

### Requirement: timber check refuses a preview at a place that is not its own

`timber check` SHALL refuse each preview that an apply would refuse for its
place, in the apply's words: at one place for every channel, at one that its
target's system does not take, or at another installation's. It SHALL judge a
pattern by channels that the pattern would make, and by each channel of it that
another installation follows.

#### Scenario: A stage of one name

- **WHEN** `preview` of `web` follows `alpha/*` with `target.alchemy = { stage = "preview" }`
- **THEN** it refuses, naming `web/preview`, the stage `preview` and `write {{channel_slug}} in its stage`, and exits 1

#### Scenario: The channel in the stage

- **WHEN** the same table says `stage = "preview-{{channel_slug}}"`
- **THEN** nothing is refused for it

#### Scenario: A stage that holds a slash

- **WHEN** the same table says `stage = "preview-{{channel}}"`
- **THEN** it refuses, naming the stage `preview-alpha/x`, that Alchemy takes no `/` there, and `write {{channel_slug}} in its stage`

#### Scenario: Another installation's Worker

- **WHEN** `live` follows `beta` with `folder = "site"`, and `preview` follows `alpha/x` with `folder = "./site/"`, both through `cloudflare_workers`
- **THEN** it refuses `preview`, naming `live` and the Worker

### Requirement: Each refusal of timber check is one the reader can act on

`timber check` SHALL print each refusal as the file it is of, `: `, and the
words that name the entry and why, `.config/timber.toml` for a part of the
policy. It SHALL exit 0 where it refuses nothing, and otherwise with the
exit of its worst answer, as each command exits. With `--json` it SHALL
print one document that holds each refusal in the form every command
prints one. Where it refuses nothing, it SHALL name each installation and
its adapter.

#### Scenario: A refusal printed

- **WHEN** `[installations.web.live]` names `runs = { ci = "jenkins" }`
- **THEN** a line of its output begins `.config/timber.toml: [installations.web.live]`, and it exits 3

#### Scenario: A policy that reads

- **WHEN** the policy declares the installation `live` of `web` through `cloudflare_workers`, and nothing in it is refused
- **THEN** it prints `live`, `web` and `cloudflare_workers`, and exits 0

#### Scenario: As JSON

- **WHEN** it runs with `--json` over a policy with two parts refused
- **THEN** it prints one JSON document whose two refusals each hold an `error` of the `kind` `unreadable`, with the entry's words

### Requirement: timber check warns where the remote's default branch is another than main

Where git's copy of the remote, `origin` or else the one remote, names another
default branch than `main`, and the repository holds `main`, `timber check`
SHALL warn that timber makes no version of `main`, naming that branch, what to
change and how to read the remote again. The warning SHALL refuse nothing and
change no exit. With no remote or no such answer it SHALL say nothing.

#### Scenario: A team that releases from main

- **WHEN** `refs/remotes/origin/HEAD` names `develop`, the repository holds `main`, and nothing in the policy is refused
- **THEN** it exits 0, and a line begins `warning: ` and names `develop`, `main` and `git remote set-head origin --auto`

#### Scenario: As JSON

- **WHEN** it runs there with `--json`
- **THEN** the document's `warnings` holds the same words, and its `refusals` is empty

#### Scenario: Nothing known of the remote

- **WHEN** the repository has no remote, or no `refs/remotes/origin/HEAD`
- **THEN** no line and no `warnings` says anything of it

#### Scenario: A repository with no main

- **WHEN** `refs/remotes/origin/HEAD` names `trunk`, and the repository holds no `main`
- **THEN** no line warns

### Requirement: timber check names each variable that a definition mentions and no run sees

Where a command line of a definition of the repository's mentions a variable, as
`$NAME`, `${NAME}` or `env.NAME`, that a run of it does not see, since not each
installation that deploys by it names it, `timber check` SHALL warn, naming the
definition, the variable and the `pass_env` line to write in the installation's
table, or, for the program of its tell, in the integration's. The warning SHALL refuse nothing and change no exit.

#### Scenario: A variable that nobody names

- **WHEN** `[adapters.fly]` runs `sh -c 'flyctl deploy --region $FLY_REGION'` and names no `pass_env`
- **THEN** it exits 0, and a line begins `warning: ` and holds `[adapters.fly]` and `pass_env = ["FLY_REGION"]`

#### Scenario: A variable of a tell

- **WHEN** the program of `[adapters.tracker.tells.deployment]` mentions `$TRACKER_SITE`, and `[integrations.tracker]` names no `pass_env`
- **THEN** a line holds `pass_env = ["TRACKER_SITE"]` and `[integrations.tracker]`

#### Scenario: A variable that a run sees

- **WHEN** a command line mentions `$HOME`, `$TIMBER_INDEX` and a variable that the definition's `env` sets
- **THEN** no line warns of them

### Requirement: timber check warns of an own adapter that names no state

A definition of the repository's own that deploys SHALL be warned of where it
names neither `state` nor `at_revision = true`, since what its program writes
beside itself goes away with the worktree of the deploy. The warning SHALL say to
name that folder in `state` where the program keeps its state there, and
`packages` where it needs installed ones. It SHALL refuse nothing.

#### Scenario: A definition that says nothing of its state

- **WHEN** `[adapters.fly]` names `apply` and neither `state` nor `at_revision`
- **THEN** timber check warns of `[adapters.fly]` naming `state`, and exits 0

#### Scenario: A definition that says where it runs

- **WHEN** `[adapters.fly]` names `at_revision = true`, or names `state`
- **THEN** timber check warns of neither

### Requirement: The task that runs timber check is the repository's own

A repository SHALL run `timber check` from a task that it writes itself.
`timber init` SHALL write no task, and no file but the workflow
(`a-plugins-check-is-a-program-that-its-project-pins-and-runs`).

#### Scenario: A repository set up

- **WHEN** `timber init actions` runs in a repository whose runner is moon
- **THEN** `.github/workflows/timber.yml` is the one file it writes

### Requirement: timber check refuses each rule of a release that a checkout breaks

`timber check` SHALL refuse each rule of a release below that the checkout
breaks, those on its other workflows only with `--strict-workflows`, each
break once, naming the file, the entry and the rule's claim.
A break SHALL hide no other and no refusal of the policy. A rule that rests
on a part that cannot be read SHALL be passed over, since that part's own
refusal stands
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

#### Scenario: A break printed

- **WHEN** the policy names `[build.outputs."web.tar.gz"] task = "web:dist"`, and the gate of `bolt/*` does not require `web:dist`
- **THEN** a line of its output begins `.config/sluice.toml: [branches."bolt/*"]`, names `web:dist`, `web.tar.gz` and `a-bolts-merge-builds-the-same-files-as-a-merge-into-main`, and it exits 1

#### Scenario: Two rules broken beside a bad installation

- **WHEN** it runs with `--strict-workflows`, `[installations.web.live]` names `runs = { ci = "jenkins" }`, `web.tar.gz` has no entry in `[build.outputs]`, and `pages.yml` runs `actions/deploy-pages`
- **THEN** it answers three refusals, and exits 3

#### Scenario: As JSON

- **WHEN** it runs with `--json` over a checkout that breaks one rule
- **THEN** the document's one refusal says refused, and gives `file`, `entry` and `claim`

### Requirement: timber.yml is the workflow that timber init actions writes

`.github/workflows/timber.yml` SHALL be refused, naming the first key that
differs, where it does not mean what `timber init actions --branch main`
writes from the checkout's policy
(`every-merge-and-each-deploy-runs-one-timber-workflow`). Comments and
layout SHALL not count. The step's input `registry` SHALL pass where it is
`${{ vars.TIMBER_REGISTRY }}`, since timber's action requires it.

#### Scenario: Comments of the repository's own

- **WHEN** `timber.yml` holds what `timber init actions` writes, with comments of its own and `registry: ${{ vars.TIMBER_REGISTRY }}`
- **THEN** nothing of it is refused

#### Scenario: A sign-in that changed

- **WHEN** `timber init actions` wrote `timber.yml` from a policy whose `sign_in` is `["access_token"]`, and the policy's `sign_in` is then `["service_account_token"]`
- **THEN** nothing is refused before the change, and after it `timber.yml` is refused, naming the job's `env`

#### Scenario: A second step

- **WHEN** the job `timber` holds a step `run: bun run build` after timber's action
- **THEN** it refuses, naming `.github/workflows/timber.yml` and `jobs.timber.steps[1]`

#### Scenario: An action the policy does not name

- **WHEN** the step names timber's action at a commit, and the policy names no `[workflow] action`
- **THEN** it refuses, naming the step's `uses`, that commit and the `boomdrivedev/timber-action@v1` that timber writes

### Requirement: A checkout that needs timber.yml holds it

A checkout with no `.github/workflows/timber.yml` SHALL be refused where its
policy names `github-actions` for its publish or an installation, or where a signer of
its policy is a workflow `timber.yml`
(`every-merge-and-each-deploy-runs-one-timber-workflow`).

#### Scenario: No timber.yml

- **WHEN** the installation `live` of `web` runs in `github-actions`, and the checkout holds no `timber.yml`
- **THEN** it refuses, naming `.github/workflows/timber.yml` and `timber init actions`

#### Scenario: A publish on GitHub

- **WHEN** `[publish]` names `github-actions`, no installation does, and the checkout holds no `timber.yml`
- **THEN** it refuses, naming `[publish]` and `timber init actions`

#### Scenario: A repository that GitHub Actions serves nothing of

- **WHEN** neither the publish nor an installation runs in `github-actions`, no signer is a workflow, and the checkout holds no `timber.yml`
- **THEN** nothing is refused for it

### Requirement: No other workflow publishes, deploys or builds a site by steps of its own

With `--strict-workflows`, a step of a workflow other than `timber.yml`
SHALL be refused, naming the workflow, the job and the step, where it uses
an action or runs a command that timber lists as one that publishes,
deploys or builds a site
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`,
`every-merge-and-each-deploy-runs-one-timber-workflow`). timber's site
SHALL give the list. A step that uses
`boomdrivedev/timber-action/push` SHALL pass.

#### Scenario: A pages workflow

- **WHEN** `pages.yml` runs `bun run --bun build` in the job `build`, and uses `actions/deploy-pages@v4` in the job `deploy`
- **THEN** it answers two refusals, naming `pages.yml` with `build` and with `deploy`

#### Scenario: A publish by hand

- **WHEN** `publish.yml` runs the lines `set -eu` and `timber publish --branch main` in one step
- **THEN** it refuses the step, naming `timber publish`

#### Scenario: Words that run nothing

- **WHEN** a step runs `echo "npm publish runs elsewhere"` below the comment `# wrangler deploy`
- **THEN** nothing of the step is refused

#### Scenario: The pool's workflows

- **WHEN** the checkout holds the `sluice.yml` and `sluice-pr.yml` that sluice writes, with the step of `boomdrivedev/timber-action/push`
- **THEN** nothing of them is refused

#### Scenario: A workflow that cannot be read

- **WHEN** `pages.yml` is no YAML
- **THEN** it answers unreadable naming `.github/workflows/pages.yml`, and exits 3

### Requirement: No step of a workflow installs Nix

With `--strict-workflows`, a step of any workflow SHALL be refused, naming
the workflow, the job and the step, where it uses an action that installs Nix or runs Nix's install
script, whatever the job builds: a job gets Nix only from a setup that its
policy names, which a family tool's action installs
(`a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names`).

#### Scenario: An outside action

- **WHEN** the job `build` of `cache.yml` uses `cachix/install-nix-action` at a commit
- **THEN** it refuses, naming `cache.yml`, `build` and `cachix/install-nix-action`

#### Scenario: The install script

- **WHEN** a step runs `curl -L https://nixos.org/nix/install | sh`
- **THEN** it refuses the step, naming `nixos.org/nix/install`

#### Scenario: A pool's setup

- **WHEN** `[pools.forge]` names `setup = "devenv"`, and no workflow's step installs Nix
- **THEN** nothing is refused for it

### Requirement: Each output that a component names is packed as a file and names its task

Each output of a component SHALL be refused where the component's
projection of it is not `file`, or where `[build.outputs]` holds no entry
for it (`a-publish-with-verdicts-asks-the-build-seam-for-nothing`). The
check SHALL not say whether the runner has the task.

#### Scenario: An output with no projection

- **WHEN** the component `web` names the output `web.tar.gz` and no projection of it
- **THEN** it refuses, naming `web`, `web.tar.gz` and `file`

#### Scenario: An output with no task

- **WHEN** the policy holds no `[build.outputs."web.tar.gz"]`
- **THEN** it refuses, naming `[build.outputs."web.tar.gz"]`

#### Scenario: A component with no output

- **WHEN** the component `flake` names `outputs = []`
- **THEN** nothing is refused for it

### Requirement: timber check reads sluice's policy as sluice reads it

`timber check` SHALL read `.config/sluice.toml` through sluice's own
reader, at the revision of sluice that timber's build names, and keep no
reading of its own (`a-rule-two-tools-apply-has-one-owner`). A file that
reader refuses SHALL be unreadable, in sluice's words and naming that
revision. Where the checkout holds no `.config/sluice.toml`, the rules of
the gates, the acceptance and the verdicts' signer SHALL not apply.

#### Scenario: A key the reader does not know

- **WHEN** `.config/sluice.toml` holds a table that sluice's reader refuses
- **THEN** it answers unreadable naming `.config/sluice.toml`, sluice's words and the revision of sluice, and exits 3

#### Scenario: No merge queue

- **WHEN** the checkout holds no `.config/sluice.toml`, and the policy names an output with its task and no `[acceptance]`
- **THEN** nothing is refused for a gate, the acceptance or a verdict's signer

### Requirement: Main's gate and each bolt's gate require each output's task

The gate that sluice gives `main`, and each `[branches]` table whose
pattern begins `bolt/`, SHALL be refused where it does not require, by its
name, the task that `[build.outputs]` names for an output of a component
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`). A tag SHALL
count for no task, and the refusal SHALL say so where the gate names one.

#### Scenario: A bolt that builds less than main

- **WHEN** `main` requires `web:dist`, which makes `web.tar.gz`, and `bolt/*` requires `#check-static` alone
- **THEN** it refuses, naming `[branches."bolt/*"]`, `web:dist` and `web.tar.gz`, and nothing of `main`

#### Scenario: A tag that may hold the task

- **WHEN** `main` requires `#check-binary` and not `web:dist`
- **THEN** it refuses, naming `web:dist` and saying that the task is named beside the tag

#### Scenario: No gate for main

- **WHEN** no `[branches]` table gives `main` a gate, and a component names an output
- **THEN** it refuses, naming `main`

#### Scenario: A branch that is neither

- **WHEN** `[branches."teamless/example"]` requires no output's task
- **THEN** nothing of it is refused

### Requirement: A channel pattern names bolts alone

`timber check` SHALL refuse a channel pattern whose `branches` names a branch
that is neither the default one nor a bolt's, one under `bolt/`: timber makes
no version of such a branch, so nothing would move its channel. The refusal
SHALL name the policy file, the pattern's table and `branches`.

#### Scenario: A pattern of a release line

- **WHEN** `[channels.api."lts/*"]` names `branches = "release/*"`
- **THEN** it refuses, naming `.config/timber.toml`, `[channels.api."lts/*"]` and `branches = "release/*"`

#### Scenario: Some bolts

- **WHEN** `[channels."alpha/*"]` names `branches = "bolt/web/*"`
- **THEN** nothing of it is refused

### Requirement: timber check refuses a gate on a channel pattern

`timber check` SHALL refuse a pattern's table that names `require`, `approvers`,
`promotes_from`, a `policy` other than `auto` or `prereleases = false`, in the
words that a move of the pattern's channel would be refused in, so that a merge
says it before each bolt does
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A manual pattern

- **WHEN** `[channels."alpha/*"]` names `policy = "manual"`, and no installation follows it
- **THEN** it refuses, naming `[channels."alpha/*"]` and `policy`, and exits as unreadable

#### Scenario: A pattern that takes no prereleases

- **WHEN** `[channels."alpha/*"]` names `prereleases = false`
- **THEN** it refuses, naming the table and `prereleases = false`

### Requirement: timber check refuses a channel whose slug a pattern's can be

`timber check` SHALL refuse a declared channel, and a pattern, where a branch of
another pattern of its component can have the same `{{channel_slug}}`, naming
both, that slug and the pattern: one would go out over the other at a place that
the slug names (`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A channel with a dash

- **WHEN** the policy declares `[channels."alpha-x"]` and `[channels."alpha/*"]`
- **THEN** it refuses, naming `[channels.alpha-x]`, `alpha/x` and `[channels."alpha/*"]`

#### Scenario: The pattern's own channel by hand

- **WHEN** the policy declares `[channels."alpha/x"]` and `[channels."alpha/*"]`
- **THEN** nothing is refused for it

### Requirement: timber check prints what a preview's settings fill to

Where nothing is refused, and git holds a branch that a pattern names, `timber
check` SHALL print beneath each installation that follows the pattern each of
its settings that names the channel, filled for that branch, and the branch. It
SHALL ask no remote, and the JSON document SHALL hold none of it.

#### Scenario: A bolt that stands

- **WHEN** `preview` follows `alpha/*` with `stage = "p-{{channel_slug}}"`, and `bolt/x` stands
- **THEN** it prints `stage is p-alpha-x for bolt/x`

#### Scenario: No bolt

- **WHEN** no branch that the pattern names stands
- **THEN** it prints the installation and its adapter alone

### Requirement: Main's prereleases sort after a bolt's version

Where a channel pattern takes bolts, `timber check` SHALL refuse a `prerelease`
of `[version]` that does not sort after `bolt` by semantic version precedence,
since npm and Cargo would take a bolt's version for newer than main's of the
same number. The refusal SHALL name `[version]`, the word and one that works
(`a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count@84c9893f6c6c`).

#### Scenario: Prereleases named alpha

- **WHEN** `[version]` names `prerelease = "alpha"`, and `[channels."alpha/*"]` names `branches = "bolt/*"`
- **THEN** it refuses, naming `[version]`, `alpha` and `prerelease = "pre"`

#### Scenario: No channel that takes bolts

- **WHEN** `[version]` names `prerelease = "alpha"`, and no channel pattern names bolts
- **THEN** nothing is refused for it

#### Scenario: A word that sorts after

- **WHEN** `[version]` names `prerelease = "rc"`, and a channel pattern takes bolts
- **THEN** nothing is refused for it

### Requirement: The acceptance asks each output its own task's verdict

Where a component names an output, `[acceptance]` SHALL be refused where it
requires no verdict of the task that `[build.outputs]` names for the
output, or no provenance, which tells each artifact's output
(`the-policy-names-the-artifacts-each-claim-is-asked-of`).

#### Scenario: Another task's verdict

- **WHEN** `[build.outputs."web.tar.gz"]` names `web:dist`, and the acceptance requires the verdict of `web:check` alone
- **THEN** it refuses, naming `[acceptance]`, `web:dist` and `web.tar.gz`

#### Scenario: No provenance

- **WHEN** the acceptance requires the verdict of each output's task and no provenance
- **THEN** it refuses, naming `[acceptance]` and provenance

### Requirement: Each workflow signer is the workflow that signs its kind

A signer of the policy that is a workflow SHALL be refused where it claims
a provenance or a promotion and is not `timber.yml`, or claims a verdict
and is not a workflow that a pool of `.config/sluice.toml` signs as, of the
same repository (`timber-signs-in-a-ci-job-by-its-workflow-identity`). A
ref SHALL be `refs/heads/main` where it names one. A key and a member's
listing SHALL pass, since they are the repository's own choice.

#### Scenario: Another workflow publishes

- **WHEN** `[signers.main]` names `https://github.com/acme/web/.github/workflows/publish.yml@refs/heads/main` and claims provenance
- **THEN** it refuses, naming `[signers.main]`, `publish.yml` and `timber.yml`

#### Scenario: A verdict of a workflow that no pool signs as

- **WHEN** `[signers.forge]` claims verdicts as `.github/workflows/ci.yml`, and sluice's one pool signs as `.github/workflows/sluice.yml`
- **THEN** it refuses, naming `[signers.forge]` and both workflows

#### Scenario: Another branch's ref

- **WHEN** `[signers.main]` names `timber.yml@refs/heads/release`
- **THEN** it refuses, naming `[signers.main]` and `refs/heads/main`

#### Scenario: A listing with no ref

- **WHEN** `[signers.main]` names `https://github.com/acme/web/.github/workflows/timber.yml`
- **THEN** nothing of it is refused

#### Scenario: A host's key

- **WHEN** `[signers.sluice]` claims verdicts with an `ssh` key
- **THEN** nothing of it is refused

### Requirement: A repository's own choices are not checked again

`timber check` SHALL refuse no component's name or prefix, no version key
that the policy's own reading takes, no channel, target or credential of an
installation that its adapter reads, no system that a task runs on or that
a signer claims, and no place where a check runs
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

#### Scenario: Another system

- **WHEN** a policy that nothing is refused in runs `web:dist` on `linux-arm64` in place of `linux-x64`, under the prefix `site-v`
- **THEN** nothing is refused

### Requirement: The rules of a release stop no apply

`timber apply` SHALL judge no rule of a release: it SHALL read no
`.config/sluice.toml` and no workflow, and SHALL apply a version whose
landed tree breaks such a rule.

#### Scenario: A landed tree that breaks a rule

- **WHEN** the landed policy packs an output as `npm`, the landed `bolt/*` gate lacks its task, and an apply of `live` is asked
- **THEN** the apply answers as it does where neither is so

### Requirement: timber check reads other workflows only when asked

Without `--strict-workflows`, `timber check` SHALL read
`.github/workflows/timber.yml`, `.github/workflows/sluice.yml` and each
workflow of that folder that a signer of the policy names, and no other.
With it, it SHALL read each `.yml` and `.yaml` file of the folder. A
workflow that it reads and that is no YAML SHALL be unreadable, naming it
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

#### Scenario: Workflows of the repository's own

- **WHEN** `ci.yml` runs `npm test`, `pages.yml` uses `actions/deploy-pages@v4`, `cache.yml` uses `cachix/install-nix-action`, and `timber check` runs with no flag
- **THEN** nothing of them is refused, and it exits 0

#### Scenario: The same checkout with the flag

- **WHEN** `ci.yml` runs `npm test`, `pages.yml` uses `actions/deploy-pages@v4`, and `timber check --strict-workflows` runs
- **THEN** it answers two refusals, `ci.yml`'s naming `a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins` and `pages.yml`'s naming `every-merge-and-each-deploy-runs-one-timber-workflow`, and exits 1

#### Scenario: Another workflow that is no YAML

- **WHEN** `docs.yml`, which no signer names, is no YAML
- **THEN** `timber check` refuses nothing for it, and `timber check --strict-workflows` answers unreadable naming `.github/workflows/docs.yml`

#### Scenario: A workflow that a signer names

- **WHEN** `[signers.forge]` claims verdicts as `.github/workflows/pool.yml`, that file is no YAML, and `timber check` runs with no flag
- **THEN** it answers unreadable naming `.github/workflows/pool.yml`, and exits 3

#### Scenario: timber.yml with no flag

- **WHEN** `timber.yml` holds a second step, and `timber check` runs with no flag
- **THEN** it refuses, naming `.github/workflows/timber.yml` and `jobs.timber.steps[1]`

### Requirement: No other workflow runs a check by steps of its own

With `--strict-workflows`, a step of a workflow other than `timber.yml`
SHALL be refused, naming the workflow, the job, the step and what it runs,
where it uses an action or runs a command that timber lists as one that
runs a check, or runs the command that `.config/sluice.toml` names as the
repository's one check
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).
timber's site SHALL give the list.

#### Scenario: The task runner in a job

- **WHEN** the job `test` of `ci.yml` runs `moon run app:test`
- **THEN** it refuses, naming `ci.yml`, `test` and `moon run`

#### Scenario: A command behind a shell

- **WHEN** a step runs the lines `set -eu` and `devenv shell -- cargo test --workspace`
- **THEN** it refuses the step, naming `cargo test`

#### Scenario: The policy's one command

- **WHEN** `.config/sluice.toml` names `runner = "command"` with `command = "sh run-tests.sh"`, and a step runs `sh run-tests.sh`
- **THEN** it refuses the step, naming `sh run-tests.sh`

#### Scenario: A check among the pool's steps

- **WHEN** a step of the repository's own in `sluice.yml` runs `moon run app:lint`
- **THEN** it refuses, naming `sluice.yml` and `moon run`

#### Scenario: An action that runs a check

- **WHEN** a step uses `Pre-Commit/action@v3`
- **THEN** it refuses the step, naming that action

#### Scenario: Words that run no check

- **WHEN** a step runs `echo "moon run app:test"` below the comment `# cargo test`, and others run `npm install eslint` and `nix build .#app`
- **THEN** nothing of the steps is refused

### Requirement: timber check names every key that timber does not know

`timber check` SHALL refuse each unknown key of the working tree's policy
file as a refusal of its own, in the words that a read of the policy in
force gives, naming no revision. It SHALL judge the rest of the file as
though those keys were not written, so an unknown key hides no other
refusal.

#### Scenario: A misspelled key and a bad installation

- **WHEN** `[channels.stable]` names `aprovers`, and `[installations.live]` names `runs = { ci = "jenkins" }`
- **THEN** it answers two refusals, one naming `aprovers` and `approvers`, and one naming `runs.ci`, and exits as for any refusal

#### Scenario: A file with no unknown key

- **WHEN** every key of the file is one that timber knows
- **THEN** it answers as it does without this requirement

### Requirement: The policy asks no verdict of a check that makes no file

`timber check` SHALL refuse each `require` that has a `verdict` of a check
that makes no file, in `[acceptance]`, in `[layout]` and in a channel, naming
the entry, the line, the check and the way on: take the line out, since the
merge queue has judged that check before the landing
(`timber-carries-sluices-signed-results-into-its-store`). An output's task
SHALL pass. As every rule of the gates, it SHALL hold only in a checkout with
sluice's policy.

#### Scenario: A check that makes no file

- **WHEN** `[acceptance]` requires the verdicts of `web:dist`, which makes `web.tar.gz`, and of `web:lint`, whose task declares no output
- **THEN** it refuses, naming `[acceptance]`, `{ kind = "verdict", check = "web:lint" }` and that the line is taken out, and nothing of `web:dist`

#### Scenario: A file that is no output of a component

- **WHEN** `[acceptance]` requires the verdict of `web:docs`, whose task declares outputs that no component names
- **THEN** nothing of it is refused

#### Scenario: A channel's line

- **WHEN** the channels `stable` and `lts` require the verdict of `web:lint`, whether a gate requires it or not
- **THEN** it refuses once, naming both channels, `web:lint` and `kind = "check"`, by which a channel requires a check that runs after the release

### Requirement: A check that timber cannot read is said as such

Whether a check makes files SHALL be read from moon's own YAML files in the
same tree, with no program run: a task makes files where it, or a task that it
extends, declares outputs. Where they do not settle it, the line SHALL be
unreadable, naming the check and why, and never said to be of a check that
makes no file (`a-gate-check-fails-what-it-cannot-read`).

#### Scenario: Another runner

- **WHEN** `.config/sluice.toml` names the runner `nextest`, and `[acceptance]` requires the verdict of `web:lint`, which is no output's task
- **THEN** it answers unreadable, naming `[acceptance]`, `web:lint` and `nextest`, and exits 3

#### Scenario: A project that only a glob holds

- **WHEN** `.moon/workspace.yml` gives no folder of `api` by its name, and `[acceptance]` requires the verdict of `api:lint`
- **THEN** it answers unreadable, naming `api:lint` and the project `api`

### Requirement: A publish and a move refuse a verdict that no landing gives

Once a branch's landings name signed results, `timber publish` SHALL refuse
such a line before it writes anything but the refusal's record, in
`[acceptance]` and `[layout]` at the judging revision and in the landed
policy's channels. `timber follow` and `timber promote` SHALL refuse it, at
the branch's head, in a channel that they are asked to move. A check whose
result the landing names SHALL pass.

#### Scenario: A publish

- **WHEN** `[acceptance]` requires the verdict of `web:lint`, which makes no file, and a publish of a landing that names results is asked
- **THEN** it is refused in the check's words with the revision, no policy and no version is recorded, and no tag is claimed

#### Scenario: Another channel's line

- **WHEN** `stable` requires the verdict of `web:lint`, and a move of `beta` is asked by `timber promote`
- **THEN** the move is judged as though `stable` did not

#### Scenario: A landing before any that names results

- **WHEN** no landing of the branch says anything of signed results
- **THEN** nothing is refused for the line, since that landing recorded the verdict of each check

#### Scenario: A check of each version that timber cannot read

- **WHEN** `[acceptance]` requires the verdict of `api:lint`, whose task timber cannot read, and the landing names no result of it
- **THEN** a publish is refused, saying that timber cannot read whether `api:lint` makes files

### Requirement: Cache entries are kept for at least 14 days

`timber check` SHALL refuse a policy that keeps cache entries for less
than 14 days, naming the key and the days: an earlier pass answers a check
for 7 days, and its files have to outlive it. The given 30 days, and 14,
SHALL pass. No apply and no prune SHALL refuse it.

#### Scenario: Thirteen days

- **WHEN** the policy keeps cache entries for 13 days
- **THEN** it refuses, naming the key in `[cache]`, 13 and 14

#### Scenario: Fourteen days and none written

- **WHEN** the policy keeps them for 14 days, or writes no keeping time
- **THEN** nothing of it is refused
