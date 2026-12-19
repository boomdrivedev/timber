## Context and problem statement

sluice merges a unit into a bolt, and a bolt into main. Each merge is a push to GitHub. A push of main runs `release.yml`, whose one step is timber's action: it publishes the merged commit and then follows each version (`mains-ci-job-runs-timber-follow-after-its-publish`). The cloud starts `timber.yml` by a dispatch, and its one step is the same action, which applies an environment (`timber-runs-in-a-ci-job-by-its-own-action`). The action already reads what to do from the event that started the run (`timber-action-publishes-and-follows-a-push-of-the-default-branch`).

So two files run one step. A merge into a bolt runs neither, because the action refuses a push of any branch but main. sluice's own main publishes from a job of its `ci.yml`, by steps of its own.

## Considered options

1. One file, `timber.yml`, with one job of one step, for every merge, every dispatch and the deletion of a bolt's branch.
2. One file with two jobs, a publish job for a merge and an apply job for a dispatch, each of one step.
3. Two files, `release.yml` for every merge and `timber.yml` for the cloud's dispatch.

## Decision outcome

Option 1. The person chose it on 2026-12-16.

1. Each repository has one workflow of timber's, `.github/workflows/timber.yml`. It has one job, and the job has one step, `boomdrivedev/timber-action`.
2. The workflow runs on a push of main, on a push of each branch that a channel's pattern names, such as `bolt/**`, on the deletion of such a branch, and on the cloud's dispatch.
3. The action reads the event. A merge publishes the merged commit and follows each version that the publish names. A dispatch applies an environment under the start that it names, or follows an `after` channel. A deleted branch closes the channels that the branch moved.
4. timber writes the file from the repository's policy with `timber init actions`, as `sluice init actions` writes sluice's workflows. No repository keeps a `release.yml`, and no job of another workflow publishes.
5. Each branch runs one publish at a time, and no running publish is cancelled. A deleted branch's close runs in that branch's group, after the branch's last publish. GitHub keeps one waiting run for each group. A newer push of a branch takes the place of its waiting publish, and its publish covers the replaced one's commits, because a publish derives its version from the branch's history. Each environment runs one apply at a time. A newer deploy of an environment takes the place of its waiting apply, and the replaced run ends cancelled. The job ends within 60 minutes, so a run holds its start for one hour at most (`one-apply-of-an-installation-runs-at-a-time`). Each component's follow of a channel runs one at a time, so a follow of one component never takes the place of another's. A push of a bolt holds the rights of a push of main, because only sluice's identity moves either branch (`only-sluices-identity-moves-a-branch-on-its-remote`).
6. The job names its environment with `deployment: false`, and timber's action records each apply on GitHub (`timbers-action-records-each-deploy-on-github`). The job reads the installation's store with the environment's one secret, a token that reads that store alone, which timber's setup sets. It holds no credential's value (`timbers-setup-makes-each-installations-github-environment`, `timber-gets-each-credential-through-secretspec`).

```yaml
name: timber
on:
  push:
    branches: [main, 'bolt/**']
  delete:
  workflow_dispatch:
    inputs:
      drive: {required: true}
      component: {}
      environment: {}
      channel: {}
      after: {}
      start: {}
permissions: {}
jobs:
  timber:
    runs-on: ubuntu-latest
    timeout-minutes: 60
    environment:
      name: ${{ inputs.environment }}
      deployment: false
    concurrency:
      group: timber-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}-${{ inputs.component }}
      cancel-in-progress: false
    permissions:
      contents: write
      deployments: write
      id-token: write
      packages: write
    env:
      SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}
      OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}
    steps:
      - uses: boomdrivedev/timber-action@v1
        with:
          drive: ${{ vars.TIMBER_DRIVE }}
```

The job takes the registry from the cloud's answer at sign-in, and the action takes no registry input (`timber-binds-the-registry-of-the-checkouts-drive`). The action reads no registry variable, so a variable that a repository or an organization sets changes nothing.

- Not taken: option 2. Two jobs run the same step, and they must be kept alike.
- Not taken: option 3. Two files run the same step, and a merge into a bolt needs a file of its own or a second trigger in each.

## Consequences

- Good: a merge into a bolt and a merge into main run the same steps.
- Good: one workflow identity signs every claim and move of the repository's timber, on the branch that the run is on (`timber-signs-in-a-ci-job-by-its-workflow-identity`).
- Bad: a dispatch's job is granted `contents: write`, which only a publish needs to push its tag.
