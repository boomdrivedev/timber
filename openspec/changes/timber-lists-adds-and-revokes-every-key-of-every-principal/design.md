# Design

## Context

See proposal.md for why. The design rests on these claims:

- `ledger@bd1e88a8e3d3`, `trust-domain@bc6d4b308cca`, `principal@39275bcf038b` and `each-account-has-one-ledger-of-its-keys-and-its-stores-heads@89231d1144ef`: what a ledger, a trust domain and a principal are.
- `a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign@c8048b6a46f6` and `a-trust-domain-keeps-two-keys-that-sign-as-an-owner@bf6dbf725449`: `timber init`, its first entry and its second key.
- `timber-manages-every-key-of-every-principal@8b0d90343d69`, `no-one-adds-a-key-for-another-person@817d5bd2a587`, `a-person-revokes-their-own-key-and-an-owner-revokes-any-members@204a9969d023`, `only-an-owner-adds-or-revokes-a-machines-key@fda3597b1d44` and `every-member-sees-every-public-key-and-each-change@dc58b156d026`: who may change a key, and what every member sees.
- `a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`, `each-principals-key-events-form-their-own-chain@e8b54a71c64c` and `a-policy-pins-its-trust-domain-by-its-first-entry@ef5317f04584`: the proof, the chain, the domain's digest and a principal's id.
- `a-person-signs-each-act-with-the-key-itself@e7f76c31c695`, `every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1` and `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@558a3b620d99`: a person signs with a touch, through weir-sign.
- `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`, `the-cloud-leads-each-stores-schema@a39b25c328db`, `each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246` and `each-stores-events-have-one-schema-and-one-generator`: the ledger's schema is the cloud's, published, and a tool writes only what its pinned stable set marks.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident` and `a-store-of-a-drive-is-named-by-its-store-and-its-drive`: how a store opens and is named.
- `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`: the fake ledger has no tests of its own.
- Proposed, waiting on the person: `a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema@8a201d4123f0` and `the-trust-domains-ledger-is-the-module-domain-and-the-promotion-chains-seam-is-the-keeper@8efa34aa5f6b`, boomdrive-design's two rulings of 2026-12-13 on this change; `a-later-keys-entry-is-signed-by-a-standing-key-and-by-the-new-key@c0bcaf7bad38` and `a-key-the-ledger-has-held-is-never-registered-in-it-again@5e88f2ea3bb9`, which boomdrive-cloud's ledger proposed. The design takes the last two as its own choice, so that every copy of a ledger checks the same entries.

The statement's vocabulary (requirements.md, section 3) still defines "ledger" as a channel's chain of promotions. The accepted term `ledger` wins: in this change "ledger" is the trust domain's, and the promotion chain is the keeper's.

What stands at the bolt's base, `e932f667`:

- timber has no trust domain, no ledger of keys, no `timber init` and no `timber keys`.
- The keeper's seam is `crates/timber-seams/src/ledger.rs`, with its one profile in `crates/timber/src/profiles/ledger/drive/`: timber's store `timber_<drive>`, opened through weir-resident, its events generated from `schema/v1/` of this repository and checked by `cli:schema-generated` through `examples/schema-generated/`. The change `timbers-promotion-chain-holds-each-signed-promotion` renames that seam to the keeper in a bolt of its own.
- Every weir crate is taken at weir's `76604699`, which holds no weir-sign and no reader of a published copy's `marks.json`. boom takes weir at `966eb7f1`, which holds both.
- boomdrive-cloud defines the ledger's schema, `ledger` version 1, on its bolt `each-accounts-ledger-is-one-object`. `boomdrivedev/schemas` publishes no `ledger` yet, and version 1 holds no local domain's first entry, no owner and no machine's key that an owner signs. boomdrive-design queued the cloud's unit that adds them.
- weir pins `boomdrivedev/schemas` as an input of its shell by commit, and reads it through one variable (weir's change `weir-builds-host-calls-from-the-published-schemas`, its decisions 1 and 2). No tool pins it yet.
- The key service signer reads a KMS key's public half with the host's credentials (`crates/timber/src/profiles/signer/kms/`).

## Goals / Non-Goals

**Goals:**

- A host's local trust domain, made by `timber init`, whose ledger timber writes in the published `ledger` schema.
- `timber keys` lists, adds and revokes every key of every principal of that domain, and every entry it writes is one that any copy checks again from the entry alone.
- The ledger is a seam of its own in the module `domain`, and no file of the keeper's changes.

**Non-Goals:**

- A ledger format of timber's own, or an event the published schema does not hold.
- The serving process leading `ledger_local` (decision 5).
- A second person in a local domain (decision 7).
- A test of a hardware security key's touch. A key made in software signs as a security key signs in every test (decision 11).

## Decisions

### 1. The apply builds against the published set, and waits for it

The ledger's events are boomdrive-cloud's. The apply pins the first commit of the `stable` branch of `boomdrivedev/schemas` whose `stores/ledger/` holds the events this change writes, and generates the Rust from it. Before that commit exists, the apply holds. Where the pinned set lacks a field that the specs ask for, the apply stops short and names it, and does not add it.

What the change needs of the published set, each event with the domain's digest and the principal's previous key event in its signed message:

| Event | Signed by |
|---|---|
| The domain's first entry: its owner, a person, and the owner's first security key | that key |
| A person's later key, with the new key's own signature | a standing key of the person, and the new key |
| A person's key revoked, naming who revoked it | a standing key of the revoker, the person or an owner |
| A machine's key registered: the machine's name, an `ssh-ed25519` key or an `ecdsa-sha2-nistp256` key with its KMS key ARN | a standing key of an owner |
| A machine's key revoked | a standing key of an owner |

The person's events take the messages of `a-later-keys-entry-is-signed-by-a-standing-key-and-by-the-new-key`: lines of `timber-key/1`, `registered`, `revoked` or `holds`, the domain's digest, the principal, the key and the previous key event. The machine's events take what the published schema gives. How a local domain names its principals inside an event, where the cloud names a member by the id it minted, is the schema's.

- Not taken: write the local domain's events now in a folder of timber's, and move to the cloud's later. A joined domain would carry entries of two forms (`a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema`).
- Not taken: pin `beta` on the bolt. The ruling holds the apply until a stable set holds the events, since a tool's main pins only stable (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

### 2. The published copy is a pinned input of the shell, read through one variable

As weir does: `devenv.yaml` gains the input `schemas`, `github:boomdrivedev/schemas/<commit>` with `flake: false`, and `devenv.nix` sets `env.TIMBER_PUBLISHED_SCHEMAS = "${inputs.schemas}"`. The URL names the commit, so no `devenv update` moves it unasked, and `devenv.lock` holds its hash.

weir's generator writes the ledger's Rust from `$TIMBER_PUBLISHED_SCHEMAS/stores/ledger` into `crates/timber/src/profiles/domain/events/`, which is committed. A new example, `crates/timber/examples/ledger-schema-generated.rs`, and its task `cli:ledger-schema-generated`, tagged `check-fast` and `check-static`, compare the two in memory as `cli:schema-generated` does, failing naming each file. A unit test of the domain profile calls the same check. A new example leaves `examples/schema-generated/` and its task to the keeper's rename.

The ledger's `SPOKEN` versions are listed beside the events, and a unit test holds each to a version that the pinned copy's `marks.json` marks `stable`, through weir-schema's reader of the marks.

- Not taken: a byte copy of `stores/ledger/` in timber's tree. It is a second copy, held to the commit only by a check over the network (weir's decision 1).
- Not taken: one example that checks both schemas. It would change the keeper's example, which the rename moves.

### 3. Every weir crate moves to one revision that holds weir-sign

`Cargo.toml` takes weir-sign, and every weir crate, at one revision of weir's main that holds weir-sign and the reader of `marks.json`: the revision boom takes, `966eb7f1`, or a later one of weir's main where `966eb7f1` does not build with timber. One revision keeps one copy of each weir crate in the build.

- Not taken: weir-sign alone at a second revision. Cargo would build two copies of `ssh-key` and of weir's shared crates.
- Not taken: `ssh-keygen` run by timber's own code. weir-sign is the family's one signer and check of a person's act (`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`).

### 4. The module `domain`, in each crate

Each crate names the ledger's code `domain`:

- `crates/timber-seams/src/domain.rs`: the `Ledger` trait with `entries` and `append`; `Entry`, a number, a leaf and a `KeyEvent`; `KeyEvent`, one variant for each event of decision 1; `Principal`, a person or a machine with its name and its id. Each derives the seams' serde and `Arbitrary`, so a round trip holds.
- `crates/timber-core/src/domain.rs`: the rules. `read` takes the entries and answers a `Domain`: its digest, each principal and its keys with their registration and revocation, each entry that counts for nothing with why, and the number of standing owner keys. `ask_*` build the entry and its messages for an add or a revoke, refused by the rules before any key is asked to sign. `check` holds a signed entry to the domain before it is appended.
- `crates/timber-fakes/src/domain.rs`: the fake ledger, in memory, with a write that holds an entry with no check and an unreadable switch, and a security key made in software (decision 11).
- `crates/timber-conformance/src/seams/domain.rs`: the ledger's group.
- `crates/timber/src/profiles/domain/`: the generated events, the store `ledger_local`, and the map between each generated event and `KeyEvent`.
- `crates/timber/src/commands/init.rs` and `keys.rs`.

No file under `crates/timber-seams/src/ledger.rs`, `crates/timber/src/profiles/ledger/` or `examples/schema-generated/` changes, so the keeper's rename and this change merge with no rename between them.

- Not taken: the store's events as the seam's types. `timber-seams` holds no generated code, and the core reads no store's form.

### 5. ledger_local opens alone through weir-resident, and never syncs

The profile opens `ledger_local`, the store `ledger` of the drive `local`, in `stores/ledger_local/` of timber's state folder, through weir-resident with no backend, for the command's length. It waits up to 30 seconds for a holder, as a command that opens timber's store alone does. The state folder is the one the binding hands the profile.

- Not taken: the serving process leads `ledger_local`. A key changes rarely, and the local store never syncs. The change `timber-writes-its-stores-signed-head-into-the-ledger` writes a head after each act of timber's store, which the serving process leads, so it brings the serving process to lead the ledger too.

### 6. Every read checks every entry from the first

`timber keys`, and each add and revoke before it asks for a signature, reads the ledger whole and replays it through `read`. Each entry counts only where its signatures verify, through weir-sign's `verify` in the namespace `timber-key`, over the message rebuilt from its own fields, by the keys that its rule asks and that stand at its place. A person's signature carries the user-presence flag, which weir-sign checks. An entry that fails counts for nothing and is listed with why. A local ledger holds few entries, so a whole read costs little.

Before an append, `check` holds the signed entry to the same rules, and the seam's `append` takes it only after the head that `read` answered. So no entry is signed over a ledger that moved.

| Change | Signed by | Refused where |
|---|---|---|
| The first entry | its own key | the ledger holds an entry |
| A person's later key | a standing key of the person, and the new key | the key is no security key; the signing key stands for no person; the ledger holds or held the key |
| A person's key revoked | a standing key of the person or of an owner | — (a revoked key answers its revocation) |
| A machine's key registered | a standing key of an owner | the key is a security key; the signing key is no owner's; the ledger holds or held the key |
| A machine's key revoked | a standing key of an owner | the signing key is no owner's |

No rule refuses a revocation for the owner keys it leaves (`a-trust-domain-keeps-two-keys-that-sign-as-an-owner`, point 3).

- Not taken: the store's tables as the answer, with no replay. A host can write into its own copy (`a-key-event-counts-only-with-its-domains-proof`), so only a check of each entry's proof gives what counts.

### 7. A local domain holds one person, its owner

(`a-local-trust-domain-holds-one-person-its-owner@3311438851e2`, proposed.) A person's first key comes only at a sign-in, or with `timber init` for the domain's owner (`no-one-adds-a-key-for-another-person`, `the-cloud-writes-a-first-key-only-at-a-sign-in`). A local domain has no sign-in. So its one person is the owner of its first entry, and its second owner key is the owner's second security key. No flag of `timber keys` names a person, and `--key` decides whose key an add registers. A second person joins once the domain joins an account.

### 8. The command line

```console
$ timber init --key ~/.ssh/id_ed25519_sk --second ~/.ssh/spare_sk
plug in your security key and touch it
domain local: sha256:9be0c1… (pin it in .config/timber.toml [roots])
owner sha256:9be0c1…: 2 security keys
$ timber keys add --machine deploy --kms arn:aws:kms:eu-west-1:111122223333:key/k1 --key ~/.ssh/id_ed25519_sk
registered ecdsa-sha2-nistp256 SHA256:Qm4… for machine deploy sha256:3c7d… at entry 3
$ timber keys
domain local sha256:9be0c1…
owner sha256:9be0c1…
  sk-ssh-ed25519@openssh.com          SHA256:Ab1…  entry 1
  sk-ssh-ed25519@openssh.com          SHA256:Cd2…  entry 2
