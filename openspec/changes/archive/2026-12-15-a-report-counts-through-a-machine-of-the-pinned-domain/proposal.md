# Proposal

## Why

A report counts only through a signer that the policy names
(`a-claim-counts-only-through-a-signer-the-policy-names@09dbf36006f2`),
so today each machine that reports needs a `[signers]` line of its own.
A roster's instances are never written in the repository (126), so a
member's machine could never join a roster. The accepted decision
`a-policy-signer-names-every-machine-of-its-domain-for-reports@899f6acd1d7e`
lets one signer name every machine of a pinned trust domain, for
reports alone, and this change builds it.

## What Changes

- **A signer of every machine.** `[signers.<name>] machines = "<root>"`
  names every machine principal of the trust domain that
  `[roots.<root>]` pins
  (`a-policy-pins-its-trust-domain-by-its-first-entry@ef5317f04584`).
  Its `kinds` holds `report` alone. The policy file is unreadable where
  it gives the signer another kind or a check, where the root pins no
  domain, or where a `require` names the signer.
- **A report counts through it by the machine's own key.** A report
  counts through such a signer only where the key that signed it stands
  for a machine in the host's copy of the pinned domain's ledger, and
  only for the instance that the roster gives that machine. A machine's
  key signs only for its machine
  (`only-an-owner-adds-or-revokes-a-machines-key@fda3597b1d44`). A
  revoked key, a key of an entry that counts for nothing, an owner's key
  and another machine's key count the report for nothing, and it stays
  attached.
- **The roster's instance is handed to the count.** The core counts an
  installation's reports through the keys of the one machine that the
  roster gives the installation. No target of timber answers a roster
  yet, so no installation is any machine's instance, and no report
  counts through the signer until the roster change hands the machine.
  The newest report then answers absent, saying that no roster gives
  the installation a machine.
- **The ledger is read where a count needs it.** The binding holds the
  host's copy of its trust domain's ledger, `ledger_local`, opened at its
  first read. The core reads it only to count a report of an instance
  that the roster gives a machine. A host whose copy is of another
  domain, or that holds none, answers unreadable naming the root and
  the domain (`a-listed-signer-that-cannot-be-read-is-unreadable`).
- **A machine's key in a key service is told by the ledger.** The
  ledger holds a KMS key's public half, so a report that the machine's
  KMS key signed is told by that half, and no key service is reached
  (`a-read-of-what-timber-holds-reaches-no-signer-and-no-target`).
- **Every other check passes over it.** A check of a provenance, a
  verdict, a promotion or a layout passes over the signer, so a policy
  that names one judges every other claim as before.
- **`timber policy` shows it** beneath the root it names, as every
  machine of that domain reporting through it.

The apply waits for the unit
`timber-lists-adds-and-revokes-every-key-of-every-principal`, before
this one in the bolt, which gives each machine's key events and the
core's read of every principal and its keys. The apply stops short,
naming what is missing, where that unit is not in the bolt.

Out of scope:

- The roster: a target's answer of its instances, `roster = true`, and
  the machine that each instance is. They are the change
  `an-installation-with-a-roster-takes-each-members-machine`, which
  waits on this one and hands the count the machine.
- A machine that applies and signs its own report, through a pull
  profile. It comes with the roster change.
- A report that counts for good once its store's head is in the ledger
  before any revocation of its key
  (`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation`).
  It waits on `timber-writes-its-stores-signed-head-into-the-ledger`.
  Until then, a report by a revoked key counts for nothing.
- A host's synced copy of an account's ledger. It is a later change of
  timber, after boomdrive-cloud's route for it. This change reads the
  host's local domain alone.
- The check of a machine's report in a drive's export, in the page.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-file`: a signer of every machine of a pinned domain, its root,
  its one kind, and no `require` that names it.
- `installation-reports`: a report counted through a signer of every
  machine, by a standing key of the machine that the roster gives the
  instance; the newest report where no roster gives one; the ledger
  read only for such a count; every other check passing over it.
- `key-service-signer`: a listing that carries its key's public half is
  told by it, and reaches no service.
- `seam-contracts`: the types of a signer of every machine, and the
  binding's trust domain's ledger.
- `command-line`: `timber policy` shows a signer of every machine.

## Impact

- Seams: `crates/timber-seams/src/claim.rs`, the signer's `machines`;
  `crates/timber-seams/src/bind.rs`, the binding's `domain`;
  `crates/timber-seams/src/arbitrary.rs`.
- Policy: `crates/timber/src/profiles/policy/file/`.
- Core: `crates/timber-core/src/after.rs`,
  `crates/timber-core/src/verify.rs` and a module of the machine
  listings; `crates/timber-core/tests/core/`.
- Signers: `crates/timber-verify/src/profiles/signer/kms.rs` and
  `crates/timber/src/profiles/signer/kms/`.
- Bindings: `crates/timber/src/bindings/`, `crates/timber-fakes/src/lib.rs`,
  `crates/timber-conformance/src/world.rs` and `fakes.rs`.
- Commands: `crates/timber/src/commands/policy.rs`.
- Docs: `site/src/content/docs/guides/integrations/signers.mdx`.
- No store, schema or event changes. A rollback leaves every report
  attached as it was.
