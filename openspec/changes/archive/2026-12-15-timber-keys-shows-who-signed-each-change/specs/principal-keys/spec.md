## ADDED Requirements

### Requirement: timber keys lists each change of a key with its time and its signer

`timber keys` SHALL list beneath each key one line for each change of
it, its registration and then any revocation, each naming the change,
its entry's number, the time its entry writes and the fingerprint of the
key that signed it, so a member reads who signed each change and when
(`every-member-sees-every-public-key-and-each-change`).

#### Scenario: A key registered and revoked

- **WHEN** the machine `deneb`'s key was registered at entry 3, written at `2026-12-13T10:30:00Z` and signed by the owner's key `owner`, and revoked at entry 5, written at `2026-12-13T11:00:00Z` and signed by the owner's key `spare`, and `timber keys` runs
- **THEN** beneath `deneb`'s key one line names `registered`, entry 3, `2026-12-13T10:30:00Z` and `owner`'s fingerprint, and the next names `revoked`, entry 5, `2026-12-13T11:00:00Z` and `spare`'s fingerprint, and it exits 0

#### Scenario: A standing key

- **WHEN** the owner's key `spare` was registered at entry 2 and no entry revoked it, and `timber keys` runs
- **THEN** beneath `spare` one line names its registration, and no line names a revocation of it

### Requirement: timber keys --json names each change of a key

`timber keys --json` SHALL name for each key, beside its `registered`
and `revoked` entry numbers, its `changes` in the order of their
entries, each with `change`, `registered` or `revoked`, its `entry`,
its `at` as its entry writes it, and `signed_by`, the fingerprint of
the key that signed it.

#### Scenario: The changes of a revoked key

- **WHEN** `timber keys --json` runs over a ledger whose entry 3 registered the machine `deneb`'s key, signed by `owner`, and whose entry 5 revoked it, signed by `spare`
- **THEN** `deneb`'s key names `registered` 3 and `revoked` 5, and two `changes`: `registered` at entry 3 with its entry's `at` and `owner`'s fingerprint, then `revoked` at entry 5 with its entry's `at` and `spare`'s fingerprint

#### Scenario: The changes of a standing key

- **WHEN** `timber keys --json` runs over a domain that `timber init` made
- **THEN** the owner's key names one change, `registered` at entry 1 with its entry's `at`, and no revocation

### Requirement: A change's signer is the standing key its signature counted by

The key that signed a change SHALL be the key whose signature made its
entry count: for the domain's first entry, its own key; for a later
change, the standing owner key whose signature verified, the revoked
key among them, and never a person's new key's own signature
(`who-signed-is-read-from-the-key`,
`a-key-event-counts-only-with-its-domains-proof`).

#### Scenario: The domain's first entry

- **WHEN** `timber init --key owner` made the domain, and `timber keys` runs
- **THEN** the registration of `owner` at entry 1 names `owner`'s fingerprint as its signer

#### Scenario: A person's later key

- **WHEN** `timber keys add --security-key spare --key owner` registered `spare` at entry 2, signed by `owner` and by `spare`, and `timber keys` runs
- **THEN** the registration of `spare` names `owner`'s fingerprint as its signer, and not `spare`'s

#### Scenario: A key that signs its own revocation

- **WHEN** `timber keys revoke SHA256:lost --key lost` revoked the owner's key `lost` at entry 4, and `timber keys` runs
- **THEN** the revocation of `lost` names `lost`'s fingerprint as its signer

#### Scenario: A machine's key registered by the owner's second key

- **WHEN** `timber keys add --machine deneb --ssh-key deneb.pub --key spare` registered `deneb`'s key at entry 3, with `spare` a standing owner key, and `timber keys` runs
- **THEN** the registration of `deneb`'s key names `spare`'s fingerprint as its signer

#### Scenario: An entry that counts for nothing

- **WHEN** the ledger's entry 2 registers a machine's key signed by a key that is not the owner's, and `timber keys` runs
- **THEN** entry 2 is listed as counting for nothing with why, and no key names a change at entry 2
