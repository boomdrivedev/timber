# environment-apply Specification

## Purpose
`timber apply` of one environment: found at the governed branch's landed
head, its target reached by the binding it names, the head of its
channel's chain judged under the channel's policy and handed to the
target as the verified version, nothing applied that the environment
already runs, an answer naming what was applied and what the target
reports, and no name moved and no store made (40, 42, 88 to 90).

## Requirements

### Requirement: Apply finds the environment at the landed head

The core's apply SHALL read the governed branch's head, landed, and the
component it is asked for, as a promotion reads them (65, 77, 123), and
SHALL find the environment of that name in that component among the
environments the policy answers at that revision (136, rule core.22).

#### Scenario: An environment the policy does not declare

- **WHEN** apply is asked for `cache` of `web`, and the policy at the landed head declares no environment `cache` in `web`
- **THEN** the answer is absent naming `cache` and `web`, and no target is asked anything

### Requirement: Apply reaches the target the environment names

An environment that names no target SHALL be absent naming the
environment's `target`. Where the policy at the landed head carries the
repository's definition of the adapter the target names, the core SHALL
ask the binding's maker for a target from it; otherwise it SHALL find
the target bound by that name, and absent naming the adapter where none
is (92). In each case no target SHALL be asked anything before.

#### Scenario: A target profile no binding holds

- **WHEN** the environment's target names the profile `bucket` and the binding holds no target of that profile
- **THEN** the answer is absent naming `bucket`, and no target is asked anything

#### Scenario: An environment with no target

- **WHEN** the environment names no target
- **THEN** the answer is absent naming the environment's `target`, and no target is asked anything

#### Scenario: The repository's definition first

- **WHEN** the environment's target names `alchemy`, the binding holds a target bound as `alchemy`, and the policy at the landed head carries the repository's definition of `alchemy`
- **THEN** the binding's maker is handed `alchemy` and that definition, and the target it makes is asked; the target bound as `alchemy` is asked nothing

#### Scenario: A definition the maker cannot read

- **WHEN** the policy carries the repository's definition of `fly`, and the maker answers it unreadable naming `[adapters.fly]` and `command`
- **THEN** the apply answers unreadable with those words, and no target is asked anything

### Requirement: Apply reads what the environment should run from its channel's chain

The core SHALL hand the target, as the head `desired` is given, the
digest of the index the head promotion of the environment's channel
moved to, read from the ledger's chain, never from resolving the
channel's store name (88, rules core.4, core.50). An empty chain SHALL
answer absent naming the channel, and no target SHALL be asked to apply
(31).

#### Scenario: An empty channel

- **WHEN** the environment follows `beta` of `web`, and the chain of `beta` of `web` holds no promotion
- **THEN** the answer is absent naming `beta` of `web`, and the target is asked to apply nothing

### Requirement: A target's desired must be the chain's head

A `desired` the target answers other than the chain's head SHALL be
refused naming both, and nothing SHALL be applied (40, rule core.16).

#### Scenario: A target that answers another digest than the head

- **WHEN** the chain's head moved `beta` to index `i2` and the target's desired answers `i1`
- **THEN** the apply is refused naming `i1` and `i2`, and the target is asked to apply nothing

### Requirement: Apply judges the head's claims before it hands over the version

The core SHALL judge the claims the policy for the environment's channel
requires, at the landed head, of the head's index before the target is
handed anything; a claim found wanting SHALL refuse the apply naming
that claim, the target asked to apply nothing (42, 58, rule core.29). No
apply path SHALL skip the judgment.

#### Scenario: A head whose claim is wanting

- **WHEN** the policy for `stable` requires a rebuild by `box`, and the index `stable`'s head names carries none
- **THEN** the apply is refused naming the rebuild and `box`, and the target was asked to apply nothing

### Requirement: Apply hands the target the verified version

Only once every claim is judged satisfied SHALL the core make the
verified version, the head's index, the version its promotion names, and
the version's tag, its name in the shared history, the component's
prefix followed by the version, and hand it to the target's apply (22,
90, 123).

#### Scenario: The channel's head applied

- **WHEN** the chain of `beta` of `web` has its head at `1.2.0`, every claim its policy requires is held, and the environment runs another version
- **THEN** the target is asked to apply `1.2.0` at its index, after the claims are judged, and the answer names the environment, `beta` of `web`, `1.2.0`, its index and the target's report

#### Scenario: The version's tag handed over

- **WHEN** the component `web` declares the prefix `web-v`, and the target is asked to apply the head `1.2.0`
- **THEN** the verified version it is handed names the tag `web-v1.2.0`

### Requirement: Apply does not apply what the environment already runs

Where the target's `current` answers the digest the chain's head names,
the core SHALL ask no apply, and the answer SHALL say the environment
runs that version already (89, 90).

#### Scenario: Already converged

- **WHEN** the target's current answers the index `beta`'s head names
- **THEN** no apply is asked, and the answer says the environment runs that version

### Requirement: Apply's answer

Apply's answer SHALL name the environment, its component, the channel
it follows, the version and index applied, what `current` answered
before, as a digest or its unread answer with the reason, and the
target's report after, or its answer where it gives none, in the one
form every surface renders (43, 57, 91, rule core.19). What stops the
target's apply SHALL be the answer, in the target's words verbatim (59).

#### Scenario: A target that cannot apply

- **WHEN** every claim is held and the target's apply answers unreadable with words of its own
- **THEN** the apply's answer is unreadable carrying those words verbatim

#### Scenario: A target that keeps no marker

- **WHEN** the head is applied to an environment whose target answers current and report unreadable, saying it holds no marker
- **THEN** the apply is asked, and the answer names the version applied with current before and the report after as those unreadable answers, never as converged

### Requirement: Apply moves no name and makes no store

Apply SHALL move no name (rules core.6, core.16), and SHALL make no
store, reading through a store binding that is opened and never made.

#### Scenario: No name moved

- **WHEN** an environment is applied
- **THEN** every name the store holds is at the digest it was at before

#### Scenario: No store made

- **WHEN** an environment is applied on a host whose bound layout does not exist
- **THEN** no layout is made

### Requirement: Apply is the same whatever runs it

The core's apply SHALL read nothing of what runs the environment's
apply: for an environment applied by a CI service, a kind or a
scheduler, or naming none, it SHALL ask the same seams in the same
order, apply the same version and answer the same, its report signed by
the host that ran it (`an-apply-runs-wherever-the-operator-binds-it`,
`a-report-is-signed-only-by-the-applying-host-beside-its-index`).

#### Scenario: An environment applied by CI, applied on a host

- **WHEN** apply is asked on a host for `cache`, whose policy names it applied by the CI service `github-actions`, and its channel's head carries every claim its policy requires
- **THEN** the target records the same calls and the same apply as for `cache` naming nothing that runs its apply, and the answer names the same version and report

### Requirement: No command starts what runs an apply

No command of timber SHALL start a CI job, offer a kind's launch or run
a scheduler for an environment, and no core crate SHALL hold a watcher
or a timer that applies one: what runs an environment's apply runs
`timber apply` (`the-core-starts-nothing-after-an-offer-or-a-landing`).

#### Scenario: A publish while an environment is applied by a kind

- **WHEN** a version is published over the fakes, and `cache`, following `beta`, is applied by the kind `timber/apply`
- **THEN** the fake target records no call, and the publish's answer names no apply of `cache`
