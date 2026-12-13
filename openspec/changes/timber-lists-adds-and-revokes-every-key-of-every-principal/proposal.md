# Proposal

## Why

timber is the root of signing: each trust domain has one ledger of each
principal's key events, and every tool checks a signature against it
(`each-account-has-one-ledger-of-its-keys-and-its-stores-heads@89231d1144ef`).
`timber keys` lists, adds and revokes every key of every principal in
the ledger
(`timber-manages-every-key-of-every-principal@8b0d90343d69`). timber
has no ledger, no trust domain and no `timber init` yet, so no tool can
check a person's or a machine's key with no cloud
(`timber-needs-no-part-of-the-cloud-and-the-cloud-signs-no-timber-claim@2c5c4100e20c`).
This change gives timber the ledger of a local trust domain, which
timber writes on the host with no cloud
(`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign@c8048b6a46f6`),
and `timber keys` over it.

## What Changes

- **A local trust domain.** `timber init` makes the host's local trust
  domain. Its first entry registers the owner's security key, signed by
  that key with a touch. The digest of that entry is the domain's
  digest, which a policy pins
  (`a-policy-pins-its-trust-domain-by-its-first-entry@ef5317f04584`).
  `timber init` asks for a second security key, and registers it in the
  same run where it is given one
  (`a-trust-domain-keeps-two-keys-that-sign-as-an-owner@bf6dbf725449`).
- **The ledger's store.** The local domain's ledger is a store of
  timber's state, `ledger_local`, opened through weir-resident as
  timber's store for a drive is, and never synced. Its events are the
  `ledger` schema that boomdrive-cloud defines and publishes, read from
  a pinned commit of `boomdrivedev/schemas`. timber defines no ledger
  format of its own
  (`a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema@8a201d4123f0`,
  proposed, waiting on the person).
- **`timber keys`.** It lists the domain's digest and each principal: a
  person or a machine, its id, the digest of its first key event
  (`principal@39275bcf038b`), and every key it holds or held, each with
  its type, its fingerprint, the entry that registered it and any
  revocation. It reads the ledger again from its first entry, and counts
  each key event only with the domain's proof, an owner's signature
  (`a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`). It
  warns while fewer than two keys sign as an owner.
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
  published schema gives for its event, made by the person's security
  key with a touch through weir-sign, as Boom signs its acts
  (`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@558a3b620d99`,
  `a-person-signs-each-act-with-the-key-itself@e7f76c31c695`).
- **A seam of its own.** The ledger is a seam: its types, `Ledger`,
  `Principal` and `KeyEvent`, in `crates/timber-seams/src/domain.rs`,
  with a fake that runs the ledger's conformance group, and its one
  profile, the store `ledger_local`. The rules of who may change a key
  are the core's
  (`the-trust-domains-ledger-is-the-module-domain-and-the-promotion-chains-seam-is-the-keeper@8efa34aa5f6b`,
  proposed, waiting on the person).

The apply waits for the published set. boomdrive-cloud adds to its
`ledger` schema the events of a local domain's first entry, its owner,
a machine's key that an owner's key signs, and their revocations, and
publishes them in a stable set. The apply builds against that set, and
stops short where the set does not yet hold those events.

Out of scope:

- An account's ledger: the host's synced copy of `ledger_<account>`, a
  member's passkeys, other members, and adds and revokes through the
  route where a host posts a signed key entry. It waits on
  boomdrive-cloud's unit that adds that route and the events above, and
  is a second change of timber after this one.
- Each store's signed head in the ledger, and `timber ledger stores`.
  The change `timber-writes-its-stores-signed-head-into-the-ledger`
  builds them into the same module after this one
  (`each-store-writes-its-signed-head-into-the-ledger@c05191fb223a`).
  It also brings the serving process to lead the ledger, since it writes
  a head after each act.
- A local domain that joins an account by a mapping that both keys sign.
  It waits on the account's path.
- A check of an act's signer against the ledger: a timber policy's
  `[roots] domain` pin, a move's signer read as a principal of the
  domain, and Boom's, Rollway's and sluice's checks. Each comes with a
  change of its own once the ledger stands.
- A recovery of a lost key. A local domain has no sign-in, so the owner
  keeps two keys instead.
- An export of each principal's key chain and its check by `timber
  verify`
  (`each-principals-key-events-form-their-own-chain@e8b54a71c64c`). It
  waits on the change that exports the ledger.
- timber's Keys page at app.timber.dev, which is boomdrive-cloud's.

## Capabilities

### New Capabilities

- `trust-domain`: the host's local trust domain and its ledger: `timber
  init`, the store `ledger_local` in the published `ledger` schema, the
  domain's digest, each principal's id, and the domain's proof that
  each key event counts only with.
- `principal-keys`: `timber keys`, its list of every key of every
  principal, its adds and revokes, and the rules of who may change a
  key, each entry signed in `timber-key`.

### Modified Capabilities

- `seam-contracts`: the trust domain's ledger is a seam of its own
  beside Part B's eight, with its operations, its contract and its one
  profile.
- `seam-fakes`: the fake ledger.
- `conformance-suite`: the ledger's group.

## Impact

- New: `crates/timber-seams/src/domain.rs`;
  `crates/timber-core/src/domain.rs` and its tests;
  `crates/timber-fakes/src/domain.rs`;
  `crates/timber-conformance/src/seams/domain.rs`;
  `crates/timber/src/profiles/domain/`, with the events that weir's
  generator writes from the published `ledger` schema;
  `crates/timber/src/commands/init.rs` and `keys.rs`; a module of the
  binary tier.
- Changed: `devenv.yaml` and `devenv.lock`, the pinned
  `boomdrivedev/schemas`; `devenv.nix`, the variable that names it;
  `Cargo.toml`, every weir crate at one revision that holds weir-sign;
  `crates/timber/moon.yml`, the check of the ledger's generated events;
  the seams', the fakes' and the suite's lists of seams;
  `README.md` and the site's guide to signers.
- Dependencies: weir-sign, of weir's workspace.
- No code of the promotion chain's seam, `crates/timber-seams/src/ledger.rs`
  and `crates/timber/src/profiles/ledger/`, changes, so the change and
  the keeper's rename merge with no rename between them.
