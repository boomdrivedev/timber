---
name: using-timber
description: Follow timber's rules in a repository whose HEAD holds `.config/timber.toml`, and know which acts are a person's. Use there when work names a version, a tag, a release, a release pin, a changelog's version, a channel such as beta or stable, a promotion, a deploy, an installation, a fix build or an Action's `v<major>`, and before any `timber` command. Load setting-up-timber to write the policy or the workflow.
---

# Using timber

timber delivers what the merge queue lands. A repository whose HEAD
holds `.config/timber.toml` publishes only through timber. Each rule
below names, in backticks, the claim it rests on. The rule is stated
whole here, so it holds where no tool gives you the claim.

## 1. What timber does

For each landing that changes a component, timber's publish names a
version, packs the component's outputs, signs them, and pushes them as
OCI artifacts with their attestations into the owner's registry. timber
keeps each component's channels, such as beta and stable, and its
installations, the running copies that follow a channel. It serves each
consumer under the policy, `.config/timber.toml` at the landed head.

Read where things stand from timber:

| To know | Run |
|---|---|
| Where each channel is, and the versions this host published | `timber status --json` |
| The policy in force at the branch's landed head | `timber policy --json` |
| Which signer made each attestation on a version, and whether each counts | `timber verify <version> --json` |

Derive no version, component or channel yourself. Quote the version,
the digests and the channel from timber's answer.

## 2. A version comes only from the path from a landing

The path:

1. Make the change on a branch of your own, as Conventional Commits.
2. Land it through the merge queue. Never commit on, merge into or push
   to a branch the merge queue lands, main or a bolt.
3. The repository's timber workflow runs on the landing. timber's
   publish has git-cliff name the version from the landing's
   Conventional Commits, under the policy's `[version]`. timber claims
   the version and tags the landed commit with the component's prefix,
   such as `v1.5.0`.

So:

- No commit writes a version, in a file, in a message or in a tag. A
  version's tag names the commit that its branch landed, main's or a
  bolt's, which timber published
  (`a-versions-tag-names-the-commit-that-main-landed`).
- No file of the tree carries a version: no manifest's `version`, no
  changelog heading, no constant. timber writes the version into each
  package that it packs. A value that a tool's format requires, and that
  names no release, is no version
  (`no-file-of-a-tree-carries-a-version`).
- Each landing that changes a component is a version. git-cliff names it
  in timber's publish, timber tags it, beta takes it, and stable holds
  the same name when it moves there
  (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`).

When you are asked to bump the version, to cut a release, to move the
release pin to a version or to set the changelog's version: write no
version and make no commit that names it. Tell the person that the
version comes from the path above. Make the change itself as
Conventional Commits, whose types choose the bump, and land it through
the merge queue. timber names the version and tags the commit.

A pin of another tool's release that this repository consumes, such as
an action's ref, a flake input or a package's dependency, is a
dependency, not this repository's version. A change moves it and lands
through the merge queue, as any other change does.

## 3. A fix build, only while a release is stuck

Each workflow runs a tool by its action at a release, the tool's own
repository too: timber's workflow runs `boomdrivedev/timber-action@v1`.
A release is stuck where its own fault stops its fix at the gate or at
the publish. Only then does a workflow run a fix build, checked by its
digest
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`).

A fix build is named by its commit's full 40-hex hash, never by a
version:

1. A change writes the commit into the policy:
   `[workflow] action = "<40-hex commit of timber's action>"`.
2. In the same change, `timber init actions --force` writes the workflow
   again from the policy in the checkout, its step naming
   `boomdrivedev/timber-action@<commit>` in place of `v1`. You never edit
   the workflow's line by hand.
3. The policy and the workflow land together.
4. Once the next version publishes, a later change removes `[workflow]`,
   and in that change `timber init actions --force` writes `v1` back.

Publishing the fix build, and pushing the one commit that names it past
the branch's rules, are a person's acts (part 7).

## 4. How each channel moves

- **beta.** The timber workflow's job publishes each landing, and its
  follow moves beta to that version. Each repository's beta takes each
  version that its merge gate landed. A tool's stable follows once its
  slower suite passes, and each stable that other people's machines or
  production take waits for the person's approval
  (`beta-takes-each-landing-and-stable-waits-where-others-take-it`).
