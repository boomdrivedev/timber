## MODIFIED Requirements

### Requirement: The environments' words are read

An environment's keys SHALL be C.10's words and `runs`, and no others:
its `channel`, `policy` (`auto` or `manual`, `auto` where unwritten),
`after`, a list of environment names of the same component, `target`,
`runs`, what runs its apply (`an-apply-runs-wherever-the-operator-binds-it`),
and, where the environment is manual, `approvers`, the signers that may
say yes, read as a channel's `approvers` is (C.10, as ruled at
boomdrivedev/blueprints 088430c).

#### Scenario: An environment naming its target

- **WHEN** `[environments.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An environment naming what runs its apply

- **WHEN** `[environments.site]` names `channel = "stable"`, `target.nix_cache = { attic = "fleet:site" }` and `runs = { kind = "timber/apply" }`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An environment with a target's own key

- **WHEN** `[environments.site]` names `channel = "stable"` and `bucket = "example-site"`
- **THEN** the channels are unreadable naming `[environments.site]` and `bucket`, and saying a target's settings sit in the target's table

#### Scenario: A target naming two profiles

- **WHEN** `[environments.site]` names `channel = "stable"` and a `target` table with the keys `nix_cache` and `bucket`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `target`

#### Scenario: A target whose profile names no table

- **WHEN** `[environments.site]` names `target = { nix_cache = "fleet:site" }`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `target`

#### Scenario: Approvers in a manual environment's table

- **WHEN** `[signers.ci]` is declared and `[environments.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["ci"]`
- **THEN** the channels answer lists `prod` bound to `stable`, and the policy for `prod` names `ci` as the one signer that may ask

#### Scenario: Approvers on an environment that moves on its own

- **WHEN** `[environments.site]` names `channel = "stable"` and `approvers = ["ci"]`, and no `policy`
- **THEN** the channels are unreadable naming `[environments.site]` and `approvers`

#### Scenario: An unknown policy word

- **WHEN** `[environments.prod]` names `policy = "sometimes"`
- **THEN** the channels are unreadable naming `[environments.prod]` and `sometimes`

### Requirement: An environment's words outside C.10 are unreadable

Any `policy` but `auto` or `manual`, or a `channel` the file does not
declare, give or make, SHALL be unreadable naming the table.
`approvers` on an environment that is not manual SHALL be unreadable
naming the table and the key, since no one says yes to it. Any key but
`channel`, `policy`, `after`, `target`, `runs` and `approvers` SHALL be
unreadable naming the table and the key, since a target's own settings
sit in the target's table and nowhere else (C.10).

#### Scenario: A channel the file does not give

- **WHEN** `[environments.site]` names `channel = "nightly"`, which the file neither declares, gives nor makes
- **THEN** the channels are unreadable naming `[environments.site]`

#### Scenario: A workflow named beside the environment's words

- **WHEN** `[environments.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `workflow = "deploy.yml"`
- **THEN** the channels are unreadable naming `[environments.site]` and `workflow`

## ADDED Requirements

### Requirement: An environment's `runs` names one of three bindings

An environment's `runs` SHALL be a table of exactly one key, `ci`,
`kind` or `schedule`, whose value is a string of at least one
character, and the profile SHALL answer it with the environment as
written: the repository's CI service, a kind, or a scheduler
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: The repository's CI

- **WHEN** `[environments.control-plane.production]` names `channel = "stable"` and `runs = { ci = "github-actions" }`
- **THEN** the environments answer `production` of `control-plane`, applied by the CI service `github-actions`

#### Scenario: A kind

- **WHEN** `[environments.cache]` names `channel = "beta"` and `runs = { kind = "timber/apply" }`
- **THEN** the environments answer `cache`, applied by the kind `timber/apply`

#### Scenario: A scheduler

- **WHEN** `[environments.close]` names `channel = "stable"` and `runs = { schedule = "dagu" }`
- **THEN** the environments answer `close`, applied by the scheduler `dagu`

### Requirement: An environment that writes no `runs` names nothing that runs its apply

An environment whose table writes no `runs` SHALL be read as written,
and the environments answer SHALL carry it with nothing that runs its
apply, never a binding the profile chose for it.

#### Scenario: A file from before `runs`

- **WHEN** `[environments.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`, and no `runs`
- **THEN** the environments answer `site` with its target and nothing that runs its apply

### Requirement: A `runs` outside its form is unreadable

A `runs` that is no table, that names no key or two, that names a key
but `ci`, `kind` and `schedule`, or whose value is no string or is
empty, SHALL make the channels and the environments unreadable, naming
the environment's table and the key, and saying that a binding names
`ci`, `kind` or `schedule` and no workflow, token or host.

#### Scenario: A workflow inside the binding

- **WHEN** `[environments.site]` names `runs = { ci = "github-actions", workflow = "deploy.yml" }`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `runs.workflow`, saying a binding names `ci`, `kind` or `schedule` and no workflow, token or host

#### Scenario: A host as the binding

- **WHEN** `[environments.site]` names `runs = { host = "deneb" }`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `runs.host`, saying a binding names `ci`, `kind` or `schedule` and no workflow, token or host

#### Scenario: Two bindings

- **WHEN** `[environments.site]` names `runs = { ci = "github-actions", kind = "timber/apply" }`
- **THEN** the channels and the environments are unreadable naming `[environments.site]`, `runs.ci` and `runs.kind`

#### Scenario: A binding given a table

- **WHEN** `[environments.site]` names `runs = { ci = { workflow = "deploy.yml" } }`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `runs.ci`

#### Scenario: A binding that is a string

- **WHEN** `[environments.site]` names `runs = "github-actions"`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `runs`

#### Scenario: An empty binding

- **WHEN** `[environments.site]` names `runs = {}`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `runs`

#### Scenario: A scheduler of no name

- **WHEN** `[environments.site]` names `runs = { schedule = "" }`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `runs.schedule`

### Requirement: A `ci` binding names a CI service the cloud starts

A `ci` binding SHALL name `github-actions`, the one CI service whose job
the cloud starts. Any other SHALL make the channels and the environments
unreadable, naming the environment's table and the service, and saying
that a CI service the cloud does not start is bound as a `schedule`
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: GitLab named as the CI

- **WHEN** `[environments.site]` names `runs = { ci = "gitlab" }`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `gitlab`, saying that a CI service the cloud does not start is bound as a `schedule`

### Requirement: A kind's and a scheduler's names are carried as written

The profile SHALL carry a `kind` binding's name and a `schedule`
binding's name as written, and SHALL judge neither but for being empty:
flume reads a kind's name when the cloud offers its launch, and nothing
starts a scheduler.

#### Scenario: A kind of another source at a version

- **WHEN** `[environments.cache]` names `runs = { kind = "acme/apply@2" }`
- **THEN** the environments answer `cache` applied by the kind `acme/apply@2`, as written

#### Scenario: A scheduler the profile does not know

- **WHEN** `[environments.box]` names `runs = { schedule = "systemd" }`
- **THEN** the environments answer `box` applied by the scheduler `systemd`, as written
