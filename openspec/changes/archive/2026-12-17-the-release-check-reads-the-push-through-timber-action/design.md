# Design

## Context

`check-release.sh` reads `.github/workflows/sluice.yml` by its text,
job by job. It required the run job's own steps, between sluice's two
`# sluice:` lines, to hold `-- push --left`, a `working-directory` of
`${{ env.SLUICE_CHECKOUT }}`, and a `TIMBER` equal to the one that
`ci.yml`'s `publish` job names.

Main's run job at 88c6fcd has two steps. The first is
`boomdrivedev/sluice-action@3217d4a…` with `id: sluice`. The second,
among the repository's own steps, is
`boomdrivedev/timber-action/push@v1` with `checkout: ${{
steps.sluice.outputs.checkout }}` and `registry: ${{
vars.TIMBER_REGISTRY }}`. `push/action.yml` at v1.0.1 runs `timber push
--left` in the folder that its input `checkout` names. It installs the
timber that the action's `action/release.json` names, 0.18.0, checked
by its digest.

The claims that bind this change:

- `timbers-action-pushes-a-checks-jobs-cache-entries@d03bba119e99`
- `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`
- `a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`
- `a-host-pushes-only-the-cache-entries-of-its-own-tasks@de7b0d2ca905`
- `a-version-with-one-refused-artifact-is-refused-whole@9f2e272be4b5`
- `a-gate-check-fails-what-it-cannot-read@8591711fbf84`

## Goals / Non-Goals

**Goals:**

- `root:release` passes on main's `sluice.yml` and fails each break of
  the action's form.
- The push still runs `timber push --left` in the checkout that the
  checks ran in. The inline form proved the same thing.

**Non-Goals:**

- Which timber either workflow runs.
- Any file under `.github/workflows/`.

## Decisions

### 1. The push is a step of timber's action whose checkout is the sluice step's

The run job's own steps SHALL hold a step that uses
`boomdrivedev/timber-action/push@<ref>`, any ref. Its input `checkout`
SHALL be `${{ steps.<id>.outputs.checkout }}`, where `<id>` is the id of
the run job's step of `boomdrivedev/sluice-action`. sluice's action
names, in that output, the checkout that it ran the checks in. The
push action runs `timber push --left` there, so it pushes only what
those checks left
(`timbers-action-pushes-a-checks-jobs-cache-entries`,
`a-host-pushes-only-the-cache-entries-of-its-own-tasks`). The check
finds the sluice step by what it uses, not by the id `sluice`, so a
template that names it otherwise still passes where the push takes its
output.

A run job that has no step of sluice's action fails, naming it. So
does a sluice step that has no id, since no step can then take its
checkout (`a-gate-check-fails-what-it-cannot-read`).

### 2. The inline form is no longer accepted

A step that runs `timber push --left` by `nix run` installs timber
outside timber's action. That breaks
`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`, and
`timbers-action-pushes-a-checks-jobs-cache-entries` did not take that
option. The check accepts the action's form alone. A run job whose own
step runs timber by hand fails as one with no push, and a case holds
it.

- Not taken: accepting either form. It would pass a workflow that a
  claim forbids, and keep two readings of one step.

### 3. The check reads no timber version

The design ruled (b), through boomdrive-ops on 2026-12-17: "The
one-timber sentence stands on a withdrawn decision, and no accepted
claim carries it. What keeps a mismatch safe is the accepted
a-version-with-one-refused-artifact-is-refused-whole@9f2e272be4b5".

So the spec drops the sentence and its scenario "Two timbers". The
check no longer compares the push's timber with the publish's. It no
longer requires the publish job to name a `TIMBER` either, since that
served only the comparison. `@v1` moves with timber-action's releases,
so the tree names no fixed timber for the push. Learning it would mean
fetching `action/release.json` at the ref over the network at each run.

The spec's new scenario holds what keeps two timbers safe. Where the
publish renders no cache entry of an archive's build, it refuses the
version whole, naming the output and its build identity
(`Why::NotInStore`), before anything is claimed. The conformance case
"an entry missing from the store"
(`timber_conformance::core::publish`) holds that. A render that
answers unreadable is the publish's whole answer, and nothing is
offered either way.

The refusal names the archive and its build identity, not the timber
that pushed the entry. A cache manifest records the store name it was
made for and when it was pushed, and nothing of the timber that pushed
it. The scenario names the two timbers in its WHEN.

- Not taken: (a), moving `ci.yml`'s publish to 0.18.0 and fetching v1's
  `release.json` in the check. It changes a workflow, which this fix
  does not, and it makes a fast check depend on the network and on a
  tag that moves.
- Not taken: (c), requiring an exact ref. It changes `sluice.yml`.

## Risks / Trade-offs

- The first publish on main may refuse, if 0.16.1 cannot render an
  entry that 0.18.0 pushed. It offers nothing then, and names the
  archive. A later landing moves `ci.yml`'s publish to 0.18.0.
- sluice's `check-release.sh`, which timber's copies, still holds the
  inline form and one timber. The two checks differ until sluice's pool
  moves to `timber-action/push` and sluice's check takes this change.
