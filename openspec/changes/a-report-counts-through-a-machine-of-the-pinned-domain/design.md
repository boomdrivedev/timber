# Design

## Context

See proposal.md for why. The design rests on these claims:

- `a-policy-signer-names-every-machine-of-its-domain-for-reports@899f6acd1d7e`: the signer, `machines = "<root>"`, reports alone, a report counted only for the instance that the roster gives a machine whose key the domain's ledger holds.
- `a-policy-pins-its-trust-domain-by-its-first-entry@ef5317f04584`, `principal@39275bcf038b` and `trust-domain@bc6d4b308cca`: the pinned domain's digest, and a principal's id, the leaf of its first key event.
- `only-an-owner-adds-or-revokes-a-machines-key@fda3597b1d44`: a machine's key signs only for its machine.
- 126, the rule that a roster's instances are the target's and never the repository's.
- `a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`, `an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation@efe950d61624` and `who-signed-is-read-from-the-key@8f5b7f6df2db`: which keys stand, and who signed.
- `a-claim-counts-only-through-a-signer-the-policy-names@09dbf36006f2`, `a-listed-signer-that-cannot-be-read-is-unreadable@31746bbbf86c` and `a-read-of-what-timber-holds-reaches-no-signer-and-no-target@0d5927b9c20d`: how a claim is told.

What stands in the bolt at `ffe9c5fa`, the landing of `timber-init-makes-a-local-trust-domain`:

- The policy profile reads `[roots.<name>] domain` and answers the pinned domains through `Policy::domains`. A `[signers.<name>]` table names one verifier key, or a member by `passkey`.
- The core counts an installation's reports in `crates/timber-core/src/after.rs`: `reporters` takes the signers of the layout's answer whose kinds hold `report`, and `newest_of` tells each report through them with `tell` of `crates/timber-core/src/verify.rs`. Apply, status and the policy's move, `timber follow`, count alike.
- `tell` asks each bound signer profile whether it reads each listing, and answers unreadable where none does. The host key profile reads a listing of an SSH key's line, and the KMS profile a listing of a key ARN, whose public half it reads from KMS or, bound to reach no service, answers unreadable.
- The trust domain's ledger is the module `domain` of each crate. `timber init` binds the store `ledger_local` itself, as `LocalLedger`, which opens the store at its first read. The binding's `Seams` holds no domain ledger, though the fakes keep a `FakeDomainLedger`.

## Goals / Non-Goals

**Goals:**

- A report counts through a signer of every machine exactly where the decision says, and nowhere else.
- A policy that names such a signer judges every other claim as before, on every host, with no ledger read.
- The roster change hands the count one value, the machine an instance is, and changes nothing else of it.

**Non-Goals:**

- A roster, a pull profile, or a machine that signs its own report (proposal, out of scope).
- A report that counts for good before a revocation.
- A ledger of an account, or of a domain the host did not make.

## Decisions

### 1. The change builds on the keys unit, and stops short where it lacks a part

The unit `timber-lists-adds-and-revokes-every-key-of-every-principal` lands in the bolt before this change. The change takes from it:

| Part | Where |
|---|---|
| `KeyEvent::MachineRegistered` and `KeyEvent::MachineRevoked`, with the machine's name, its key, a KMS key's ARN and the owner who signed, and `Principal::Machine` | `crates/timber-seams/src/domain.rs`: `MachineRegistered { machine, key, kms, previous, head, by, signature, at }`, a KMS key's `key` its `ecdsa-sha2-nistp256` line and `kms` its ARN; `Principal::Machine` names a machine by its name |
| The map of each machine event to and from the published events | `crates/timber/src/profiles/domain/map.rs` |
| `read`, which replays the entries from the first and answers `Domain`: its digest, and each principal with its kind, a machine's name, its id and every key it holds or held, each with its ARN, its registration and its revocation, an entry counted only with the domain's proof | `crates/timber-core/src/domain.rs`: `Domain::principals`, each a `PrincipalKeys { kind, name, id, last_key_event, keys }`, each key a `HeldKey { key, fingerprint, kms, registered, revoked }` with `HeldKey::stands`; `Domain::machine` finds a machine by its name |
| The fake ledger's `holds`, the software keys `SoftKey`, and the tests' entries that register and revoke a machine's key signed by an owner's key | `crates/timber-fakes/src/domain.rs`, `crates/timber-core/tests/core/domain.rs`: `machine_by` and `machine_gone` |

The apply's first task takes the bolt in and checks each part. Where the unit landed a part under another name, the apply builds on it as landed and writes the name in this table. Where a part is missing, the apply stops short with `flume needs`, naming it, and builds none of it.

- Not taken: build the machine's key events here. The two units would build them twice and collide when they land.

### 2. The policy's signer of every machine

```toml
[roots.local]
domain = "sha256:9be0c1…"

[signers.machines]
machines = "local"         # every machine principal of local's domain
kinds    = ["report"]
```

The profile reads `machines` as a key of its own, as it reads `passkey`. Its value names a `[roots]` table that pins a domain. The table is unreadable, naming it, where:

- the root is named by no table, or its table names a `trusted_root` file;
- `kinds` holds any kind but `report`, or the table names `checks`;
- a `require` of `[acceptance]`, `[layout]` or a channel names the signer.

An approver is a member listed by `passkey`, so `approvers` already refuses it.

The profile answers the signer as a `NamedSigner` whose `id` is the table's name, whose `verified_by` is the root's name as written, whose kinds are `report`, and whose `machines` names the root and the domain's digest. The layout's answer carries it among the file's signers, in the file's order, as it carries every signer.

- Not taken: `kinds` given by the profile where the table writes none. The profile grants no kind by a rule of its own (policy-file: A signer claims only the kinds its table names).

### 3. The seam's types

`crates/timber-seams/src/claim.rs` gains, on `NamedSigner`, `machines: Option<Machines>`, skipped where none:

```rust
/// Every machine of a pinned domain, as a policy's signer names them for
/// reports alone; with `machine`, one machine's key, as the core lists it.
pub struct Machines {
    pub root: String,
    pub domain: Digest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<ListedMachine>,
}

/// One machine of the domain and one of its standing keys.
pub struct ListedMachine {
    pub name: String,
    pub id: Digest,
    pub key: KeyLine,
}
```

`KeyLine` is the domain module's. A listing with no `machines` writes the bytes it wrote before, so every envelope and every recorded policy reads the same. `arbitrary.rs` makes values of each for the seams' property test.

- Not taken: the layout's answer carrying signers of every machine in a list of their own. Every reader of a layout's signers would read two lists, and the after channel's requirement would need a second list too.

### 4. The count is handed the machine that the roster gives the installation

`newest_of` and `newest` take `machine: Option<&Digest>`, the id of the machine that the roster gives the installation whose reports they count. Apply, status and the policy's move hand none: no target answers a roster, so no installation is any machine's instance. The roster change hands the machine that its target's roster gives the instance, and changes nothing else of the count.

Where none is handed and the policy's only reporters are signers of every machine, `newest_of` answers absent naming the installation, saying that no roster gives it a machine. Where another reporter is listed, the reports count through it as before.

- Not taken: a machine's report counted for any installation. It departs from the decision, which counts it only for the machine's own instance, and lets one machine report for another.
- Not taken: the installation named as a machine is that machine's instance. The repository would declare the instance, against 126.
- Not taken: the roster built here. It is the roster change's, which waits on this one.

### 5. The listings of one machine, read from the host's copy of the ledger

Where `newest_of` is handed a machine and the reporters hold a signer of every machine, it lists, in that signer's place, one listing for each standing key of that machine, before it tells any report. A new module of the core, `crates/timber-core/src/machines.rs`, makes them:

1. It reads `Seams::domain`'s entries and replays them with the keys unit's `read`, so an entry counts only with the domain's proof.
2. It answers unreadable, naming the signer, the root and the pinned domain's digest, where the ledger answers unreadable, with its words; where it holds no entry, saying the host holds no copy of the domain's ledger; and where `read`'s digest is another, naming both.
3. It finds the principal of kind machine whose id is the one handed. A machine the domain does not hold gives no listing.
4. Each of that machine's keys that stands gives one listing: the signer's `id`, `verified_by` the key's line for an `ssh-ed25519` key and its ARN for a KMS key, kinds `report`, no checks, no root, and `machines` with the root, the domain and the machine's name, id and key line.

A revoked key, a key that an entry counting for nothing registered, an owner's key and another machine's key give no listing, so a report they signed counts through no signer of every machine. The listings carry the policy's signer's `id`, and one machine is listed for each count, so the signer that `tell` names is that machine.

The ledger is read for each count that needs it, and never otherwise, so a policy that names a signer of every machine opens no ledger on a host that counts no roster's report.

- Not taken: the ledger read at each tell of a report, to tell every machine's key. Every host that reads such a policy, main's CI job among them, would need a copy of the ledger, for reports that count for nothing until a roster gives a machine.
- Not taken: a revoked key's report counted where it was signed before the revocation. Only the ledger orders an act against a revocation, by the store's head that holds it, and the ledger holds no store's head until `timber-writes-its-stores-signed-head-into-the-ledger`.

### 6. Every other tell passes over a signer of every machine

`tell` sets aside each listing whose `machines` names no machine before it asks any profile whether it reads a listing. So acceptance, a layout, a promotion, a verdict and the after channel's requirement are told by the other signers as before. A listing that names a machine is told as any key's listing is.

The after channel's requirement of a report is told by `check.rs`, which hands no machine: no installation that an `after` names is a roster's instance. Where the only signer that may report is a signer of every machine, the requirement is told by none, and each version is refused naming the report, as where no signer may report.

- Not taken: the profiles taught to read a listing of every machine. A profile reads its own key's form, and no profile can verify by a domain.

### 7. A counted report names its machine

`Counted` gains `machine`, the name and the id of the machine whose listing counted it, none for any other signer, skipped in JSON where none. Status's answer of what an installation runs carries it beside the signer, value for value. A report of before reads the same.

