## ADDED Requirements

### Requirement: A report names a fingerprint of each credential, never the credential

A report's body SHALL name, under `credentials`, each credential that
the apply used by its SecretSpec name, with its keyed fingerprint
(`installation-credentials`), and no `credentials` where the target
names none. No report, answer or event SHALL hold a credential, a store's
token or the fingerprint's key. A report of before, with no
`credentials`, SHALL read as made
(`each-report-names-a-fingerprint-of-each-credential-it-used@2453ac80da5c`).

#### Scenario: The site's report

- **WHEN** apply converges `live` of `site` with the credential `CLOUDFLARE_SITES`
- **THEN** the signed body's `credentials` maps `CLOUDFLARE_SITES` to `hmac-sha256:` and 64 hexadecimal digits, and neither the body nor the answer holds the credential

#### Scenario: A target of no credential

- **WHEN** apply converges `srv`, whose target names no credential
- **THEN** the body holds no `credentials`

#### Scenario: A report of before

- **WHEN** the installation's newest report was signed with no `credentials`
- **THEN** it is counted as any report is

## MODIFIED Requirements

### Requirement: A report claim says what runs where, and when

A report claim SHALL be about the index digest applied, and name the
revision the index names (13, rule core.9). Its body SHALL name the
installation and its component, the channel it follows, the version, the
digest the target reported, the time the target says it converged,
the moment of the apply that made it, read from the asker as a
promotion's is, and the fingerprint of each credential the apply used.

#### Scenario: The report's body

- **WHEN** the host reports `srv` of `swancloud-srv` on `srv`'s channel at `0.4.0`
- **THEN** its body names `srv`, `swancloud-srv`, the channel, `0.4.0`, the digest, the convergence time and the apply's moment
