# Proposal

## Why

`timber promote --signed` and `timber policy --signed` read a member's
yes as a Sigstore bundle, whose short-lived key an account's certificate
authority certifies. A person signs with the key itself, and no such
authority exists
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`,
`a-person-signs-each-act-with-the-key-itself`), so no person can sign a
move or a change of approvers today. The keys stand in each account's
ledger, and a channel can move on its approvers' yes only once timber
checks the yes against its host's copy of that ledger.

## What Changes

- timber's serving process keeps its host's copy of each attached
  account's ledger in sync and takes its signed head. It reads the copy
  through weir's one reader and parses no form of the ledger
  (`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool`).
- **BREAKING** The policy lists a person as
  `key = "<principal id>@<root>"` under a root that pins a trust domain
  by its first entry
  (`a-policy-pins-its-trust-domain-by-its-first-entry`). `passkey` is
  no key of a signer's table any longer.
- **BREAKING** `timber promote --signed` and `timber policy --signed`
  read a DSSE envelope whose one signature is an `sshsig` of the
  person's own key in the namespace `timber-claim`, the form that the
  cloud's page signs. No signature of a person's act is read as a
  Sigstore bundle.
- The ask of a move and a change that waits each give the exact bytes to
  sign, so a person can sign at the machine with `ssh-keygen`.
- Each check tells a person's signature by the key that the ledger holds
  for them, and counts the act for good once its store's head that holds
  it is in the ledger before any revocation of its key
  (`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation`).
- A person's move is recorded in the channel's chain at once. The
  channel's name in the store follows, and an installation is applied,
  only once the move counts for good
  (`a-release-moves-only-on-a-yes-that-counts-for-good`).
- A signed policy whose key was revoked before its head entered the
  ledger counts for nothing.
- A host with no cloud checks its owner's signatures the same way against
  its own domain's ledger, `ledger_local`.
- timber moves to weir v0.5.0, the newest version, which holds the
  ledger's reader and the take of its head.

Out of scope, each with the change it waits on:

- Which members a team holds: `approvers` still names teams alone, and a
  channel that names a team still counts no one, until
  `a-channels-approvers-name-members`.
- Writing timber's store's signed head into `ledger_local`:
  `timber-writes-its-stores-signed-head-into-the-ledger`. Until it lands,
  a person's move in a store that never syncs waits.
- `timber keys` over an account's ledger:
  `timber-keys-works-an-accounts-ledger-through-the-cloud`; and a plain
  SSH key registered as a person's:
  `timber-takes-a-plain-ssh-key-as-a-persons-key`.
- The page's act in timber's store and timber's answer to it, which are
  events of the store's version 4.
- An apply of a person's move in a CI job. The cloud gives a job a sync
  token for `timber_<drive>` alone, so a job holds no copy of the ledger
  and such an apply is unreadable there. It waits on a change of the
  cloud's job tokens; an apply on an attached host works.

## Capabilities

### New Capabilities

- `account-ledger-copy`: the host's copy of an account's ledger: who
  opens and syncs it, how its head is taken, who asks it, and what an
  answer says where it cannot be read.
- `act-standing`: whether a person's act counts: where the act lies in
  its store, the key that signed it, and whether it counts for good, on
  its host, or for nothing.

### Modified Capabilities

- `passkey-signer`: the profile tells a person's signature by the key
  itself, held in the pinned domain's ledger, in place of a certificate.
- `policy-file`: a person is listed by `key` under a root that pins a
  domain; `passkey` leaves.
- `command-line`: `--signed` reads a DSSE envelope; the asks give the
  bytes to sign.
- `host-bindings`: every host binds the profile of a person's key and the
  keys' seam.
- `seam-contracts`: the keys' seam, the member's listing, verify's
  answer, the place of an act in the drive's store, and two refusals.
- `seam-fakes`: a fake of the keys' seam, and the member a test scripts.
- `drive-store`: the store answers where it holds an act.
- `domain-ledger`: the local ledger's entries of a store's head are read.
- `counted-policy`: approvers are compared by the domain that their root
  pins, and a signed policy by a revoked key counts for nothing.
- `move-checks`: a person's move is told by the ledger's key.
- `promotion`: the store follows a person's move once it counts for good;
  a recorded move given again is answered; a move that counts for nothing
  is signed again.
- `installation-apply`: an apply runs a person's move only once it counts
  for good.
- `channel-status`: a person's move is shown by its key's fingerprint.
- `consumer-layouts`: a layout counts a person's promotion against the
  host's copy.
- `conformance-suite`, `clause-coverage`: the signer group's scenario of
  a certificate's root gives way to one of a pinned domain, which cites
  143.

## Impact

- Code: `crates/timber-seams` (a new seam, `NamedSigner`, `Made`),
  `crates/timber-core` (`counted`, `check`, `promotion`, `apply`,
  `verify`), `crates/timber` (the profile of a person's key in place of
  `profiles/signer/passkey`, the keys' profile, `commands/serve`, the
  drive store's protocol, `commands/bundle.rs`, `promote`, `policy`),
  `crates/timber-verify` (the signer's table), the fakes and the
  conformance suite.
- Dependencies: weir's crates and LiveStore's fork move together to what
  weir v0.5.0 names, with the crates `weir-ledger` and `weir-tree` new,
  and `nix/git-crates.nix` with them. The Rust of timber's events is
  written again by weir v0.5.0's generator.
- The serving process's protocol moves to version 8.
- The site: the signers' and the self-hosting guides, the overview, how
  it works and the roadmap.
- Users: a policy that lists `passkey` is unreadable naming it. No
  policy of the family's repositories lists one.
