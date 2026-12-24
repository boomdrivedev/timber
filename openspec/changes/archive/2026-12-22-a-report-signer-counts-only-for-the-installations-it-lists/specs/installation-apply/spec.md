# Spec Delta

## ADDED Requirements

### Requirement: Apply's answer says where its report does not count

Where an apply signed a report and the policy at the landed head does not
let the host's signer claim a report of that installation, apply's answer
SHALL name the signer as one whose report is not counted, beside the
report's digest. The report SHALL be signed, recorded and attached as any
is (`a-report-is-signed-only-by-the-applying-host-beside-its-index`), and
the exit SHALL not change. Where the policy cannot say, the answer SHALL
carry its words (58).

#### Scenario: Production applied by staging's signer

- **WHEN** the host signs as `job`, which names `staging` alone, and applies `production`
- **THEN** `production` converges, its report is attached beside its index, and the text and the JSON name `job` as a signer whose report of `production` is not counted, with exit 0

#### Scenario: A report that counts

- **WHEN** the host signs as `mac`, which names `production`, and applies `production`
- **THEN** the answer names the report's digest and nothing uncounted

#### Scenario: Applied again

- **WHEN** `job` applies `production` a second time, and no counted report names the head's index
- **THEN** the target is asked no apply, a report is signed again, and the answer names `job` as before
