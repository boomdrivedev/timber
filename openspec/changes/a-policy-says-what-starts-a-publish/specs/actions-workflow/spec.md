# Spec Delta

## ADDED Requirements

### Requirement: A workflow whose publish runs elsewhere runs on the dispatch alone

Where the checkout's policy names `codebuild`, a kind or a scheduler for its
publish, the workflow SHALL run on `workflow_dispatch` alone, with no `push` and
no `delete`, and its job SHALL name no condition. Its header SHALL name what
starts a publish (`a-publish-names-what-runs-it-as-an-apply-does`).

#### Scenario: A publish in AWS and a deploy on GitHub

- **WHEN** the policy names `codebuild` for its publish, declares `alpha/*` moved by `bolt/*`, and an installation that `github-actions` applies
- **THEN** the workflow's `on` holds `workflow_dispatch` with its six inputs and nothing else, the job names no `if`, and the header names `codebuild`

#### Scenario: The publish goes back to GitHub

- **WHEN** the policy names `github-actions` again, and `timber init actions --force` runs
- **THEN** the file is the one that a policy with no `[publish]` gives

### Requirement: The workflow serves the installations of its own service

The workflow, and the answer of `timber init actions`, SHALL hold only the
installations whose `runs` names `ci = "github-actions"`. One that names
`codebuild` SHALL be no part of either: neither its credentials nor its joined
name counts there, and its target is asked nothing.

#### Scenario: One installation on GitHub and one in AWS

- **WHEN** `live` names `github-actions` and the credential `CF_PRODUCTION`, and `staging` names `codebuild` and the credential `CF_STAGING`
- **THEN** the answer names `live` with `CF_PRODUCTION` alone, and neither it nor the file names `staging` or `CF_STAGING`

## MODIFIED Requirements

### Requirement: The workflow runs on a push of the governed branch and of each branch a channel pattern names

Where the checkout's policy names `github-actions` for its publish, or names
nothing, the workflow SHALL run on a push of the governed branch, the one that
`--branch` names, `main` by default, and of each branch that a channel
pattern of the policy names, a pattern's `<prefix>/*` written
`'<prefix>/**'`, each once, in order by prefix after the governed branch
(`each-bolt-moves-an-alpha-channel-of-its-own`).

#### Scenario: No channel pattern

- **WHEN** the checkout's policy declares no channel pattern
- **THEN** the workflow's `push` names `branches: [main]`

#### Scenario: A publish that GitHub starts

- **WHEN** two policies differ in `[publish] runs = { ci = "github-actions" }` alone, which one writes and the other does not
- **THEN** the two workflows' bytes are the same

#### Scenario: Two patterns, one branch named twice

- **WHEN** the policy declares the components `site` and `api`, `[channels.site."alpha/*"]` and `[channels.api."alpha/*"]` each naming `branches = "bolt/*"`, and `[channels.api."lts/*"]` naming `branches = "release/*"`
- **THEN** the workflow's `push` names `branches: [main, 'bolt/**', 'release/**']`

### Requirement: The workflow runs on the deletion of a branch a channel pattern names

Where the policy declares a channel pattern, and GitHub starts its publish, the
workflow SHALL run on `delete`, and its job SHALL run on a deletion only where the deleted ref
is a branch whose name begins with a pattern's prefix and `/`, and on
every other event. Where it declares none, the workflow SHALL name no
`delete` and its job no condition.

#### Scenario: A pattern's branches deleted

- **WHEN** the policy declares `alpha/*` naming `branches = "bolt/*"`
- **THEN** the workflow's `on` names `delete:`, and the job's `if` is `github.event_name != 'delete' || (github.event.ref_type == 'branch' && (startsWith(github.event.ref, 'bolt/')))`

#### Scenario: No pattern, no deletion

- **WHEN** the policy declares no channel pattern
- **THEN** the workflow's `on` names no `delete`, and its job names no `if`

### Requirement: The same policy writes the same file

The workflow SHALL be made, byte for byte, from the governed branch, what
starts a publish, the channel patterns, the commit of timber's action, the names in `sign_in` and
the credentials of each `github_release` target applied in CI, as the
checkout's policy declares them, alone. It SHALL name no revision, host,
drive, registry, bindings file, installation, address, other credential or
timber version.

#### Scenario: Two heads of one policy

- **WHEN** `timber init actions` writes the workflow in a checkout, and runs again in a checkout of a later commit whose policy declares the same, on another host
- **THEN** the second run finds the file as timber writes it, leaves it and exits 0

#### Scenario: Credentials leave the file as it is

- **WHEN** two policies declare the same channel patterns, and one names an installation applied in CI with a Nix cache's credential where the other names none
- **THEN** the two workflows' bytes are the same
