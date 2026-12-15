# Design

## Context

See proposal.md for why. The design rests on these claims:

- `ledger@bd1e88a8e3d3`, `trust-domain@bc6d4b308cca`, `principal@39275bcf038b` and `each-account-has-one-ledger-of-its-keys-and-its-stores-heads@89231d1144ef`: what a ledger, a trust domain and a principal are.
- `timber-manages-every-key-of-every-principal@8b0d90343d69`, `no-one-adds-a-key-for-another-person@817d5bd2a587`, `a-person-revokes-their-own-key-and-an-owner-revokes-any-members@204a9969d023`, `only-an-owner-adds-or-revokes-a-machines-key@fda3597b1d44`, `a-trust-domain-keeps-two-keys-that-sign-as-an-owner@bf6dbf725449` and `every-member-sees-every-public-key-and-each-change@dc58b156d026`: who may change a key, the owner's two keys, and what every member sees.
- `a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`, `each-principals-key-events-form-their-own-chain@e8b54a71c64c` and `a-policy-pins-its-trust-domain-by-its-first-entry@ef5317f04584`: the proof, the chain, the domain's digest and a principal's id.
- `a-person-signs-each-act-with-the-key-itself@e7f76c31c695`, `every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1` and `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@558a3b620d99`: a person signs with a touch, through weir-sign.
- `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`, `the-cloud-leads-each-stores-schema@a39b25c328db` and `each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`: the ledger's schema is the cloud's, published, and a tool writes only what its pinned stable set marks.
- Proposed, waiting on the person: `a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema@8a201d4123f0` and `the-trust-domains-ledger-is-the-module-domain-and-the-promotion-chains-seam-is-the-keeper@8efa34aa5f6b`, boomdrive-design's rulings of 2026-12-13 on this change; `a-local-trust-domain-holds-one-person-its-owner@3311438851e2`, decision 5; `a-later-keys-entry-is-signed-by-a-standing-key-and-by-the-new-key@c0bcaf7bad38` and `a-key-the-ledger-has-held-is-never-registered-in-it-again@5e88f2ea3bb9`, which boomdrive-cloud's ledger proposed. The design takes the last two as its own choice, so that every copy of a ledger checks the same entries.

The statement's vocabulary (requirements.md, section 3) still defines "ledger" as a channel's chain of promotions. The accepted term `ledger` wins: here "ledger" is the trust domain's, and the promotion chain is the keeper's.

What stands in the bolt at `ffe9c5fa`, the landing of `timber-init-makes-a-local-trust-domain`:

- `timber init` makes the host's local trust domain in the store `ledger_local` and registers the owner's second key. The core's `read` replays the ledger and counts the first entry and the owner's later keys, and `check` holds an entry to its rules before an append. The ledger takes no key past the domain's two owner keys, and no machine's key, and nothing revokes a key.
- The shell pins `boomdrivedev/schemas` at `24b8acb5260d`, whose `stores/ledger/marks.json` marks versions 1 and 2 stable. Version 2 holds `LocalDomainMade`, `LocalOwnerKeyRegistered`, `LocalOwnerKeyRevoked`, `MachineKeyRegistered` and `MachineKeyRevoked` (`a-local-domain-and-each-machines-keys-are-version-2-of-the-ledger`), and the generated events hold all five.
- The keeper's seam is `crates/timber-seams/src/ledger.rs`, with its profile in `crates/timber/src/profiles/ledger/drive/`; the change `timbers-promotion-chain-holds-each-signed-promotion` renames it to the keeper in a bolt of its own.
- The key service signer reads a KMS key's public half with the host's credentials (`crates/timber/src/profiles/signer/kms/`).

## Goals / Non-Goals

**Goals:**

- `timber keys` lists, adds and revokes every key of every principal of the local trust domain that `timber init` made, and every entry it writes is one that any copy checks again from the entry alone.
- The change builds on the init unit's ledger in the module `domain`, and no file of the keeper's changes.

**Non-Goals:**

- Anything of the init unit (decision 1).
- A ledger format of timber's own, or an event the published schema does not hold.
- A second person in a local domain (decision 5).
- A test of a hardware security key's touch. A key made in software signs as a security key signs in every test (decision 9).

