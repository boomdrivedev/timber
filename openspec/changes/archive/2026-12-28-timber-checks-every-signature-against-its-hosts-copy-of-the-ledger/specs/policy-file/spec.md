# Spec Delta

## ADDED Requirements

### Requirement: A person is listed by their principal's id under a pinned domain

A `[signers.<name>]` table MAY list a person by `key`, the id of their
principal, `sha256:` and 64 lowercase hexadecimal digits, then `@`, then
the name of a `[roots]` table that pins a trust domain. The profile SHALL
hand that signer with the root's name and the domain it pins
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: A person listed

- **WHEN** `[signers.chuck]` names `key = "sha256:7c2f…@acme"` and `kinds = ["promotion"]`, and `[roots.acme]` names `domain = "sha256:4c1f…"`
- **THEN** the policy names a signer `chuck`, the principal `sha256:7c2f…` of the domain `sha256:4c1f…` under the root `acme`, who may claim a promotion

### Requirement: A person's listing outside its form is unreadable

A `key` with no `@`, whose id is of no digest's form, or that names a
root that no `[roots]` table holds or one that pins no trust domain, SHALL
make the policy unreadable, naming the file, the revision, the signer's
table and what is wrong with it (58).

#### Scenario: A root no table names

- **WHEN** `[signers.chuck]` names `key = "sha256:7c2f…@other"`, and the file holds no `[roots.other]`
- **THEN** the policy is unreadable naming `[signers.chuck]` and `other`

#### Scenario: A root of a trusted root's file

- **WHEN** `[signers.chuck]` names `key = "sha256:7c2f…@acme"`, and `[roots.acme]` names a `trusted_root` file
- **THEN** the policy is unreadable naming `[signers.chuck]` and `acme`, saying the root pins no trust domain

#### Scenario: An id of no digest's form

- **WHEN** `[signers.chuck]` names `key = "mbr_7Q2@acme"`
- **THEN** the policy is unreadable naming `[signers.chuck]`, saying a person is listed by their principal's id

### Requirement: `passkey` is no key of a signer's table

A `[signers.<name>]` table that names `passkey` SHALL make the policy
unreadable, naming the table, and saying that a person is listed by `key`
as `<principal id>@<root>`.

#### Scenario: A listing of before

- **WHEN** `[signers.chuck]` names `passkey = "mbr_7Q2@acme"`
- **THEN** the policy is unreadable naming `[signers.chuck]` and `passkey`, and saying how a person is listed

## MODIFIED Requirements

### Requirement: A root is named by a file the repository holds

A `[roots.<name>]` table that names `trusted_root` SHALL name one
trusted root by it, the path of a file in the repository, relative to
its top, in Sigstore's trusted root form. The profile SHALL read that
file at the revision it reads the policy file at, never from a checkout
(143, `the-policy-is-read-from-a-landed-revision`). No signer SHALL be
listed under such a root.

#### Scenario: The account's root named

- **WHEN** the file at a revision holds `[roots.acme]` with `trusted_root = ".config/timber/roots/acme.json"`, and that revision holds the file
- **THEN** the policy reads, and what a signature of it is over names `acme` with that file's digest, as the revision holds it

#### Scenario: A root changed in the checkout alone

- **WHEN** the checkout's `.config/timber/roots/acme.json` differs from the one the landed revision holds
- **THEN** what a signature of the policy is over names the digest of the landed revision's file

### Requirement: The profile answers what a signature of the policy is over

The profile SHALL answer the SHA-256 of the bytes of `.config/timber.toml`
at the revision asked, or of no bytes where the revision holds no file.
It SHALL answer each `[roots.<name>]` by its name and its `trusted_root`
path, with the SHA-256 of that file's bytes in the same tree, in order by
name. It SHALL answer each member that may claim a promotion, in the
file's order. Each file SHALL be read from the revision's tree, never from
a checkout.

#### Scenario: A file with one root

- **WHEN** the file at a revision names `[roots.acme] trusted_root = ".config/timber/roots/acme.json"` and `[roots.home] domain = "sha256:4c1f…"`, and lists `chuck` with `key = "sha256:7c2f…@home"` and `kinds = ["promotion"]`
- **THEN** the answer names the digest of the file's bytes, which hold the pinned domain, `acme` alone among the roots with its path and the digest of that root file's bytes, and `chuck` among the members

#### Scenario: A checkout's edit is not read

- **WHEN** a checkout's working tree holds a policy file or a root file that differs from the one at the revision asked
- **THEN** the digests answered are those of the files at the revision

#### Scenario: A root file that cannot be read

- **WHEN** a `[roots]` table names a file that the revision lacks
- **THEN** the answer is unreadable, naming the file, the revision and the table, as each answer of that revision is

## REMOVED Requirements

### Requirement: A member is listed under a root

**Reason**: A person is listed by their principal's id in a pinned trust domain, and no certificate authority certifies a member id.
**Migration**: List the person as `key = "<principal id>@<root>"`, under a root that names `domain`.

### Requirement: A member is never listed under a pinned domain

**Reason**: A person is listed under a pinned domain alone.
**Migration**: "A person's listing outside its form is unreadable" refuses the other root.
