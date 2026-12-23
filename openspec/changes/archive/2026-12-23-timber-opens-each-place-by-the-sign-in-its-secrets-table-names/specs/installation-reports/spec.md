# Spec Delta

## MODIFIED Requirements

### Requirement: A report names a fingerprint of each credential, never the credential

A report's body SHALL name, under `credentials`, each key that the apply
used by its SecretSpec name, with its keyed fingerprint
(`installation-credentials`), and no `credentials` where it used none. The
job's own token SHALL not be among them. No report, answer or event SHALL
hold a credential, a sign-in or the fingerprint's key. A report of before,
with no `credentials`, SHALL read as made
(`each-report-names-a-fingerprint-of-each-credential-it-used@d7b5525be1e4`).

#### Scenario: The site's report

- **WHEN** apply converges `live` of `site` with the credential `CLOUDFLARE_SITES`
- **THEN** the signed body's `credentials` maps `CLOUDFLARE_SITES` to `hmac-sha256:` and 64 hexadecimal digits, and neither the body nor the answer holds the credential

#### Scenario: A target of no credential

- **WHEN** apply converges `srv`, whose target names no credential
- **THEN** the body holds no `credentials`

#### Scenario: A report of before

- **WHEN** the installation's newest report was signed with no `credentials`
- **THEN** it is counted as any report is

#### Scenario: A GitHub release in a job

- **WHEN** a job converges `github` with the job's own token as `TIMBER_RELEASES`
- **THEN** the body holds no `credentials`
