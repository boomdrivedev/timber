## ADDED Requirements

### Requirement: Policy shows each signer of every machine under its root

`timber policy` SHALL show, beneath each root that pins a trust domain,
each signer of every machine that names that root, saying that every
machine of the domain reports through it. Its JSON SHALL carry each such
signer among the layout's signers with its root and the domain's
digest, value for value with the core's answer
(`a-policy-signer-names-every-machine-of-its-domain-for-reports`).

#### Scenario: Every machine of local shown

- **WHEN** `timber policy` runs at a head whose policy file holds `[roots.local]` with `domain = "sha256:9be0…"`, and `[signers.machines]` with `machines = "local"` and `kinds = ["report"]`
- **THEN** it shows `local` pinning `sha256:9be0…` and, beneath it, every machine of it reporting through `machines`, and with `--json` the layout's signer `machines` names the root `local` and that digest, and the exit is 0

#### Scenario: A pinned root no signer names

- **WHEN** `timber policy` runs at a head whose policy file pins `sha256:9be0…` under `[roots.local]` and names no signer of every machine
- **THEN** it shows `local` pinning `sha256:9be0…` and nothing beneath it, as before
