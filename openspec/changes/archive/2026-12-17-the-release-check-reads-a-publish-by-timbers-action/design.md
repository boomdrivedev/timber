# Design

## Context

`check-release.sh` reads `.github/workflows/ci.yml` by its text, job by
job. Of the job `publish` it required `needs: landing`, its `if`, a line
holding `-- publish "$GITHUB_SHA"` and a later one holding `-- follow
"$version"`, `id-token: write`, the group `timber-publish` with
`cancel-in-progress: false`, and no step of the build or its tests.

Main's `publish` job at 0c0ebe4 keeps the `needs`, the `if`, the
permissions and the group. Its steps are one:

```yaml
- uses: boomdrivedev/timber-action@ac1f56638787cfcb935fb41984584ae95ca201f5
  with:
    registry: ${{ vars.TIMBER_REGISTRY }}
    drive: ${{ vars.TIMBER_DRIVE }}
```

timber-action at ac1f566 names the prerelease `timber-2cbefac` and the
SHA-256 of each archive in `action/release.json`, and checks the
archive before it runs timber. Its `runPush` publishes the run's commit
to the drive that `drive` names, and follows each version the publish
names.

The claims that bind this change:

- `a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`
- `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`
- `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`
- `a-gate-check-fails-what-it-cannot-read@8591711fbf84`

## Goals / Non-Goals

**Goals:**

- `root:release` passes on main's `ci.yml` at 0c0ebe4 and fails each
  break of the one-step shape, naming what it found.
- A publish by a released tag of the action passes too, so the commit
  that moves the job back to the released action needs no change to the
  check.

**Non-Goals:**

- Which timber the action installs, or what it runs.
- Any file under `.github/workflows/`.
- sluice's own `check-release.sh`.

## Decisions

### 1. The job's one step is timber's action

The job's steps SHALL be one step that uses
`boomdrivedev/timber-action@<ref>`. The action is the one step through
which timber runs in a job
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`), and
it publishes and then follows
(`mains-ci-job-runs-timber-follow-after-its-publish`). So the check no
longer reads the publish and follow lines; they are the action's. It
reads nothing of the action, as it reads nothing of the pool's push.

Each step that is not that one is refused, by its `uses`, else its
`name`, else the first line of its `run`. A job with no step of the
action fails, naming the action. A step of `timber-action/push` is
another action, and is refused as another step.

- Not taken: accepting other steps beside the action, such as a
  checkout. The action checks out the repository itself, and the claim
  allows the action alone.

### 2. The ref is a released tag or a full commit hash

The ref SHALL match `v<major>` or `v<major>.<minor>.<patch>`, the tags
that timber-action releases (`v1`, `v1.0.2`), or 40 lowercase hex
digits. Point 5 of
`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build` names
the action's commit for a stopped workflow by its full hash. A short
hash, a branch or any other ref fails, naming the ref.

The check reads the tree alone, offline. It holds the ref's form, not
that the tag exists or that the commit names a fix build.

- Not taken: asking timber-action's remote for its tags. The check
  starts no network and no git, and a later tag would need no change
  here either way.

### 3. The inputs `registry` and `drive` are given

The step SHALL give both inputs, each non-empty. `registry` is the
action's required input, and `drive` names the drive the publish
writes to; the action's own default is empty. The check holds that
each is given, not its value, which the repository's variables
`TIMBER_REGISTRY` and `TIMBER_DRIVE` hold.

- Not taken: requiring `${{ vars.TIMBER_REGISTRY }}` and
  `${{ vars.TIMBER_DRIVE }}` by their text. Where each value comes from
  is ops' setup, and no claim fixes it.

### 4. No step installs by hand

Apart from the step rule, the job's lines, comments aside, SHALL hold
no `curl`, `sha256sum` or `tar` as a word, and no install of Nix:
`install-nix-action`, `nix-installer`, `nix-quick-install`,
`nixos.org/nix/install` or `install.determinate.systems`. Each one
found is named. A file name such as `timber-x86_64-linux.tar.gz` holds
no word `tar`.

The step rule alone would refuse such a step. The words say why: a
hand-written install takes the place of the action's own, checked
install (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`,
point 4), and the job installs no Nix
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`).

### 5. The rest of the job is held as before

`needs: landing`, the `if` on a landing's `Sluice-Tested` trailer,
`id-token: write`, the group `timber-publish` with
`cancel-in-progress: false`, no step of the build or its tests, and no
other job with `id-token: write` stay as they were.

## Risks / Trade-offs

- [The check reads YAML by its text] → The steps are read by sluice's
  indentation, as the pool's run job is. actionlint,
  `root:lint-actionlint`, reads the workflow's keys.
- [sluice's copy of the check still fails on sluice's main] → It is
  sluice's to change, in its own repository, with this change's shape.
