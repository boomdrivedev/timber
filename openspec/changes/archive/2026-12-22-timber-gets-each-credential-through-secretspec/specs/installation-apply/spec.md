## ADDED Requirements

### Requirement: Apply reads every credential before the target's tool starts

Once the head's claims are judged and desired answered the head, the
core SHALL read every credential that the target names, once for the
apply, before it asks current, apply or report. One that cannot be read
SHALL be the apply's answer, unreadable, with current, apply and report
not asked and no report signed. A target that names none SHALL read no
store (`an-apply-that-cannot-read-its-credential-changes-nothing@3d131708456e`).

#### Scenario: The second of two credentials unreadable

- **WHEN** a target names `AWS_STAGING` and `CF_PRODUCTION`, and the store holds `AWS_STAGING` alone
- **THEN** apply answers unreadable naming `CF_PRODUCTION`, the target is asked neither current, apply nor report, and no report is signed

#### Scenario: A head that does not count

- **WHEN** a claim the policy requires is not held
- **THEN** the apply is refused as before, and no credential is read

#### Scenario: A target of no credential

- **WHEN** the target names no credential
- **THEN** the apply runs with no store read and no fingerprint key made