## Decisions

### 1. The change builds on the init unit, and stops short where it lacks a part

The unit `timber-init-makes-a-local-trust-domain-that-policies-pin` lands in the bolt before this change. The change takes from it:

| Part | Where |
|---|---|
| The pinned published set, read through one variable of the shell | `devenv.yaml`, `devenv.lock`, `devenv.nix` |
| The ledger's events, generated from the pinned `stores/ledger/`, and their check | `crates/timber/src/profiles/domain/events/`, checked by `cli:ledger-generated` |
| weir's crates at one revision that holds weir-sign | `Cargo.toml` |
| The ledger's seam, `entries` and `append` after a head read, with `Entry`, `KeyEvent` and `Principal` | `crates/timber-seams/src/domain.rs` |
| The fake ledger, its unchecked write `holds`, the ledger's group, and a security key made in software, `SoftKey` through `SoftKeys` | `crates/timber-fakes/src/domain.rs`, `crates/timber-conformance/src/seams/domain.rs` |
| The store `ledger_local`, opened alone through weir-resident, as `LocalLedger` | `crates/timber/src/profiles/domain/` |
| `timber init`, the domain's first entry and its digest | `crates/timber/src/commands/init.rs` |
| The core's `read` and `check` of the first entry and the owner's later keys, their messages `domain_made`, `owner_registered` and `holds`, weir-sign in the core, and their tests | `crates/timber-core/src/domain.rs`, `crates/timber-core/Cargo.toml`, `crates/timber-core/tests/core/domain.rs` |

The apply's first task takes the bolt in and checks each part. Where the init unit landed a part under another name, the apply builds on it as landed. Where a part is missing, the apply stops short with `flume needs`, naming it, and does not build it.

- Not taken: build each part here where the init unit lacks it. The two units would build the ledger twice, and collide when they land.

### 2. The published set holds this change's events

The change writes four events of version 2 of the published `ledger`, which the pin at `24b8acb5260d` holds and marks stable (`a-local-domain-and-each-machines-keys-are-version-2-of-the-ledger`). Each names its principal's previous key event and the head its signer read, `size` and `head`:

| Event | Published as, with | Signed by |
|---|---|---|
| A person's later key, with the new key's own signature | `v2.LocalOwnerKeyRegistered`: `key`, `previous`, `size`, `head`, `signature`, `possession`, `at` | a standing key of the owner, and the new key |
| A person's key revoked | `v2.LocalOwnerKeyRevoked`: `key`, `previous`, `size`, `head`, `signature`, `at` | a standing key of the owner |
| A machine's key registered: the machine's name, an `ssh-ed25519` key or an `ecdsa-sha2-nistp256` key with its KMS key ARN | `v2.MachineKeyRegistered`: `machine`, `key`, `kms` for a KMS key, `previous` but for the machine's first, `size`, `head`, `by`, `signature`, `at` | a standing key of the owner, whose id `by` names |
| A machine's key revoked | `v2.MachineKeyRevoked`: `machine`, `key`, `previous`, `size`, `head`, `by`, `signature`, `at` | a standing key of the owner, whose id `by` names |

A local domain holds one person, its owner (decision 5), so the revoker of a person's key is the owner, and the key that revoked it is the signing key that its `sshsig` names.

Each signature is an `sshsig` in `timber-key` over lines that the published events give, each ending in a newline:

| Message | Lines |
|---|---|
| `owner-registered`, the init unit's | `timber-key/1`, `owner-registered`, the domain's digest, the key, `previous`, `size`, `head` |
| `holds`, the init unit's | `timber-key/1`, `holds`, the domain's digest, the key |
| `owner-revoked` | `timber-key/1`, `owner-revoked`, the domain's digest, the key, `previous`, `size`, `head` |
| `machine-registered` | `timber-key/1`, `machine-registered`, the domain's digest, the machine, the key, `kms` or an empty line, `previous` or an empty line, `size`, `head`, `by` |
| `machine-revoked` | `timber-key/1`, `machine-revoked`, the domain's digest, the machine, the key, `previous`, `size`, `head`, `by` |

