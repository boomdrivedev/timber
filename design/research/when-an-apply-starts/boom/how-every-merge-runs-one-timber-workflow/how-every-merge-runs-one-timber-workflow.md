This narrative explains how each merge, into a bolt or into main, runs the same timber steps. timber publishes the merged commit as a version, moves each channel that follows it, and the cloud deploys that version wherever an installation follows the channel. A bolt is no different from main, so a unit merged into a bolt gets a version that can be installed or deployed.

## One workflow

Each repository has one workflow of timber's, `timber.yml`. It runs on a merge into main or into a bolt, on the cloud's dispatch, and on the deletion of a bolt's branch. Its one job runs one step, timber's action, and the action reads the event that started the run. timber writes the file from the policy, as sluice writes its own workflows. (`every-merge-and-each-deploy-runs-one-timber-workflow`)

The cloud's dispatch names the start that the job runs, and the job ends within 60 minutes, so a run holds its start for one hour at most. The narrative `when-an-installations-apply-starts` explains each start. (`one-apply-of-an-installation-runs-at-a-time`, `each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`)

```mermaid
flowchart LR
  u["unit"] -->|merged| b["bolt"]
  b -->|merged| m["main"]
  b -->|push| t(["timber.yml"])
  m -->|push| t
  c["the cloud"] -->|dispatch| t
  t --> p["publish"]
  p --> f["follow"]
  f -->|channel moved| c
  t --> a["apply"]
```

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

| What starts the run | What the action runs |
|---|---|
| a merge into main | `timber publish`, then `timber follow`: beta moves |
| a merge into a bolt | `timber publish`, then `timber follow`: the bolt's alpha channel moves |
| the cloud's dispatch | `timber apply --start` of one environment under the start that the dispatch names, or `timber follow` of an `after` channel |
| a bolt's branch deleted | timber closes the bolt's channel and removes its previews |

The one workflow signs as itself on each branch. A policy lists the workflow once, and a signature counts only for the branch that its run was on. So a run on a bolt signs that bolt's versions and nothing of main's. (`timber-signs-in-a-ci-job-by-its-workflow-identity`)

```toml
[signers.ci]
workflow = "https://github.com/boomdrivedev/sluice/.github/workflows/timber.yml"
kinds = ["provenance", "promotion", "report"]
```

A merge's job reaches the drive's timber store by its forge identity. The cloud gives a publish only to a push of the repository's own timber workflow, on main or on a bolt's branch. timber still refuses a commit that its branch has not merged. (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`)

## A bolt's version

A merge into a bolt that changes a component is a prerelease. Its name is the version that main would give if the bolt merged now, then the bolt's name, then a count. timber tags it on the commit that sluice merged into the bolt. A merge of main into the bolt counts as a merge into the bolt. (`a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count`, `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`)

```text
main is at v0.30.2, and bolt/flume-reads-its-store holds a feature

v0.31.0-bolt.flume-reads-its-store.1   first unit merged into the bolt
v0.31.0-bolt.flume-reads-its-store.2   second unit
v0.31.0-bolt.flume-reads-its-store.3   main's newest merge taken into the bolt
v0.31.0                                the bolt merged into main
```

Every bolt version sorts before main's prereleases of the same version and before the release. So no bolt version is ever taken for a newer release.

## What a version carries

A version carries the files that its own merge built. A bolt's checks require the same output tasks as main's, so a bolt's version carries the same archives as main's and a host can install it. timber's publish builds a site's archive on a bolt as on main. (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`)

```toml
# .config/sluice.toml
[branches."bolt/*"]
required = [
  "#check-static",
  "cli:dist-aarch64-darwin",
  "cli:dist-x86_64-linux",
  "cli:dist-aarch64-linux",
]
trust = ["sessions", "forge"]
```

Every tool of the family is a command line, published as an archive for each processor and system it runs on, and each tool has a site. So the rule reaches every tool's archives and every site. (`every-family-tool-has-a-command-line-for-each-system-and-a-site`)

## Where a bolt's version goes

Each bolt's merges move a channel of the bolt's own, `alpha/<bolt>`. timber makes it from a pattern at the bolt's first merge. One installation follows `alpha/*`, and timber applies it for each bolt's channel. The apply names the channel to its adapter, so each bolt gets an address of its own. When the bolt's branch is deleted, timber closes the channel and removes the previews. (`each-bolt-moves-an-alpha-channel-of-its-own`)

```mermaid
flowchart LR
  bm["merged into bolt/x"] --> v["v0.4.0-bolt.x.2"]
  v --> a["alpha/x"]
  a --> p["preview of bolt x"]
  mm["merged into main"] --> r["v0.4.0"]
  r --> beta["beta"]
  beta --> live["eddy.boomdrive.dev"]
```

```toml
[channels."alpha/*"]
branches = "bolt/*"
prereleases = true

[installations.site.live]
channel = "beta"
runs = { ci = "github-actions" }
setup = "proto"
target.cloudflare_workers = { account = "<account id>" }

[installations.site.preview]
channel = "alpha/*"
runs = { ci = "github-actions" }
setup = "proto"
target.cloudflare_workers = { account = "<account id>", preview = "{{channel}}" }
```

## Two ways to preview a bolt

A preview's installation chooses who runs it: timber deploys it to a target, or sluice runs it on a host that a member picks. Either way the preview runs the version that the bolt's channel holds, moves at each merge into the bolt, and ends when the bolt's branch is deleted. (`a-bolts-preview-is-deployed-by-timber-or-run-by-sluice-as-its-installation-says`, `a-bolts-preview-runs-the-version-its-channel-holds`)
