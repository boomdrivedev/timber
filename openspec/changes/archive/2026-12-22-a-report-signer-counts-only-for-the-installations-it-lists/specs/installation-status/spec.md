# Spec Delta

## MODIFIED Requirements

### Requirement: What an installation runs is its newest counted report

What an installation runs SHALL be its newest counted report among the
reports the drive store holds of that installation and component, with its
version, its index, the time the target says it converged, the apply's
moment, the claim's digest and its signer (43, 91, 98). It SHALL never
be asked of a target or of the store (60). Where no report counts, it
SHALL be absent naming the installation, saying so where the policy lets
no signer claim one of it (58).

#### Scenario: Two reports, the later counted

- **WHEN** `srv` reported 0.3.0 from an apply at 10:00 and 0.4.0 from an apply at 11:00, both by a signer whose kinds hold `report`
- **THEN** `srv` runs 0.4.0, with the converged time its report names, and the fake target records no call

#### Scenario: A report by a signer that may not report

- **WHEN** the only report of `srv` is signed by a signer whose kinds lack `report`
- **THEN** what `srv` runs is absent naming `srv`, and its state is unread with that reason

#### Scenario: A policy that lets no signer report

- **WHEN** the policy lists no signer with `report` among its kinds
- **THEN** what each installation runs is absent, saying the policy lets no signer claim a report

#### Scenario: A later report by another installation's signer

- **WHEN** `mac`, which names `production`, reported `production` at 0.3.0, and `job`, which names `staging` alone, later reported `production` at 0.4.0
- **THEN** `production` runs 0.3.0, by `mac`

### Requirement: A report counts without reaching a signer

A report SHALL count only through a signer the policy's answer for a
layout lists as one that may claim a report of its installation, told by
the signer profiles bound verify-only, none of which reaches a key
service (116, rule core.7, 60, C.7). Status SHALL tell the reports
newest first and stop at the first that counts. A report whose signer
cannot be told before one counts SHALL make what the installation runs
unreadable naming what could not be told, never passed over (rule
core.42).

#### Scenario: A report only a key service could tell

- **WHEN** `srv`'s newest report carries a P-256 signature and the policy lists its signer by a KMS key ARN
- **THEN** what `srv` runs is unreadable naming the key, saying status reaches no key service, and no request reaches KMS

#### Scenario: An older report that cannot be told

- **WHEN** `srv`'s newest report counts through a host key and an older one carries a signature only a key service could tell
- **THEN** `srv` runs the newest report's version, and the older one is never told

#### Scenario: A listing this host cannot read, for another installation

- **WHEN** the policy lists a signer that no bound signer profile reads, naming `production` alone, `staging`'s newest report counts through a host key, and the drive store holds a report of `production`
- **THEN** `staging` runs that report's version, and what `production` runs is unreadable naming the listing