machine deploy sha256:3c7d…
  ecdsa-sha2-nistp256                 SHA256:Qm4…  aws kms arn:aws:kms:eu-west-1:111122223333:key/k1  entry 3
$ timber keys revoke SHA256:Cd2… --key ~/.ssh/id_ed25519_sk
revoked sk-ssh-ed25519@openssh.com SHA256:Cd2… of owner sha256:9be0c1… at entry 4
warning: one key signs as an owner; a lost key leaves no owner who can sign
  add a second security key: timber keys add --security-key <file> --key <file>
```

`--key` names the signing key's file as `ssh-keygen -Y sign -f` takes it, its public half beside it as weir-sign reads it. `ssh-keygen`'s own ask for a touch reaches the person on standard error. Ids are printed whole, since a policy pins them whole. Each command takes `--json` and exits 0, 1, 3 or 4 by its answer, and 2 on arguments it cannot read, as every command does.

- Not taken: a prompt for the second key. `timber init` runs where no one answers a prompt too; `--second` and the warning's command ask instead.
- Not taken: revoke by the key's line. A fingerprint is what `timber keys` prints and what `ssh-keygen -l` gives.

### 9. A KMS key is read through the key service signer's client

`--kms <key ARN>` reads the key's public half with the KMS client that the key service signer makes, the host's credentials reached at the call, and takes it only where its spec is `ECC_NIST_P256` and its usage `SIGN_VERIFY`. The DER public key becomes an `ecdsa-sha2-nistp256` OpenSSH line. One function of `profiles/signer/kms/` gives it, which the signer's `GetPublicKey` reuses.

### 10. Docs

`README.md` names `timber init` and `timber keys`. The site's signers guide, `site/src/content/docs/guides/integrations/signers.mdx`, gains a section on the local trust domain: `timber init`, the domain's digest to pin, the owner's second key, and adding and revoking a machine's key.

### 11. Tests

- The core's rules run as units over the fake ledger, in `crates/timber-core/tests/core/domain.rs`, each with keys made in software that sign as a security key signs, user-presence flag and all, through a helper of `timber-fakes`.
- The commands run as units in `commands/init.rs` and `commands/keys.rs`, bound to the fake ledger and to software keys through a `Keys` seam of the command that weir-sign's `SshKeygen` binds in the binary.
- The ledger's group runs over the fake in the suite and over `ledger_local` in a scratch state folder in the domain profile's tests.
- The binary tier runs only what needs no touch: `timber keys` on a fresh host is absent, and `timber init` with an `ssh-ed25519` key is refused, in `crates/timber/tests/end_to_end/keys.rs`.

### 12. Boom

Decision 7 is the proposed invariant `a-local-trust-domain-holds-one-person-its-owner@3311438851e2`, which waits on the person. The change makes no other rule or decision of Boom's.

## Risks / Trade-offs

- [The cloud's unit names its events or fields otherwise than decision 1 assumes.] → The apply maps the published events into the seam's `KeyEvent`, so only the profile's map follows them. Where a field that a spec asks for is missing, the apply stops short and names it.
- [The move of every weir crate to `966eb7f1` or later changes weir-resident under timber's store for a drive.] → Its own task runs timber's crate tests before anything else builds on it.
- [A whole read of the ledger on each command grows with the ledger.] → A local ledger holds a few entries for each key. The account's path, with a ledger of many members, reads the store's tables after its own check.
- [No test touches a hardware key.] → weir-sign's `SshKeygen` is boom's tested signer, and the software keys sign the bytes a security key signs.
- [A host user's agent can append an entry to `ledger_local` around timber.] → It counts for nothing without an owner's signature (decision 6), and a local domain's witness is the git remote that holds the pinned domain.

## Migration Plan

- No store exists to migrate. `timber init` makes `ledger_local` on a host that runs it.
- A rollback leaves `ledger_local` in timber's state folder, which a release before reads nowhere.

## Size

About 3,000 changed lines, tests included and the generated events left out: the seam and its fake 350, the core's rules 700 with 700 of tests, the profile and its group 450, the commands 500 with 300 of tests, the pin, the weir move and the docs 150. It sits past the line at which a change is split; its parts land together, since the commands have nothing to read without the ledger and the ledger has no writer without the commands.
