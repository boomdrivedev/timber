# release-binding Specification

## Purpose
What starts a repository's publish after a merge, as its policy names it in
one table, and what `timber publish` does where nobody names a revision
(`a-publish-names-what-runs-it-as-an-apply-does`).

## Requirements

### Requirement: `[publish]` names what starts a publish

`[publish]` SHALL hold `runs` alone, a table of exactly one key, `ci`, `kind`
or `schedule`, whose value is a name of at least one character. The policy
SHALL answer it as written. It holds for the repository: for its default
branch and for each branch that a channel pattern names
(`a-publish-names-what-runs-it-as-an-apply-does`).

#### Scenario: Each binding

- **WHEN** `[publish]` names in turn `runs = { ci = "github-actions" }`, `{ ci = "codebuild" }` beside a `[ci.codebuild]`, `{ kind = "timber/publish" }` and `{ schedule = "launchd" }`
- **THEN** the policy answers each time that binding, its name as written

#### Scenario: A name that timber does not judge

- **WHEN** `[publish]` names `runs = { kind = "acme/release@2" }`
- **THEN** the policy answers the kind `acme/release@2`

### Requirement: A policy with no `[publish]` names nothing that starts one

A policy that writes no `[publish]` SHALL answer that nothing starts a publish,
never a binding that timber chose for it, and SHALL read otherwise as it did.

#### Scenario: A policy written before the table

- **WHEN** a policy file holds no `[publish]` and an installation applied by `github-actions`
- **THEN** every answer of the policy reads, and what starts a publish is none

### Requirement: A `[publish]` outside its form is unreadable

A `[publish]` with no `runs`, or whose `runs` is no table, names no key or two,
names `preview`, or gives a value that is no string or is empty, SHALL make the
policy unreadable, naming `[publish]` and the key, and saying that it takes
`ci`, `kind` or `schedule`. A key that timber does not know SHALL be answered
as in every other table.

#### Scenario: A preview

- **WHEN** `[publish]` names `runs = { preview = "sluice" }`
- **THEN** the policy is unreadable naming `[publish]` and `runs.preview`

#### Scenario: A table with no binding

- **WHEN** the file holds an empty `[publish]`
- **THEN** the policy is unreadable naming `[publish]` and `runs`

#### Scenario: Two bindings

- **WHEN** `[publish]` names `runs = { ci = "codebuild", schedule = "launchd" }`
- **THEN** the policy is unreadable naming `[publish]`, `runs.ci` and `runs.schedule`

#### Scenario: A misspelled key

- **WHEN** `[publish]` names `run = { ci = "github-actions" }`
- **THEN** the answer names `[publish]` and `run`, and `runs` to write in its place

### Requirement: `[ci.codebuild]` names the build's project and region once

`[ci.codebuild]` SHALL hold `project` and `region` and no other key, each a name
in AWS's own form: a project of 2 to 150 letters, digits, `-` and `_` that
begins with a letter or a digit, and a region such as `us-west-2`. The policy
SHALL answer both as written. `[ci]` SHALL hold no table but `codebuild`.

#### Scenario: A project and its region

- **WHEN** the file holds `[ci.codebuild]` with `project = "acme-pool-release"` and `region = "us-west-2"`
- **THEN** the policy answers that project in that region

#### Scenario: A project given by its address

- **WHEN** `project` is `arn:aws:codebuild:us-west-2:111122223333:project/acme-pool-release`
- **THEN** the policy is unreadable naming `[ci.codebuild]` and `project`

#### Scenario: A region left out

- **WHEN** `[ci.codebuild]` names a `project` alone
- **THEN** the policy is unreadable naming `[ci.codebuild]` and `region`

### Requirement: A binding of codebuild needs its table

A policy whose `[publish]`, or whose installation, names `ci = "codebuild"` and
that holds no `[ci.codebuild]` SHALL be unreadable, naming the table that names
`codebuild` and `[ci.codebuild]`. A `[ci.codebuild]` that nothing names SHALL
read.

#### Scenario: An installation with no project

- **WHEN** `[installations.site]` names `runs = { ci = "codebuild" }`, and the file holds no `[ci.codebuild]`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `[ci.codebuild]`

#### Scenario: A table that waits for its use

- **WHEN** the file holds `[ci.codebuild]`, and no `runs` names `codebuild`
- **THEN** every answer of the policy reads

### Requirement: timber policy shows what starts a publish

