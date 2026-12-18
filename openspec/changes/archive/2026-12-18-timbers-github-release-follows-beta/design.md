# Design

## Context

`.config/timber.toml` declares `[installations.timber.github]`: it
follows `stable`, GitHub Actions applies it, and its target
`github_release` names the credential `timber-releases` and the two
Linux archives as its assets.

CI's `publish` job publishes each landing of `main` and follows the
version, which moves `beta`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`).
`stable` is as timber gives it, bound to `beta` and moved by a person's
promotion
(`beta-takes-each-landing-and-stable-waits-where-others-take-it@aafdb71b8de2`).
No member can yet sign a move of timber's `stable`, so the installation
`github` never applies.

The claims that bind this change:

- `timbers-own-github-release-follows-its-stable@839a27c286cc`: timber's
  GitHub release follows `stable`. The change departs from it
  (decision 1).
- `a-github-release-is-made-only-for-its-versions-tag@cb757034fe36` and
  `a-github-release-target-runs-gh-with-a-token-read-at-use@da70db01bf2f`:
  what the target makes. A version that `beta` holds has its tag, which
  timber's publish made at the commit that main landed, so the target
  applies unchanged.
- `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work@4d6946a8e551`:
  the channel of one installation guides no other work, so the change
  proposes no claim.

## Goals / Non-Goals

**Goals:**

- Each version that `beta` takes has its GitHub release, with
  `timber-x86_64-linux.tar.gz` and `timber-aarch64-linux.tar.gz` as its
  assets.
- `root:release` and the policy file's test hold the installation on
  `beta`.

**Non-Goals:**

- A policy of `stable`'s own, or any change to `stable`.
- A change to the `github_release` target.

## Decisions

### 1. The installation `github` follows `beta`

`channel` alone changes. The person chose `beta`, 2026-12-18: "Why
don't we just fucking publish a release for each beta? I don't get why
it has to go to stable". The person also said that the choice is the
repository's configuration, not a rule: "Why are these fucking rules?
It's a fucking config file that we're maintaining... I can't make a rule
for every goddamn line of code and every config". So the file carries
the choice, and the change departs from
`timbers-own-github-release-follows-its-stable@839a27c286cc` for that
reason.

Not taken: a second installation on `stable` beside it. GitHub marks one
release latest for each repository, so a second release installation of
one component reads the first's release as its current (the targets
guide, "A GitHub release").

### 2. `stable` stays as timber gives it

The file names no `[channels.stable]`. `stable` stays bound to `beta`
and moved by a person's promotion, and no installation follows it.

### 3. `root:release` holds `beta`

`check-release.sh` requires `channel = "beta"` on `github`, and names
`stable` where it finds another channel. The case "A release that
follows stable" in `check-release-cases.sh` sets `channel = "stable"`
and expects that refusal.

### 4. The Purpose of the `releases` spec changes in its own file

OpenSpec ignores a delta's Purpose for a spec that exists, so the
Purpose is the one part of a spec that no delta carries. Task 3.2
changes its last clause in `openspec/specs/releases/spec.md` itself,
and nothing below `## Requirements`.

## Risks / Trade-offs

- GitHub's latest release of timber is each version that `beta` takes,
  not a version that a person approved. Each such version passed main's
  gate, and its archives are the builds that the gate's verdicts name.
- This landing changes none of the component's paths, so it makes no
  version. The first release follows the next landing that does.
