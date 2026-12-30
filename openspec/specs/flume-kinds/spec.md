# flume-kinds Specification

## Purpose
The kinds that timber gives flume, `timber/publish` and `timber/apply`: what
each runs in place of an agent, how it reads what its launch carries, and how a
run of one ends (`a-publish-names-what-runs-it-as-an-apply-does`,
`an-apply-runs-wherever-the-operator-binds-it`).

## Requirements

### Requirement: timber gives flume two kinds, each one command

timber's Boomdrive plugin SHALL hold the packages `flume/kinds/publish@1` and
`flume/kinds/apply@1`, each one statechart kind with one command stage and
the final states `done` and `failed`. Neither SHALL hold an agent, a prompt or a second command, and each
SHALL land nothing
(`a-kind-lies-with-the-tool-whose-program-it-runs-else-in-the-core-plugin`,
`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

#### Scenario: Each package read as flume reads it

- **WHEN** weir's reader of a kind reads each package, held at the identities `timber/publish@1` and `timber/apply@1`
- **THEN** each reads as that identity, a statechart kind that lands nothing, and its folder holds `kind.toml` alone

#### Scenario: A stage of an agent added

- **WHEN** the check of the packages reads a copy of `publish@1` that has a second state, a stage of one agent
- **THEN** it fails, naming the copy and the state

### Requirement: The publish kind publishes the branch and makes the policy's moves

The stage of `timber/publish@1` SHALL run `timber publish --params {{params}}`,
where flume fills in the path of the launch's parameters. So the run publishes
the newest merged commit of the branch, and then makes the policy's moves, as
`timber publish` with no revision does.

#### Scenario: A merge published by a computer

- **WHEN** the words of the stage, filled with the path of a file that names a drive and `main`, run in a worktree cut from `main`, on a branch of its own, where `main` landed a commit that no version holds
- **THEN** the run exits 0, the version is published, `beta` is moved to it, and the worktree's branch holds no new commit

#### Scenario: A launch with nothing to publish

- **WHEN** the same words run again at the same landing
- **THEN** the run exits 0, and no version is made and no channel is moved

#### Scenario: A newest landing that can't be known

- **WHEN** the same words run on a computer whose `[landing]` names no remote, and git names `origin` for `main`
- **THEN** the run exits 1 with the line to write in its output, and no version is made and no channel is moved

### Requirement: The apply kind puts one installation live and asks nobody

The stage of `timber/apply@1` SHALL run `timber apply --yes --params
{{params}}`. flume runs a command in a terminal, so the command SHALL say that
it asks nothing: no person need be there.

#### Scenario: A site put live in a terminal with nobody there

- **WHEN** the words of the stage, filled with the path of a file that names a drive, a component, the installation `live` and a start, run in a terminal where nobody types, and `live` runs an older version than its channel names
- **THEN** the version is put live and its report is signed, the run exits 0, and it waited for no answer

#### Scenario: A launch with nothing to put live

- **WHEN** the same words run again with no move of the channel since
- **THEN** the run exits 0, and the target is not handed the version again

### Requirement: Each kind takes every end of its command

The command stage of each kind SHALL take the exit 0, with nothing committed, to
the final state `done`, and every other end of its run to the final state
`failed`: another exit, a run that stopped with no exit, and one that began
otherwise than recorded. So no end of a run holds its launch, and flume's end
says that it failed, with the exit and the output's path
(`a-command-stages-failure-goes-on-only-where-its-kind-reads-it`).

#### Scenario: The transitions of each kind

- **WHEN** weir's reader of a kind reads the two packages
- **THEN** the command stage of each has two transitions, on the exit 0 to `done` and on `failed` to `failed`, and both states are final

#### Scenario: A kind that leaves an end untaken

- **WHEN** the check of the packages reads a copy of `apply@1` without its transition on `failed`
- **THEN** it fails, naming the copy and the end that nothing takes

#### Scenario: An apply that is refused

- **WHEN** the words of the apply's stage run for an installation whose channel's head lacks a claim that the policy requires
- **THEN** the run exits 1 with the refusal in its output, and nothing is put live

### Requirement: A kind names nothing of a computer or a repository

Neither package SHALL name a computer, a path outside itself, a drive, a branch,
a component, an installation or a version of timber. What differs from launch to
launch SHALL come from the launch's parameters alone
(`a-kind-names-nothing-a-host-owns`).

#### Scenario: One kind for every repository

- **WHEN** two launches of `timber/apply@1` name the component `site` at `live` and the component `docs` at `staging`
- **THEN** the same package runs both, and the words that flume runs differ in the path of the parameters alone

### Requirement: A kind holds nothing for a credential

Neither package SHALL hold a vault, a sign-in, a credential's name or value, or a
command that reads one, and no key of a launch's parameters SHALL carry one. Each
credential SHALL reach the target through `timber apply` alone
(`timber-keeps-no-credential`).

#### Scenario: A launch whose parameters carry a credential

- **WHEN** a launch of `timber/apply@1` carries the key `credentials` beside its four
- **THEN** the run exits 3 naming the key and not its value, and nothing is applied

### Requirement: The bytes of a kind's version stay as they are

A check SHALL hold each package to the content hash recorded for its version, as
weir's reader computes it, and SHALL fail naming the version where the two
differ. A change of what a package holds is a new version beside it, since a
lock fixes a kind by its hash (`nothing-from-outside-runs-unlocked`).

#### Scenario: A comment changed

- **WHEN** the check reads a copy of `apply@1` whose `kind.toml` has one more line of comment
- **THEN** it fails, naming `apply@1` and both hashes