`timber policy` SHALL print what starts a publish at the branch's landed head:
the binding and its name, and for `codebuild` the project and the region; or
that the policy names nothing, so that a workflow of the repository, a
scheduler or a person runs `timber publish`. With `--json` it SHALL carry the
binding as `publish` in the file's own form, and no `publish` where none is
named.

#### Scenario: A build in AWS

- **WHEN** `timber policy` runs, as text and with `--json`, at a head whose policy names `codebuild` with the project `acme-pool-release` in `us-west-2`
- **THEN** the text names `codebuild`, `acme-pool-release` and `us-west-2`, and the JSON's `publish` is `{ "ci": "codebuild" }`

#### Scenario: Nothing named

- **WHEN** `timber policy --json` runs at a head whose policy holds no `[publish]`
- **THEN** the document holds no `publish`

### Requirement: A publish with no revision takes the newest merged commit

`timber publish` with no revision SHALL publish the commit at the newest landing
of the branch that `--branch` names, read from the landing when the command
runs: of each component, the newest merge up to it that is built. Where the
landing answers it only as last fetched, the command SHALL be
unreadable with the landing's words, and SHALL publish nothing.

#### Scenario: Two merges since the last publish

- **WHEN** `main` landed `r2` and then `r3` since `r1` was published, each changing the component, and `timber publish` runs
- **THEN** it publishes `r3`, and the version's causes name the changes of both

#### Scenario: A remote that does not answer

- **WHEN** the landing answers `r2` as last fetched, with the remote's failure
- **THEN** the command is unreadable with those words, and nothing is published

#### Scenario: A branch with no landing

- **WHEN** `timber publish --branch bolt/x` runs and the landing holds no landing of `bolt/x`
- **THEN** it answers absent naming the branch

### Requirement: A publish with no revision then makes the policy's moves

After its publish, `timber publish` with no revision SHALL ask for the policy's
move on each version that it published, and then for the policy's move on the
reports and the requirements, as `timber follow` does, each an act of its own
after the publish. It SHALL do so also where it published nothing, so a move
that failed is made
(`mains-ci-job-runs-timber-follow-after-its-publish`).

#### Scenario: A version and its channel

- **WHEN** `timber publish` publishes `0.3.0` of `lib`, whose `beta` follows each publish
- **THEN** `beta` moves to `0.3.0`'s index, signed after the publish was recorded

#### Scenario: A page after a change that no publish took

- **WHEN** a merge that changed `lib` is built, a page of documents merged after it, and `timber publish` runs
- **THEN** `lib`'s version is made at the first merge's commit, and `beta` moves to it

#### Scenario: Nothing to publish and a move that failed

- **WHEN** `0.3.0` is published, `beta` is at `0.2.0` since its move failed, and `timber publish` runs at the same commit
- **THEN** nothing is published, and `beta` moves to `0.3.0`

#### Scenario: A second start

- **WHEN** `timber publish` runs twice at one commit
- **THEN** the second publishes nothing, moves nothing and exits 0

### Requirement: The moves of a publish are made by the newest landing's policy

`timber publish` with no revision SHALL make each move by the policy at the
branch's newest landing, the one that it publishes, whatever the checkout's own
branch holds, and SHALL leave that branch where it is
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A checkout behind a policy that forbids the move

- **WHEN** the checkout's `main` is one landing behind, its policy lets the host move `beta`, the newest landing's does not, and `timber publish` runs
- **THEN** the newest landing is published, the move of `beta` is refused and recorded with the newest landing as its revision, and `beta` stays where it is

#### Scenario: A checkout behind the same policy

- **WHEN** the checkout's `main` is one landing behind, both landings hold one policy that lets the host move `beta`, and `timber publish` runs
- **THEN** `beta` moves, its move names the newest landing as the revision of its policy, and the checkout's `main` stays where it was

### Requirement: A publish that can't know the newest landing moves nothing

Where `timber publish` with no revision can't know which landing of the branch
is the newest, it SHALL publish and move nothing, and SHALL say why. Where the
checkout or the bindings file is the cause, it SHALL say what to change there.

#### Scenario: A checkout that can't reach its remote

- **WHEN** the landing answers as last fetched, with the remote's failure
- **THEN** the command is unreadable with those words, says that a newer landing may be there whose policy is not known, and moves nothing

#### Scenario: A newest landing that lacks the checkout's

- **WHEN** the checkout's `main` is at a landing that the newest landing does not hold
- **THEN** the command is refused naming both commits and saying to bring the checkout's `main` to the landing's, and nothing is published or moved

