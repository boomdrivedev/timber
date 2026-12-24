# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: timber check reads the checkout alone

`timber check` SHALL read `.config/timber.toml`, each root's file that it
names, `.config/sluice.toml` and workflows of `.github/workflows/`, from
the working tree that holds the folder it runs in. What it reads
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
