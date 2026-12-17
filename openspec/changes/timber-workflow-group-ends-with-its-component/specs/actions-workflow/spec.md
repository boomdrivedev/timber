## MODIFIED Requirements

### Requirement: Each branch publishes and each installation applies one run at a time

The job SHALL be in one concurrency group for each branch a push or a
deletion is of, one for each installation, channel and component a
dispatch applies, and one for each `after` channel, channel and
component a dispatch follows, with `cancel-in-progress: false`, so no
running publish is cancelled and no component's follow takes another's
place (`every-merge-and-each-deploy-runs-one-timber-workflow@7f26827cd36a`,
proposed).

#### Scenario: The job's concurrency

- **WHEN** `timber init actions` writes the workflow
- **THEN** the job's `concurrency` names `group: timber-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}-${{ inputs.component }}` and `cancel-in-progress: false` <!-- boom: allow environment -->

## ADDED Requirements

### Requirement: The written workflow runs on GitHub, by hand

A test tagged `check-actions-workflow` SHALL push the workflow that
`timber init actions` writes to the default branch of the boomdrivedev
repository named in `TIMBER_TOOLS_ACTIONS_WORKFLOW`, dispatch it there,
and print what GitHub did with each run, and whether GitHub took the
job's blank name on the push. It SHALL refuse to run without the
setting, naming it. No gate task SHALL run it
(`no-gate-check-needs-a-persons-sign-in`).

#### Scenario: Run without the setting

- **WHEN** `moon run cli:actions-workflow` runs with `TIMBER_TOOLS_ACTIONS_WORKFLOW` unset
- **THEN** it fails naming `TIMBER_TOOLS_ACTIONS_WORKFLOW`, and nothing reaches GitHub

#### Scenario: A push and a dispatch

- **WHEN** `moon run cli:actions-workflow` runs naming a repository of boomdrivedev that no channel depends on
- **THEN** it prints each run's conclusion, its job's runner and steps and GitHub's annotations, says whether the push's job reached a runner with its blank name, and pushes a commit that removes the files it added
