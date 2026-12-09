## ADDED Requirements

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
