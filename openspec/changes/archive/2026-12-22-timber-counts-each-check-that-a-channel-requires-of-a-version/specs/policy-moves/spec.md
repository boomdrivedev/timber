# Spec Delta

## MODIFIED Requirements

### Requirement: A channel wanting a requirement waits

On the move on requirements, where no version counts, a channel's
answer SHALL wait, naming the newest version judged and the first
requirement it wants, a soak with how long it ran, with nothing signed,
appended or recorded. On a publish or on reports, a version wanting a
required check, a test naming an installation, or a soak, SHALL wait in
the same way, and one wanting any other claim alone SHALL be refused as
before.

#### Scenario: stable waits on staging's soak

- **WHEN** `stable` is auto, bound to `beta` and requires a soak of `staging` for `48h`, and `staging` has run `1.4.1` or later for `20h`
- **THEN** `timber follow`'s answer for `stable` waits naming `1.4.3`, the soak of `staging`, `48h` and `20h`, and nothing is appended

#### Scenario: stable waits on a review on the move on requirements

- **WHEN** `stable` is auto, bound to `beta` and requires a review that no version `beta` held carries, and `timber follow` runs with no version
- **THEN** `stable`'s answer waits naming the newest version and the review, and no refusal is recorded

#### Scenario: A canary waits on its smoke check on reports

- **WHEN** `eu` comes after `us`, names no `soak_time` and requires a passed test of `smoke` on `us`, `us` last reported `0.4.0`, whose index carries no such test, and `timber follow` runs
- **THEN** `eu`'s answer waits naming `0.4.0` and the test, and no refusal is recorded

#### Scenario: A canary waits on a soak of its own on reports

- **WHEN** `eu` comes after `us`, names no `soak_time` and requires a soak of `us` for `2h` in its installation's `require`, `us` last reported `0.4.0`, converged ten minutes before, and `timber follow` runs
- **THEN** `eu`'s channel does not move, its answer waits naming `0.4.0` and the soak of `us`, and no refusal is recorded

#### Scenario: stable waits on its checks on a publish

- **WHEN** `stable` is auto, bound to `beta` and requires `cli:test-tools` and `cli:test-e2e`, and `timber follow 1.4.3` moves `beta` to a version at whose revision neither is recorded
- **THEN** `stable`'s answer waits naming `1.4.3` and both checks missing, `timber follow` exits 0, and no refusal is recorded

#### Scenario: A canary waits on a check on reports

- **WHEN** `eu` comes after `us` and requires the check `cli:test-e2e`, `us` last reported `0.4.0`, at whose revision `cli:test-e2e` is not recorded, and `timber follow` runs
- **THEN** `eu`'s answer waits naming `0.4.0` and `cli:test-e2e` missing, and no refusal is recorded

## ADDED Requirements

### Requirement: A channel that waits for checks alone moves by itself

An auto channel bound to another whose policy requires checks alone SHALL
move, at `timber follow` with no version and with no person's act, to the
newest version its bound channel held that is newer than its own and
meets every check
(`stable-moves-once-every-requirement-of-its-policy-holds`,
`mains-ci-job-runs-timber-follow-after-its-publish`).

#### Scenario: The newest version lacks one

- **WHEN** `stable` is at `1.4.0` and requires `cli:test-tools` and `cli:test-e2e`, `beta` held `1.4.1`, `1.4.2` and `1.4.3`, the first two meet both checks, and `1.4.3` meets `cli:test-tools` alone
- **THEN** `timber follow` moves `stable` to `1.4.2`

#### Scenario: A version that failed is passed over

- **WHEN** `cli:test-e2e` failed at `1.4.2`'s revision, `1.4.1` meets both checks, and `1.4.3` has no result
- **THEN** `timber follow` moves `stable` to `1.4.1`

#### Scenario: The cause of the move

- **WHEN** `timber follow` moves `stable` to `1.4.2` on both checks
- **THEN** its promotion names as its cause `beta`'s promotion to `1.4.2` and then each signed result that met a check, in the policy's order, by their digests

### Requirement: A wait for checks prints each one

`timber follow` SHALL print, on the line of a channel that waits for
checks, the version and each check not met as missing or as failed, and
SHALL carry them in its JSON.

#### Scenario: One missing and one failed

- **WHEN** `stable` waits for `1.4.3`, `cli:test-tools` missing and `cli:test-e2e` failed by `forge`
- **THEN** its line names `1.4.3`, `cli:test-tools` missing and `cli:test-e2e` failed by `forge`, and its JSON names both with the same standing
