## ADDED Requirements

### Requirement: A signer names every machine of a pinned domain

A `[signers.<name>]` table MAY name `machines`, the name of a `[roots]`
table that pins a trust domain, in place of a key. The profile SHALL
answer that signer as every machine principal of the domain the root
pins, with the root's name and the domain's digest, read at the
revision it reads the policy file at
(`a-policy-signer-names-every-machine-of-its-domain-for-reports`).

#### Scenario: Every machine of the local domain

- **WHEN** the file holds `[roots.local]` with `domain = "sha256:9be0…"`, and `[signers.machines]` with `machines = "local"` and `kinds = ["report"]`
- **THEN** the policy for a layout carries the signer `machines`, naming every machine of the domain `sha256:9be0…` under the root `local`, who may claim a report and nothing else

#### Scenario: A pin changed in the checkout alone

- **WHEN** the checkout's `.config/timber.toml` pins another digest under `[roots.local]` than the landed revision does, and `[signers.machines]` names `machines = "local"`
- **THEN** the signer `machines` names the machines of the landed revision's domain

### Requirement: A signer of every machine names a root that pins a domain

A `machines` value that names no `[roots]` table, or a root whose table
names a `trusted_root` file, SHALL make the policy unreadable naming the
file, the revision, the signer's table and the root, saying that a
signer of every machine is named under a root that pins a trust domain
(58).

#### Scenario: A root no table names

- **WHEN** `[signers.machines]` names `machines = "other"`, and the file holds no `[roots.other]`
- **THEN** the policy is unreadable naming `[signers.machines]` and `other`

#### Scenario: A root of a trusted root's file

- **WHEN** `[signers.machines]` names `machines = "acme"`, and `[roots.acme]` names `trusted_root = ".config/timber/roots/acme.json"`
- **THEN** the policy is unreadable naming `[signers.machines]` and `acme`, saying the root pins no trust domain

### Requirement: A signer of every machine claims a report alone

A `[signers.<name>]` table that names `machines` SHALL let its signer
claim a report and no other kind, since a machine's key signs only for
its machine. A `kinds` that holds any kind but `report`, or a `checks`,
SHALL make the policy unreadable naming the table and the kind or the
key (`only-an-owner-adds-or-revokes-a-machines-key`).

#### Scenario: A promotion given to every machine

- **WHEN** `[signers.machines]` names `machines = "local"` and `kinds = ["report", "promotion"]`
- **THEN** the policy is unreadable naming `[signers.machines]` and `promotion`, saying a signer of every machine claims a report alone

#### Scenario: A check given to every machine

- **WHEN** `[signers.machines]` names `machines = "local"`, `kinds = ["report"]` and `checks = ["cli:test"]`
- **THEN** the policy is unreadable naming `[signers.machines]` and `checks`

### Requirement: No require names a signer of every machine

A `require` entry, of `[acceptance]`, `[layout]` or a channel's table,
whose `signers` name a signer of every machine SHALL make the policy
unreadable naming the table and the signer, since that signer claims a
report alone and no `require` names a report (C.10).

#### Scenario: Every machine asked for provenance

- **WHEN** `[signers.machines]` names `machines = "local"` and `kinds = ["report"]`, and `[acceptance]` writes `require = [{ kind = "provenance", signers = ["machines"] }]`
- **THEN** the policy is unreadable naming `[acceptance]` and `machines`
