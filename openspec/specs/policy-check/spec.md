# policy-check Specification

## Purpose
`timber check`: a checkout read offline and with no key, and refused,
before a merge, for each thing in its `.config/timber.toml` that an apply
would refuse, and for each rule of a release that timber owns and the
checkout breaks.

## Requirements

### Requirement: timber check reads the checkout's policy alone

`timber check` SHALL read `.config/timber.toml`, and each root's file that
it names, from the working tree that holds the folder it runs in, and what
it reads there SHALL govern no act: each of those reads the policy landed
(`the-policy-is-read-from-a-landed-revision`). It SHALL
read no bindings file, open no key, credential or store, reach no network
and run no program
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

### Requirement: timber check refuses each part of a policy that an apply reads

`timber check` SHALL read the policy's declarations, its channels and
installations, the claims that `[acceptance]` and each followed channel
require, its `[workflow]` table and each installation's target, and SHALL
refuse each part that cannot be read. It SHALL answer every part it
refuses, each once, and a part that is refused SHALL hide no other.

#### Scenario: A bad installation

- **WHEN** `[installations.web.live]` names `runs = { ci = "jenkins" }`
- **THEN** it refuses, naming `[installations.web.live]` and `runs.ci`

#### Scenario: The table of the older form

- **WHEN** the file holds `[environments.web.live]` <!-- boom: allow environment -->
- **THEN** it refuses, naming that table and the `[installations]` table to write in its place

#### Scenario: A workflow table that cannot be read

- **WHEN** `[workflow]` names `action = "v1"`
- **THEN** it refuses, naming `[workflow]` and the full commit that `action` takes

#### Scenario: Two parts refused

- **WHEN** `[workflow]` names `action = "v1"`, and the installation `live` of `web` gives its target a setting that the adapter does not read
- **THEN** it answers two refusals, one naming `[workflow]` and one naming `live` and the setting

#### Scenario: A claim by a signer not named

- **WHEN** `[acceptance]` requires provenance by `laptop`, and the file names no signer `laptop`
- **THEN** it refuses, naming `[acceptance]` and `laptop`

### Requirement: timber check reads each target's settings by its adapter

`timber check` SHALL read each installation's target settings as the
adapter it names reads them: the repository's definition of that name,
else timber's own adapter. An adapter that neither gives SHALL be answered
absent naming it, since the check cannot judge its settings
(`a-gate-check-fails-what-it-cannot-read`).

#### Scenario: A setting the adapter does not read

- **WHEN** the installation `live` of `web` names `target.cloudflare_workers = { floder = "site" }`
- **THEN** it refuses, naming `floder`, `live` and `web`

#### Scenario: The repository's definition

- **WHEN** the file defines `[adapters.fly]` with no `apply`, and an installation names `target.fly`
- **THEN** it refuses, naming `[adapters.fly]` and `apply`

#### Scenario: An adapter that only a host defines

- **WHEN** an installation names `target.fly`, and neither the file nor timber defines `fly`
- **THEN** it answers absent naming `fly`, and exits 4

### Requirement: timber check refuses an installation that is applied and names no target

An installation that names `runs` and no `target` SHALL be answered
absent, naming the installation's target, as its apply answers it. One
that names neither SHALL pass, since nothing applies it.

#### Scenario: Runs with no target

- **WHEN** the installation `live` of `web` names `runs = { ci = "github-actions" }` and no `target`
- **THEN** it answers absent naming the target of `live` of `web`

#### Scenario: Neither runs nor a target

- **WHEN** the installation `staging` of `web` names `channel = "beta"` alone
- **THEN** it exits 0

### Requirement: Each refusal of timber check is one the reader can act on

`timber check` SHALL print each refusal as `.config/timber.toml: ` and the
words that name the entry and why. It SHALL exit 0 where it refuses
nothing, and otherwise with the exit of its worst answer, as each command
exits. With `--json` it SHALL print one document that holds each refusal
in the form every command prints one. Where it refuses nothing, it SHALL
name each installation and its adapter.

#### Scenario: A refusal printed

- **WHEN** `[installations.web.live]` names `runs = { ci = "jenkins" }`
- **THEN** a line of its output begins `.config/timber.toml: [installations.web.live]`, and it exits 3

#### Scenario: A policy that reads

- **WHEN** the policy declares the installation `live` of `web` through `cloudflare_workers`, and nothing in it is refused
- **THEN** it prints `live`, `web` and `cloudflare_workers`, and exits 0

#### Scenario: As JSON

- **WHEN** it runs with `--json` over a policy with two parts refused
- **THEN** it prints one JSON document whose two refusals each say unreadable, with the entry's words

### Requirement: The task that runs timber check is the repository's own

A repository SHALL run `timber check` from a task that it writes itself.
`timber init` SHALL write no task, and no file but the workflow
(`a-plugins-check-is-a-program-that-its-project-pins-and-runs`).

#### Scenario: A repository set up

- **WHEN** `timber init actions` runs in a repository whose runner is moon
- **THEN** `.github/workflows/timber.yml` is the one file it writes
