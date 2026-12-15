# Proposal

## Why

timber is the root of signing: each trust domain has one ledger of each
principal's key events, and every tool checks a signature against it
(`each-account-has-one-ledger-of-its-keys-and-its-stores-heads@89231d1144ef`).
`timber keys` lists, adds and revokes every key of every principal in
the ledger
(`timber-manages-every-key-of-every-principal@8b0d90343d69`). The unit
`timber-init-makes-a-local-trust-domain-that-policies-pin`, before this
one in the bolt, makes the host's local trust domain and its first
entry. Past that entry, no key can be added, listed or revoked, so a
machine has no key in the ledger and a lost key cannot be revoked.

## What Changes

- **`timber keys`.** It lists the domain's digest and each principal of
  the local trust domain that `timber init` made: the owner and each
  machine, its id, the digest of its first key event
  (`principal@39275bcf038b`), and every key it holds or held, each with
  its type, its fingerprint, the entry that registered it and any
  revocation. It warns while fewer than two keys sign as an owner
  (`a-trust-domain-keeps-two-keys-that-sign-as-an-owner@bf6dbf725449`).
- **Each entry counts only with the domain's proof.** `timber keys`
  reads the ledger again from its first entry, and counts each key
  event only where its signatures verify by keys that stand at its
  place, an owner's among them where its rule asks
  (`a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`), and
  where it names its principal's previous key event
  (`each-principals-key-events-form-their-own-chain@e8b54a71c64c`).
- **`timber keys add`.** `--security-key` registers a later key of the
  person who signs, by an entry that a key standing for them signs and
  that the new key signs too
  (`no-one-adds-a-key-for-another-person@817d5bd2a587`). `--machine
  <name>` with `--ssh-key <file>` or `--kms <key ARN>` registers a
  machine's `ssh-ed25519` key or its `ecdsa-sha2-nistp256` key in AWS
  KMS, by an entry that an owner's key signs
  (`only-an-owner-adds-or-revokes-a-machines-key@fda3597b1d44`).
- **`timber keys revoke <fingerprint>`.** A person revokes their own
  key, and an owner revokes a machine's key, each by an entry that a
  standing key of the revoker signs
  (`a-person-revokes-their-own-key-and-an-owner-revokes-any-members@204a9969d023`).
  No revocation is refused for leaving fewer than two owner keys.
- **Each entry is signed in `timber-key`.** Each signature is an
  `sshsig` in the namespace `timber-key`, over the message that the
  published `ledger` schema gives for its event, made by a security key
  with a touch through weir-sign
  (`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@558a3b620d99`,
  `a-person-signs-each-act-with-the-key-itself@e7f76c31c695`).
- **The events are the cloud's.** Each key event is one that
  boomdrive-cloud's published `ledger` schema defines; timber defines
  none
  (`a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema@8a201d4123f0`,
  proposed, waiting on the person). The code is in the module `domain`
  of each crate
  (`the-trust-domains-ledger-is-the-module-domain-and-the-promotion-chains-seam-is-the-keeper@8efa34aa5f6b`,
  proposed, waiting on the person).

The apply waits for two things. The unit
`timber-init-makes-a-local-trust-domain-that-policies-pin` lands in the
bolt first, with the pinned published set, the store `ledger_local`,
the ledger's seam and the domain's first entry. And a stable set of
`boomdrivedev/schemas` holds the events of a person's later key, a
machine's key that an owner's key signs, and their revocations, which
boomdrive-cloud adds. The apply stops short, naming what is missing,
where either is not there.

Out of scope:

- `timber init`, the domain's first entry, its ask for a second key,
  the store `ledger_local`, the pin of the published set, and a
  policy's pin of the domain. They are the unit
  `timber-init-makes-a-local-trust-domain-that-policies-pin`, before
  this one.
- An account's ledger: the host's synced copy of `ledger_<account>`, a
  member's passkeys, other members, and adds and revokes through the
  route where a host posts a signed key entry. It waits on
  boomdrive-cloud's unit that adds that route, and is a later change of
  timber.
- Each store's signed head in the ledger, which the change
  `timber-writes-its-stores-signed-head-into-the-ledger` builds into the
  same module after this one
  (`each-store-writes-its-signed-head-into-the-ledger@c05191fb223a`).
- A local domain that joins an account by a mapping that both keys
  sign. It waits on the account's path.
- A check of an act's signer against the ledger: a move's signer read
  as a principal of the domain, and Boom's, Rollway's and sluice's
  checks. Each comes with a change of its own.
- A recovery of a lost key. A local domain has no sign-in, so its owner
  keeps two keys instead.
- An export of each principal's key chain and its check by `timber
  verify`. It waits on the change that exports the ledger.
- timber's Keys page at app.timber.dev, which is boomdrive-cloud's.

## Capabilities

### New Capabilities

- `principal-keys`: `timber keys`, its list of every key of every
  principal of the local trust domain, its check of each key event's
  proof, its adds and revokes, and the rules of who may change a key,
  each change an entry signed in `timber-key`.

### Modified Capabilities

- `seam-fakes`: the fake ledger takes an entry a test writes as held,
  so the core's check of each entry's proof runs over it.

## Impact

- New: `crates/timber/src/commands/keys.rs`; a module of the binary
  tier, `crates/timber/tests/end_to_end/keys.rs`; the core's tests of
  the rules, `crates/timber-core/tests/core/domain.rs`.
- Changed, each in the module `domain` that the init unit makes:
  `crates/timber-seams/src/domain.rs`, the key events of a later key, a
  machine's key and a revocation; `crates/timber-core/src/domain.rs`,
  the read of every key and the rules of who may change one;
  `crates/timber-fakes/src/domain.rs`, the fake ledger's unchecked
  write; `crates/timber/src/profiles/domain/`, the map of each new
  event.
- Changed: `crates/timber/src/profiles/signer/kms/`, one read of a KMS
  key's public half; where the init unit's pin holds none of this
  change's events, `devenv.yaml` and `devenv.lock`, the pin moved to a
  stable commit that holds them, and the generated events; `README.md`
  and the site's guide to signers.
- No file of the promotion chain's seam, `crates/timber-seams/src/ledger.rs`
  and `crates/timber/src/profiles/ledger/`, changes, so the change and
  the keeper's rename merge with no rename between them.