The change keeps the init unit's pin and generates no event again. A machine's name is a lowercase letter and up to 62 lowercase letters, digits and hyphens, and a KMS key's ARN names the partition `aws`, a region, twelve digits and a key id that is a UUID or `mrk-` and 32 hexadecimal digits, as the published `shared.schema.json` gives them. The core refuses any other before a key signs, since the store's check would refuse it only after the touch.

- Not taken: pin `beta` on the bolt. A tool's main pins only stable (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

### 3. The module `domain`, in each crate

- `crates/timber-seams/src/domain.rs`: `KeyEvent` gains one variant for each event of decision 2, and `Principal` a machine with its name.
- `crates/timber-core/src/domain.rs`: `read` takes the entries and answers a `Domain`: its digest, each principal and its keys with their registration and revocation, each entry that counts for nothing with why, and the number of standing owner keys. The `ask_*` functions build the entry and its messages for an add or a revoke, refused by the rules before any key is asked to sign. `check` holds a signed entry to the domain before it is appended. `keys` answers the listing, and `add_person_key`, `add_machine_key` and `revoke` run a change as the init unit's `init` runs its own: they read the ledger, ask the ask, sign each message through weir-sign's `Keys`, hold the entry to `check` and append it after the head read, so each command asks the core one question (command-line: Each command calls the one core and renders its answer). The core takes weir-sign for `verify`, which reads nothing and runs nothing.
- `crates/timber-fakes/src/domain.rs`: the fake ledger's `holds`, as the init unit landed it, which holds an entry at the head with no check.
- `crates/timber/src/profiles/domain/`: the map between each new generated event and `KeyEvent`.
- `crates/timber/src/commands/keys.rs`: `timber keys`, `timber keys add` and `timber keys revoke`, each one question to the core; a machine's SSH key read from its public key file, and a KMS key's public half through `Kms::public_key` (decision 7).

No file under `crates/timber-seams/src/ledger.rs` or `crates/timber/src/profiles/ledger/` changes, so the keeper's rename and this change merge with no rename between them.

- Not taken: the store's events as the core's types. The core reads no store's form.

### 4. Every read checks every entry from the first

`timber keys`, and each add and revoke before it asks for a signature, reads the ledger whole and replays it through `read`. Each entry counts only where its signatures verify, through weir-sign's `verify` in the namespace `timber-key`, over the message rebuilt from its own fields, by the keys that its rule asks and that stand at its place. A person's signature carries the user-presence flag, which weir-sign checks. An entry that fails counts for nothing and is listed with why. A local ledger holds few entries, so a whole read costs little.

Before an append, `check` holds the signed entry to the same rules, and the seam's `append` takes it only after the head that `read` answered, so no entry is signed over a ledger that moved.

| Change | Signed by | Refused where |
|---|---|---|
| The domain's first entry (the init unit's) | its own key | — |
| A person's later key | a standing key of the person, and the new key | the key is no security key; the signing key stands for no person; the ledger holds or held the key; two keys sign as an owner, as the init unit's `read` takes no third |
| A person's key revoked | a standing key of the person or of an owner | — (a revoked key answers its revocation) |
| A machine's key registered | a standing key of an owner | the key is a security key; the signing key is no owner's; the ledger holds or held the key |
| A machine's key revoked | a standing key of an owner | the signing key is no owner's |

No rule refuses a revocation for the owner keys it leaves (`a-trust-domain-keeps-two-keys-that-sign-as-an-owner`, point 3).

- Not taken: the store's tables as the answer, with no replay. A host can write into its own copy (`a-key-event-counts-only-with-its-domains-proof`), so only a check of each entry's proof gives what counts.

### 5. A local domain holds one person, its owner

A person's first key comes only at a sign-in, or with `timber init` for the domain's owner (`no-one-adds-a-key-for-another-person`, `the-cloud-writes-a-first-key-only-at-a-sign-in`). A local domain has no sign-in. So its one person is the owner of its first entry, and its second owner key is the owner's second security key (`a-local-trust-domain-holds-one-person-its-owner`, proposed). No flag of `timber keys` names a person, and `--key` decides whose key an add registers.

