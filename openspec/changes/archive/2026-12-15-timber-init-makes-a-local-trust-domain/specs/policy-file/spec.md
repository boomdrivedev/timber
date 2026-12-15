## ADDED Requirements

### Requirement: A root may pin a trust domain by its first entry

A `[roots.<name>]` table MAY pin a trust domain by `domain`, the
domain's digest, `sha256:` and the lowercase hex of its first entry's
leaf. The profile SHALL read it at the revision it reads the policy
file at, never from a checkout, and the policy SHALL answer it among
the domains it pins
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A local domain pinned

- **WHEN** the file at a revision holds `[roots.local]` with `domain = "sha256:9be0…"`, 64 hexadecimal digits in all
- **THEN** the policy at that revision pins the domain `sha256:9be0…` under the root `local`

#### Scenario: A pin changed in the checkout alone

- **WHEN** the checkout's `.config/timber.toml` pins another digest under `[roots.local]` than the landed revision does
- **THEN** the policy pins the landed revision's digest

### Requirement: A member is never listed under a pinned domain

A `passkey` value that names a root whose table pins a trust domain
SHALL make the policy unreadable naming the signer's table and the
root, saying that a member listed by `passkey` is certified under a
trusted root's file (143).

#### Scenario: A member under a domain

- **WHEN** `[signers.chuck]` names `passkey = "mbr_7Q2@local"`, and `[roots.local]` names `domain = "sha256:9be0…"`
- **THEN** the policy is unreadable naming `[signers.chuck]` and `local`

## MODIFIED Requirements

### Requirement: A root is named by a file the repository holds

A `[roots.<name>]` table that names `trusted_root` SHALL name one
trusted root by it, the path of a file in the repository, relative to
its top, in Sigstore's trusted root form. The profile SHALL read that
file at the revision it reads the policy file at, never from a checkout
(143, `the-policy-is-read-from-a-landed-revision`).

#### Scenario: The account's root named

- **WHEN** the file at a revision holds `[roots.acme]` with `trusted_root = ".config/timber/roots/acme.json"`, and that revision holds the file
- **THEN** each member listed under `acme` is handed with that file's root, as the revision holds it

#### Scenario: A root changed in the checkout alone

- **WHEN** the checkout's `.config/timber/roots/acme.json` differs from the one the landed revision holds
- **THEN** each member listed under `acme` is handed with the landed revision's root

### Requirement: A root table that cannot be read is unreadable

A `[roots.<name>]` table naming neither `trusted_root` nor `domain`,
both, or a key besides them; a `trusted_root` that is not a path inside
the repository, or names a file the revision does not hold or that does
not parse as a trusted root; or a `domain` that is not `sha256:` and 64
lowercase hexadecimal digits, SHALL make the policy unreadable naming
the file, the revision and the table, with the parser's words where it
read one (58, 59).

#### Scenario: A root file the revision lacks

- **WHEN** `[roots.acme]` names `.config/timber/roots/acme.json`, and the revision read holds no such file
- **THEN** the policy is unreadable naming the file, the revision, `[roots.acme]` and the path

#### Scenario: A path outside the repository

- **WHEN** `[roots.acme]` names `trusted_root = "../acme.json"`
- **THEN** the policy is unreadable naming `[roots.acme]`, saying the path leaves the repository

#### Scenario: A domain of no digest's form

- **WHEN** `[roots.local]` names `domain = "sha256:9BE0"`
- **THEN** the policy is unreadable naming `[roots.local]` and `domain`, saying a domain is `sha256:` and 64 lowercase hexadecimal digits

#### Scenario: A root that names both

- **WHEN** `[roots.local]` names both `trusted_root` and `domain`
- **THEN** the policy is unreadable naming `[roots.local]`, saying a root names one of the two
