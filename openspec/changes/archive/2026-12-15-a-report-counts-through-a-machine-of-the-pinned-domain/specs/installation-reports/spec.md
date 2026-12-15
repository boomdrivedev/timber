## ADDED Requirements

### Requirement: A machine's report counts by its standing key for its instance

Where a roster gives an installation a machine, a report of it SHALL
count through a signer of every machine only where the key that signed
it stands for that machine in the host's copy of the pinned domain's
ledger. A key revoked, held by an entry that counts for nothing, or held
for an owner or another machine SHALL count it for nothing, and the
report stays attached
(`a-policy-signer-names-every-machine-of-its-domain-for-reports`).

#### Scenario: The machine's own key

- **WHEN** a roster gives the installation `mac-1` the machine `mac-1`, the policy lets `machines` report for every machine of the pinned domain, and `mac-1`'s standing `ssh-ed25519` key signs a report of `mac-1`
- **THEN** `mac-1`'s newest report is that report, counted through `machines`

#### Scenario: Another machine's key

- **WHEN** a roster gives `mac-1` the machine `mac-1`, and the standing key of the machine `mac-2` signs a report of `mac-1`
- **THEN** that report counts for nothing, and it stays attached

#### Scenario: A revoked key

- **WHEN** a roster gives `mac-1` the machine `mac-1`, `mac-1`'s key signs a report of `mac-1`, and an owner's entry then revokes that key
- **THEN** that report counts for nothing, and it stays attached

#### Scenario: A key whose entry counts for nothing

- **WHEN** a roster gives `mac-1` the machine `mac-1`, and the entry that registers `mac-1`'s key carries no owner's signature that verifies, and that key signs a report of `mac-1`
- **THEN** that report counts for nothing

#### Scenario: An owner's key

- **WHEN** a roster gives `mac-1` the machine `mac-1`, and the owner's security key signs a report of `mac-1`
- **THEN** that report counts through no signer of every machine

#### Scenario: A machine's key in a key service

- **WHEN** a roster gives `mac-1` the machine `mac-1`, the ledger holds `mac-1`'s KMS key with its public half, and that key signs a report of `mac-1`
- **THEN** the report counts through `machines`, and no request reaches KMS

### Requirement: A report counted through every machine names its machine

A report counted through a signer of every machine SHALL be answered
with that signer and the machine whose key made it, by the machine's
name and its id, read from the key through the ledger
(`who-signed-is-read-from-the-key`).

#### Scenario: The machine named

- **WHEN** `mac-1`'s newest report counts through `machines` by `mac-1`'s key
- **THEN** the answer names the signer `machines` and the machine `mac-1` with its id, the leaf of its first key event

### Requirement: An installation no roster gives a machine counts no machine's report

A report of an installation that no roster gives a machine SHALL count
through no signer of every machine, and the ledger SHALL not be read for
it. No target answers a roster yet, so this holds of every installation.
Where such signers are the policy's only reporters, the newest report
SHALL be absent naming the installation, saying that no roster gives it
a machine (126).

#### Scenario: A machine's report of srv

- **WHEN** the policy's only signer that may report is `machines`, every machine of the pinned domain, and the standing key of the machine `deneb` signs a report of `srv`
- **THEN** `srv`'s newest report is absent naming `srv`, saying no roster gives `srv` a machine, and the host's ledger is not read

#### Scenario: Another reporter beside every machine

- **WHEN** `deployer` and `machines` may each report, and `deployer` signed `srv`'s report
- **THEN** `srv`'s newest report is that report, counted through `deployer`, and the host's ledger is not read

### Requirement: A count with no copy of the pinned domain's ledger is unreadable

Where the host's copy of its trust domain's ledger holds no entry, is
of another domain than the root pins, or cannot be read, a count of a
report of an installation that a roster gives a machine SHALL be
unreadable naming the signer, the root and the pinned domain's digest,
with the ledger's words where it gave any
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A host of another domain

- **WHEN** a roster gives `mac-1` the machine `mac-1`, the root `local` pins `sha256:9be0…`, and the host's ledger is of the domain `sha256:4c1f…`
- **THEN** `mac-1`'s newest report is unreadable naming `machines`, `local`, `sha256:9be0…` and `sha256:4c1f…`

#### Scenario: A host with no ledger

- **WHEN** a roster gives `mac-1` the machine `mac-1`, and the host's ledger holds no entry
- **THEN** `mac-1`'s newest report is unreadable naming `machines`, `local` and `sha256:9be0…`, saying the host holds no copy of that domain's ledger

### Requirement: Every other check passes over a signer of every machine

A check of any claim but a report of an installation that a roster
gives a machine SHALL pass over a signer of every machine, and tell the
claim by the policy's other signers as before, never unreadable for it
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: Acceptance beside every machine

- **WHEN** the policy names `[signers.machines]` for every machine of `local` and `[signers.laptop]` with `kinds = ["provenance"]`, and acceptance requires provenance by `laptop`
- **THEN** a version whose provenance `laptop` made is accepted, as with no `machines`

#### Scenario: An after channel that only every machine may report for

- **WHEN** `eu` names `after = ["us"]`, and the only signer that may report is `machines`
- **THEN** each check of a version under `eu`'s policy refuses it naming the report of `us`, as where no signer may report