### 6. The command line

```console
$ timber keys add --machine deploy --kms arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab --key ~/.ssh/id_ed25519_sk
registered ecdsa-sha2-nistp256 SHA256:Qm4… for machine deploy sha256:3c7d… at entry 3
$ timber keys
domain local sha256:9be0c1…
owner sha256:9be0c1…
  sk-ssh-ed25519@openssh.com          SHA256:Ab1…  entry 1
  sk-ssh-ed25519@openssh.com          SHA256:Cd2…  entry 2
machine deploy sha256:3c7d…
  ecdsa-sha2-nistp256                 SHA256:Qm4…  aws kms arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab  entry 3
$ timber keys revoke SHA256:Cd2… --key ~/.ssh/id_ed25519_sk
revoked sk-ssh-ed25519@openssh.com SHA256:Cd2… of owner sha256:9be0c1… at entry 4
warning: one key signs as an owner; a lost key leaves no owner who can sign
  add a second security key: timber keys add --security-key <file> --key <file>
```

`--key` names the signing key's file as `ssh-keygen -Y sign -f` takes it, its public half beside it as weir-sign reads it, as `timber init` takes its key. `ssh-keygen`'s own ask for a touch reaches the person on standard error. Ids are printed whole, since a policy pins them whole. Each command takes `--json` and exits 0, 1, 3 or 4 by its answer, and 2 on arguments it cannot read, as every command does.

- Not taken: revoke by the key's line. A fingerprint is what `timber keys` prints and what `ssh-keygen -l` gives.

### 7. A KMS key is read through the key service signer's client

`--kms <key ARN>` reads the key's public half with the KMS client that the key service signer makes, the host's credentials reached at the call, and takes it only where its spec is `ECC_NIST_P256` and its usage `SIGN_VERIFY`. The DER public key becomes an `ecdsa-sha2-nistp256` OpenSSH line. One function of `profiles/signer/kms/` gives it, which the signer's own read of the public half calls too.

### 8. Docs

`README.md` names `timber keys`. The site's signers guide, `site/src/content/docs/guides/integrations/signers.mdx`, gains the keys of a local trust domain after the init unit's section on `timber init`: the list, the warning, a machine's SSH or KMS key added, and a key revoked by its fingerprint.

### 9. Tests

- The core's rules run as units over the fake ledger, in `crates/timber-core/tests/core/domain.rs`, with keys made in software that sign as a security key signs, user-presence flag and all.
- The commands run as units in `commands/keys.rs`, bound to the fake ledger and to software keys through weir-sign's `Keys`, which `SshKeygen` binds in the binary.
- The binary tier runs only what needs no touch: `timber keys` on a fresh host is absent, and `timber keys add --security-key` with an `ssh-ed25519` key is refused before any key signs, in `crates/timber/tests/end_to_end/keys.rs`.

## Risks / Trade-offs

- [The init unit lands its parts otherwise than decision 1 assumes.] → The apply builds on what landed, and stops short where a part is missing.
- [The cloud's unit names its events or fields otherwise than decision 2 assumes.] → The apply maps the published events into the seam's `KeyEvent`, so only the profile's map follows them. Where a field that a spec asks for is missing, the apply stops short and names it.
- [A whole read of the ledger on each command grows with the ledger.] → A local ledger holds a few entries for each key. The account's path, with many members, reads the store's tables after its own check.
- [No test touches a hardware key.] → weir-sign's `SshKeygen` is boom's tested signer, and the software keys sign the bytes a security key signs.
- [A host user's agent can append an entry to `ledger_local` around timber.] → It counts for nothing without the signatures its rule asks (decision 4).

## Migration Plan

- No store changes form. `timber keys` reads and appends to the `ledger_local` that `timber init` made.
- A rollback leaves each entry in `ledger_local`. The init unit's `timber init` reads the domain's first entry alone.

## Size

About 2,000 changed lines, tests included and generated events left out: the seam's events 150, the core's rules 600 with 650 of tests, the profile's map 100, the commands 300 with 250 of tests, the KMS read 60 with 60 of tests, the binary tier and the docs 100.
