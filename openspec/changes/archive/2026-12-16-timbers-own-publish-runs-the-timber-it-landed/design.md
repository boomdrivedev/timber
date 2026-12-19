# Design

## Context

See proposal.md, Why. This change rests on these claims:

- `a-publish-runs-no-build-tool@425b9e23a77d`
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`
- `a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`
- `a-host-pushes-only-the-cache-entries-of-its-own-tasks@de7b0d2ca905`
- `timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`
- `a-policys-move-counts-only-from-mains-workflow-for-a-version-it-built@4ea4899cf05d`
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`

It departs from these, for timber's own two jobs alone, as decision 4
says:

- `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@12e7e66d6bbd`
- `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`
- `timbers-action-pushes-a-checks-jobs-cache-entries@d03bba119e99`

Today:

- `ci.yml`'s `publish` job sets `TIMBER: github:boomdrivedev/timber/v0.16.1`
  and runs `nix run "$TIMBER" -- publish "$GITHUB_SHA" --json`, then
  `nix run "$TIMBER" -- follow "$version"`.
- `sluice.yml`'s run job, in its own steps between the `# sluice:` lines,
  sets the same `TIMBER` and runs `nix run "$TIMBER" -- push --left
  --json` in `$SLUICE_CHECKOUT`. The job is dispatched with the inputs
  `claim`, `branch`, `combination`, `system` and `runner`; `combination`
  is the revision that sluice keeps on GitHub under
  `refs/sluice/combinations/<branch>/<id>` and that `sluice job run`
  fetches and checks.
- `check-release.sh` reads each job's `TIMBER:` line and fails where the
  two differ; `check-release-cases.sh`'s case "Two timbers" plants
  `v0.16.0` in `sluice.yml`.
- `v0.16.1` reads moon's version at the start of every build operation,
  so it cannot publish on the `publish` job's runner, which has no moon.

What runs where, by this change:

```text
pool run (sluice.yml, run job)              push of main (ci.yml, publish job)
------------------------------              ----------------------------------
checks of combination C                     landing L, whose tree is C's
timber at github:.../timber/C               timber at github:.../timber/L
  push --left  -> cache entries               publish L  -> version V, tag
                                              follow V   -> beta
```

## Goals / Non-Goals

**Goals:**

- The landing that carries a fix to publish or push is published by the
  timber it carries, and no step waits on a release of timber.
- The push and the publish of one landing run one tree's timber.

**Non-Goals:**

- Any change to what `timber publish`, `follow` or `push` does.
- Any repository's workflow but timber's own.

## Decisions

### 1. The publish job runs the timber of the commit it publishes

`ci.yml`'s `publish` job sets
`TIMBER: github:boomdrivedev/timber/${{ github.sha }}`. On a push,
`${{ github.sha }}` is `$GITHUB_SHA`, the commit that
`timber publish "$GITHUB_SHA"` publishes, and both `publish` and `follow`
run that timber. The binary names that commit as its revision
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
The line stays an `env:` value, so the revision reaches the shell as
`"$TIMBER"` and never as text of the script, and `root:release` reads one
`TIMBER` per job.

The job holds `id-token: write` and runs main's code: the commit passed
main's gate, and the version it publishes is that commit's. The signer
`main` stays `ci.yml` on `refs/heads/main`
(`timber-signs-in-a-ci-job-by-its-workflow-identity`), and a move it
makes still counts only for a version that main's workflow built
(`a-policys-move-counts-only-from-mains-workflow-for-a-version-it-built`).

- Not taken: a release, `v0.16.1` or a later tag. A fix to publish then
  waits on a release that only the fix can make.
- Not taken: `nix run .` from the job's checkout. It runs the same commit,
  but the line no longer names what runs, and the check reads it from the
  checkout's state.
- Not taken: timber's action with an input that names a revision. The
  action installs the release its own version names
  (`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`), and
  an input that runs unreleased code widens it for every repository.

### 2. The pool's push runs the timber of the combination it checked