#### Scenario: A landing that reads no remote

- **WHEN** `[landing]` names no remote, git names `origin` for `main`, and `timber publish` runs
- **THEN** it is refused naming `[landing]` and the `remote` line to write, and nothing is published

### Requirement: A second start undoes no person's move

`timber publish` with no revision SHALL ask for the move of an unchanged
component's newest version too. It SHALL leave a channel that held the version
and was moved from it since where it is, with nothing recorded.

#### Scenario: A channel that a person moved back

- **WHEN** `beta` moved to `0.3.0`, a person moved it back to `0.2.0`, and `timber publish` runs at the same commit
- **THEN** `beta` stays at `0.2.0`, and no refusal is recorded

### Requirement: The moves of a publish are made beside its answer

A component whose publish is refused SHALL stop the moves of its own version
alone. The command SHALL print the publish's answer and then each move's, and
with `--json` one document that holds the publish's answer as `publish` and the
moves as `follow`. Its exit SHALL be the worst of both. A publish refused whole
SHALL make no move.

#### Scenario: One of two components refused

- **WHEN** `timber publish --json` offers `lib` and refuses `web`
- **THEN** `lib`'s channels are answered under `follow`, none of `web`'s new version is, and the exit is a refusal's

#### Scenario: A revision not landed

- **WHEN** the branch's head is a commit that was not landed
- **THEN** the document holds the refusal, and no channel is moved

### Requirement: timber starts no build in AWS, and does not take its place

Where the policy names `ci = "codebuild"` for the publish, `timber publish` SHALL
be refused, with a revision or none; where the policy at the branch's landed head
names it for an installation, `timber apply` of that one SHALL. The refusal SHALL
name the table and the project, say that this timber starts no build in AWS, and
come before anything is signed, pushed, deployed or asked of AWS.

#### Scenario: A publish that a build runs

- **WHEN** `[publish]` names `codebuild`, and `timber publish` runs, and then `timber publish` with the landed revision
- **THEN** each exits 1 naming `[publish]` and `acme-pool-release`, and no version, record or tag is made

#### Scenario: An apply that a build runs

- **WHEN** `staging` names `codebuild`, and `timber apply staging` runs at a terminal
- **THEN** it exits 1 naming `staging`'s table and `acme-pool-release`, the person is asked nothing, and no target is asked

#### Scenario: Any other binding

- **WHEN** `[publish]` names a kind, a scheduler, `github-actions` or nothing, and `timber publish` runs on a computer
- **THEN** the computer publishes

### Requirement: An apply that a build in AWS runs says that the remote is away

Where the landing's remote does not answer, an apply of an installation that a
build in AWS applies SHALL, before a person at a terminal, be refused by the
policy as last read, and SHALL warn with the remote's words and with the commit
and the time that the policy is from. Where nobody can type a yes it SHALL be
unreadable, as every other apply is then.

#### Scenario: A person and a script with the remote away

- **WHEN** `[installations.cache]` names `ci = "codebuild"`, the remote does not answer, and `timber apply cache` runs at a terminal and in a script
- **THEN** the first is refused naming the build, with the remote's words and the policy's commit and time, and the second exits 3

### Requirement: A publish is refused by the policy of the newest landing

`timber publish` SHALL judge what `[publish]` names at the branch's newest
landing, whatever the checkout's own branch holds. Where that policy can't be
read, the one at the checkout's landed head SHALL count, and then the one at the
landed revision that the command names.

#### Scenario: A checkout whose branch has not landed, or is not there

- **WHEN** the newest landing of `main` names `codebuild`, and `timber publish` with that landed revision runs in a checkout whose `main` holds a commit that has not landed, and in one with no `main`
- **THEN** each exits 1 naming `[publish]` and `acme-pool-release`, and nothing is signed or published

#### Scenario: A checkout that is behind

- **WHEN** the newest landing of `main` names `codebuild`, the checkout's `main` is at an older landing that names nothing, and `timber publish` runs with no revision
- **THEN** it exits 1 naming `[publish]` and `acme-pool-release`, and nothing is published

#### Scenario: A newest landing that can't be read

- **WHEN** the landing does not answer which landing of `main` is the newest, the checkout's `main` has not landed, and `timber publish` names a landed revision whose policy names `codebuild`
- **THEN** it exits 1 naming `[publish]` and `acme-pool-release`, and nothing is published
