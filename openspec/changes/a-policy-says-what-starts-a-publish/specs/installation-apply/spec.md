# Spec Delta

## MODIFIED Requirements

### Requirement: No command starts what runs an apply

No command of timber but `timber apply` SHALL start what runs an apply, and that
one SHALL start only the build in AWS that the installation's `runs` names. None
SHALL start another CI job, offer a kind's launch or run a scheduler, and no core
crate SHALL hold a watcher or a timer that applies one: what runs an
installation's apply runs `timber apply` (`the-core-starts-nothing-after-an-offer-or-a-landing`).

#### Scenario: A publish while an installation is applied by a kind

- **WHEN** a version is published over the fakes, and `cache`, following `beta`, is applied by the kind `timber/apply`
- **THEN** the fake target records no call, and the publish's answer names no apply of `cache`

#### Scenario: A publish while an installation is applied by a build

- **WHEN** `timber publish` moves `beta`, and `cache`, which follows it, names `ci = "codebuild"`
- **THEN** no build of an apply is started, and `timber apply cache` starts one