### 8. A KMS key's report is told by the public half the ledger holds

A listing of a KMS key that names a machine carries the key's public half, the `ecdsa-sha2-nistp256` line the ledger holds. The verify half in `crates/timber-verify/src/profiles/signer/kms.rs` checks a DER-encoded P-256 signature over the envelope's pre-authentication encoding with that half, as it checks a half read from KMS, and reaches no service for that listing. The binary's KMS profile, bound to sign or to verify, and the profile bound to reach no service, each tell a carried half the same, before any listing they would read from KMS. A carried half that is no P-256 key is unreadable naming the listing.

- Not taken: the public half read from KMS. Status reaches no key service, and a host can lack the role to read another machine's key.

### 9. The binding holds the trust domain's ledger

`Seams` gains `domain: Box<dyn timber_seams::domain::Ledger>`. The host binding binds `LocalLedger` at the state folder of the binding's place, which opens `ledger_local` at its first read, so no command opens it at the binding. Every binding has a state folder: where none can be placed, `KeeperPlace::of` answers the binding absent naming `XDG_STATE_HOME` and `HOME`, before any seam is bound. The fakes' `seams` binds their `FakeDomainLedger`, and the conformance world and the fake binding rig, which make their `Seams` through it, bind it too.

- Not taken: the domain's ledger passed to each count apart from the binding. The core reaches every seam through the one binding (`the-host-binds-its-seams-in-one-file`).
- Not taken: a key of the host's bindings file that names the ledger. A host has one local ledger.

### 10. `timber policy` shows it

The text shows the signer beneath the root it names, in the section of the trust domains the policy pins, since the layout's text names its signers by their names alone:

```console
$ timber policy
…
trust domains
  local pins sha256:9be0c1…
    every machine of it reports through machines
```

The JSON carries the signer among the layout's signers, its `machines` as the seam writes it.

### 11. Docs

`site/src/content/docs/guides/integrations/signers.mdx` gains a section, after the local trust domain's, on a signer of every machine: the table, the one kind, that a report counts only by the machine's standing key for the instance that the roster gives it, and that no report counts through it until a target answers a roster.

### 12. Tests

- The core's tests, in `crates/timber-core/tests/core/machines.rs`, bind the verify crate's host key half and its KMS half, bound to reach no service, as the signers, with an `ssh-ed25519` key and a P-256 key made in the test, so each listing is told by its key. The fake domain ledger holds the owner's first entry and each machine's key registered and revoked by entries that a software owner key signs, as the keys unit's tests write them. `timber-core` takes `ssh-key` and `p256` from the workspace as dev-dependencies.
- The policy profile's tests are in `crates/timber/src/profiles/policy/file/tests.rs`, the KMS half's in `crates/timber-verify/src/profiles/signer/kms/tests.rs`, the binding's in `crates/timber/src/bindings/tests.rs`, and `timber policy`'s in `crates/timber/src/commands/policy.rs`.
- The binary tier runs nothing new: no roster gives a machine, so the binary has no count of a machine's report to run.

### 13. The construction's choices are proposed to Boom

Decisions 4 to 6 and 8 are choices of this change that a later reader would not find obvious: the listings of the one machine that the roster gives an instance, read from the host's copy at the count; a revoked key's report counted for nothing until the ledger orders the store's heads; every other tell passing over the signer; and a KMS key told by the ledger's public half. The apply proposes them to Boom as one decision, `a-machines-report-is-told-by-its-own-keys-in-the-hosts-ledger`, citing the decision it builds on, with this design as its origin.

## Risks / Trade-offs

- [No report counts through the signer until a target answers a roster.] → The decision counts a report only for the machine's own instance, and the roster change hands the machine. The core's tests show the count with a machine handed.
- [A revoked key's reports stop counting, so an installation's newest report can fall back to an older one.] → What runs is read from what counts. `timber-writes-its-stores-signed-head-into-the-ledger` lets a report under a head before the revocation count for good.
- [A host with no copy of the domain's ledger, main's CI job among them, cannot count a roster instance's report.] → It answers unreadable, naming the domain, and never passes over it. No count of this change needs a copy, and the account's ledger brings one to every host of the account.
- [A count that needs the ledger waits up to 30 seconds while another process holds `ledger_local`.] → Only a roster's count reads it, and the wait is `LocalLedger`'s as `timber init` takes it.
- [One key listed both by a key's line and as a machine's key.] → The first signer in the file's order makes the report, as for any two listings of one key today.

## Migration Plan

- No store, schema or event changes. A policy that names no signer of every machine is answered, written and recorded byte for byte as before.
- A rollback leaves each report attached. A build before this change reads `machines = "<root>"` as a verifier key that no profile reads, and answers it unreadable.

## Size

About 1,300 changed lines, tests included: the seam's types 80, the policy profile 120 with 200 of tests, the core's listings and count 220 with 400 of tests, the KMS half 80 with 100 of tests, the binding and the fakes 50, `timber policy` 40 with 40 of tests, the docs 50.
