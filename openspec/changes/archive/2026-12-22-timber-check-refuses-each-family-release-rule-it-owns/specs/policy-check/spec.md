# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: timber check reads the checkout's policy alone`
- TO: `### Requirement: timber check reads the checkout alone`

## MODIFIED Requirements

### Requirement: timber check reads the checkout alone

`timber check` SHALL read `.config/timber.toml`, each root's file that it
names, `.config/sluice.toml` and the workflows of `.github/workflows/`,
from the working tree that holds the folder it runs in. What it reads
SHALL govern no act (`the-policy-is-read-from-a-landed-revision`). It
SHALL read no bindings file, open no key, credential or store, reach no
network and run no program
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
- **THEN** it prints one JSON document whose two refusals each say unreadable, with the entry's words

## ADDED Requirements

### Requirement: timber check refuses each rule of a release that a checkout breaks

`timber check` SHALL refuse each rule of a release below that the checkout
breaks, each break once, naming the file, the entry and the rule's claim.
A break SHALL hide no other and no refusal of the policy. A rule that rests
on a part that cannot be read SHALL be passed over, since that part's own
refusal stands
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

#### Scenario: A break printed

- **WHEN** the policy names `[build.outputs."web.tar.gz"] task = "web:dist"`, and the gate of `bolt/*` does not require `web:dist`
- **THEN** a line of its output begins `.config/sluice.toml: [branches."bolt/*"]`, names `web:dist`, `web.tar.gz` and `a-bolts-merge-builds-the-same-files-as-a-merge-into-main`, and it exits 1

#### Scenario: Two rules broken beside a bad installation

- **WHEN** `[installations.web.live]` names `runs = { ci = "jenkins" }`, `web.tar.gz` has no entry in `[build.outputs]`, and `pages.yml` runs `actions/deploy-pages`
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

#### Scenario: A second step

- **WHEN** the job `timber` holds a step `run: bun run build` after timber's action
- **THEN** it refuses, naming `.github/workflows/timber.yml` and `jobs.timber.steps[1]`

#### Scenario: An action the policy does not name

- **WHEN** the step names timber's action at a commit, and the policy names no `[workflow] action`
- **THEN** it refuses, naming the step's `uses`, that commit and the `boomdrivedev/timber-action@v1` that timber writes

### Requirement: A checkout that needs timber.yml holds it

A checkout with no `.github/workflows/timber.yml` SHALL be refused where an
installation of its policy runs in `github-actions`, or where a signer of
its policy is a workflow `timber.yml`
(`every-merge-and-each-deploy-runs-one-timber-workflow`).

#### Scenario: No timber.yml

- **WHEN** the installation `live` of `web` runs in `github-actions`, and the checkout holds no `timber.yml`
- **THEN** it refuses, naming `.github/workflows/timber.yml` and `timber init actions`

#### Scenario: A repository that GitHub Actions serves nothing of

- **WHEN** no installation runs in `github-actions`, no signer is a workflow, and the checkout holds no `timber.yml`
- **THEN** nothing is refused for it

### Requirement: No other workflow publishes, deploys or builds a site by steps of its own

A step of a workflow other than `timber.yml` SHALL be refused, naming the
workflow, the job and the step, where it uses an action or runs a command
that timber lists as one that publishes, deploys or builds a site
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

A step of any workflow SHALL be refused, naming the workflow, the job and
the step, where it uses an action that installs Nix or runs Nix's install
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

- **WHEN** `[branches."teamless/deneb"]` requires no output's task
- **THEN** nothing of it is refused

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