- **Only the workflow moves a channel by rule.** A build anywhere but
  the repository's timber workflow never moves a channel, and a run of
  it moves only the channels of its own branch. A move that waits on a
  person is signed only by that person
  (`only-the-gate-accepts-or-promotes`).
- **stable, and every channel that waits on a person.** It moves only by
  that person's signed yes. A person's own key signs a move that they
  ask for. The workflow's job signs a move that the policy makes, and
  its signature counts only for its own branch. Each apply checks the
  move (`a-channel-move-is-signed-by-whoever-makes-it`).

You run no `timber promote` and no `timber follow`, and you move no
channel. When you are asked to move stable, or any channel that waits on
a person: say which channel, from which version to which, and that the
move is that person's signed yes. Then stop.

## 5. Where an installation deploys

An installation, such as a staging or a production copy, deploys only
through `timber apply` and the installation's adapter:

- `timber apply` runs the same wherever it runs. The installation's
  `runs` names what runs it: the repository's CI, which the cloud
  starts, a kind, or a schedule
  (`an-apply-runs-wherever-the-operator-binds-it`).
- Each apply runs under a start, which timber's store holds with the run's
  begin and its end. `timber apply` on a computer writes the start that is
  due; a CI job is given one as `--start`, and with none it exits 4. An
  apply that applies nothing says by its exit whether the channel's version is
  there: 0, with a line that begins with `nothing:`, where it is or another
  run is at work on it; 1 where a person has to ask; 3 while the next try
  waits or the target can't be read; 4 where the policy lacks the
  installation. `timber status --json` gives each installation's newest `start`,
  with the reason of a deploy that stopped
  (`each-run-of-an-apply-records-its-begin-and-its-end-under-its-start`).
- A deploy that was refused is not tried again until something changes.
  Mend the cause first. `timber apply <installation> --again` asks once more,
  and also where the target lost what timber put there. Where no deploy of
  the installation is recorded yet, it exits 1: move the channel or wait for
  the next version. The ask is a person's, so tell them the command and why
  (`a-refused-apply-starts-again-only-on-a-new-fact`).
- timber meets each system through an adapter, a definition in TOML of
  the program that the apply runs, its settings, its credentials and how
  to read what runs. An installation names an adapter and its settings,
  never a command line (`timber-meets-each-system-through-an-adapter`).
- Each apply verifies the claims that the channel's policy requires
  before it hands the version on, and no apply skips that step
  (`a-reconciler-verifies-before-every-apply`).

So:

- Run no deploy tool by hand, such as `wrangler deploy`, `flyctl
  deploy`, `kubectl apply` or `terraform apply`, for an installation
  that timber applies.
- Write no script of the repository's own that deploys an installation
  or runs before its deploy, and add no step to the timber workflow.
- A check meant for the deploy goes in one of two places:
  - **The gate's static layer**, where the check reads only what the
    change declares that it deploys, with no key and no network. Every
    gate requires that layer
    (`a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer`).
  - **timber**, as a claim that the channel's `require` names, such as a
    suite that passed on staging or a soak of it. Each apply checks it
    before the version reaches the installation.

## 6. Only `timber publish` publishes

The plugin's hook refuses an ecosystem's own publish command in a
repository whose HEAD holds `.config/timber.toml`: `npm publish`,
`cargo publish`, `mvn deploy`, `uv publish`, `dotnet nuget push`,
`docker push` and the others. timber packs and signs each package from a
landed revision, so a package pushed another way carries no version that
timber named and no provenance. The repository's timber workflow runs
`timber publish` for each landing. Never go around the hook with a
script or a wrapper.

## 7. A person's acts

You make none of these. Name the act to the person, with what it would
move, and stop:

- A promotion, and each yes that a channel or an installation waits on.
- Publishing a stuck release's fix build, and pushing the one commit
  that names it past the branch's rules.
- Moving an Action's `v<major>`, such as `v1`. Only the apply of the
  Action's GitHub release installation moves it, to the version that
  stable holds. The GitHub release target makes or moves no version's
  tag, and an Action's apply makes or moves only its major version tag
  (`a-github-release-is-made-only-for-its-versions-tag`,
  `timbers-action-is-a-github-marketplace-action`). You push no tag.
- Signing in an account, and naming its registry.
