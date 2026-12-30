# Spec Delta

## ADDED Requirements

### Requirement: An apply gets the same credentials whatever runs it

An apply that a kind runs on a computer SHALL get each credential as one in a
GitHub Actions job does: by the name that the installation gives it, from the one
place that `[secrets]` gives, for the one run. Only where the sign-in and the kept
address come from SHALL differ, as the requirements on a job's and a host's say
(`an-apply-reads-its-credentials-the-same-way-wherever-it-runs`,
`timber-gets-each-credential-through-secretspec`, `timber-keeps-no-credential`).

#### Scenario: One policy, applied both ways

- **WHEN** one policy's `live` names `credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }`, and it is applied once in a job and once by the words of `timber/apply@1` on a computer
- **THEN** the target's tool is handed `CLOUDFLARE_API_TOKEN` with the same value both times, and both reports name the same fingerprint of `CLOUDFLARE_SITES`

#### Scenario: One credential missing

- **WHEN** the place holds no `CLOUDFLARE_SITES`, and the same policy is applied both ways
- **THEN** both answer unreadable in the same words, which name `CLOUDFLARE_SITES`, `live` and the place, and neither runs the target's tool or signs a report

### Requirement: A computer's own variables give no credential

An apply on a computer SHALL take no value of the computer's own variables for a
credential or a sign-in that the policy names
(`an-apply-reads-its-credentials-the-same-way-wherever-it-runs`).

#### Scenario: A computer with values of its own

- **WHEN** the kind applies `live` on a computer whose own variables `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_SITES` and that of the place's sign-in hold other values
- **THEN** the place is opened by the sign-in that `timber init` kept, and the target's tool is handed the place's value; and where the place holds no `CLOUDFLARE_SITES`, the apply is unreadable and runs no tool
