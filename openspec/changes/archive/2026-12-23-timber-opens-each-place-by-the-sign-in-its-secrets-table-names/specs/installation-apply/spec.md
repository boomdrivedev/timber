# Spec Delta

## ADDED Requirements

### Requirement: An apply that reads a key needs `[secrets]`

Where the target names a credential that is a key, and the policy at the
landed head holds no `[secrets]`, apply SHALL be refused naming the
installation, `[secrets]`, its `store` and its `sign_in`, and `timber init`
as what to run once they are landed. It SHALL be refused once desired
answered the head, with no credential read, nothing applied and no report
signed (`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: No table

- **WHEN** `site/live` names the credential `CLOUDFLARE_SITES`, and the landed policy holds no `[secrets]`
- **THEN** the apply is refused naming `site/live`, `[secrets]` and `timber init`, the target is asked neither current, apply nor report, and the kept address is not asked for

#### Scenario: No table and no key

- **WHEN** the landed policy holds no `[secrets]`, and the target names no credential
- **THEN** the apply goes on, and nothing is refused