`sluice.yml`'s run job sets
`TIMBER: github:boomdrivedev/timber/${{ inputs.combination }}` for its
push. The combination is the tree that the landing commits, so the push
that writes a landing's cache entries and the publish that reads them run
one tree's timber: a change to how an entry is written lands with the
publish that reads it. The run job already runs the combination's code in
its checks and holds `packages: write` alone, so running the
combination's timber there gives that code nothing it lacked
(`a-host-pushes-only-the-cache-entries-of-its-own-tasks`). The value is an
`env:` value, as in decision 1.

- Not taken: the run job at a release. The push and the publish of one
  landing could then disagree on an entry's form, and a fix to push waits
  on a release.
- Not taken: `git rev-parse HEAD` in `$SLUICE_CHECKOUT`. It names the same
  revision where the checkout holds the combination, but the line no
  longer says what runs.
- Not taken: `nix run .` in `$SLUICE_CHECKOUT`, a path flake of the
  checkout that sluice made and keeps for the job's own steps. The
  `github:` form needs nothing of that checkout.

### 3. `root:release` holds each job to its own revision

`check-release.sh` fails where `publish`'s `TIMBER` is anything but
`github:boomdrivedev/timber/${{ github.sha }}`, saying
`publish: runs timber at <what>, where it runs the timber of the commit it publishes, github:boomdrivedev/timber/${{ github.sha }}`,
and where the run job's is anything but
`github:boomdrivedev/timber/${{ inputs.combination }}`, saying
`sluice.yml: the run job's push runs timber at <what>, where it runs the timber of the combination its checks ran, github:boomdrivedev/timber/${{ inputs.combination }}`.
It keeps its finding of a job that names no `TIMBER`. Its comparison of
the two jobs' lines goes: the two names differ by design, and they agree
through the landing, which no text check sees.

`check-release-cases.sh` keeps the case "Two timbers", planting
`github:boomdrivedev/timber/v0.16.1` in `sluice.yml`, and adds "A
publish at a release", planting it in `ci.yml`. Each expects its line
above. Each case is named for its scenario in the `releases` delta.

### 4. The decision is a claim, and it names what it departs from

The decision is proposed to Boom as
`timbers-own-publish-runs-the-timber-it-landed`, binding timber, with
`a-publish-runs-no-build-tool@425b9e23a77d` and
`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406` as its
sources. It departs from three claims for timber's own repository alone,
and says why:

- `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action` and
  `timbers-action-pushes-a-checks-jobs-cache-entries`: the action installs
  a release, and no release holds the timber of the commit being
  published or checked. Every other repository runs timber's action at a
  release.
- `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`:
  the commit's timber is on a GitHub-hosted runner only as its flake, so
  each job builds timber's Nix package to run it. Both jobs install Nix
  today; this change adds no install.

The workflows' comments name the claim and the three departures.

## Risks / Trade-offs

- [Each `publish` and each pool run builds timber from its flake] → It
  built `v0.16.1` from its flake the same way, since no binary cache
  holds timber's builds. A cache for them waits on a change of its own.
- [A landing whose timber cannot publish leaves its version
  unpublished] → Its fix lands and publishes itself. The next publish
  names a version from every commit since the newest tag, the failed
  landing's among them, as when a later push replaces a waiting publish.
- [The `github:` fetcher cannot reach a combination whose ref sluice has
  removed] → sluice keeps `refs/sluice/combinations/<branch>/<id>` while
  its claim runs. Where the fetch fails, the push fails and pushes
  nothing, and the publish refuses at the first output whose entry the
  store lacks, naming it
  (`a-publish-with-verdicts-asks-the-build-seam-for-nothing`).
- [A dispatched run job runs `sluice.yml` as the ref it is dispatched on
  holds it, so until this change is on that ref, pool runs push with
  `v0.16.1`] → The publish of this change's landing runs the landed
  commit's timber,
  which carries `a-publish-runs-no-build-tool` and reads the entries
  `v0.16.1` pushed: neither change alters how an entry is written.

## Migration Plan

- The change lands with `bolt/a-publish-runs-no-build-tool`. The push of
  that landing runs `publish` with the landed commit's timber, which
  publishes its version with no moon and follows it to `beta`.
- After a release, no tag is moved in timber's own workflows.
- Rollback is a landing that sets both `TIMBER` lines to a release and
  `check-release.sh`'s expectations to match.
