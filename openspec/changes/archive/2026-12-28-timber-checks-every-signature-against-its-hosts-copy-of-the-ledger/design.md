# Design

## Context

See proposal.md for why. What shapes the approach:

- `commands/bundle.rs` reads a Sigstore bundle into an `Envelope`, and
  `profiles/signer/passkey` tells it by a certificate under a trusted
  root's file. The core tells every claim through `verify::tell_run`, and
  a person's move or signed policy through `counted::signed`,
  `counted::signed_by` and `check::signed`.
- The core reads the host's own domain through `Seams.domain`
  (`ledger_local`), and `domain::read` folds its key events.
- weir's reader, `weir_ledger::Ledger`, reads a copy that
  `weir_resident` opened and synced with the cloud. It answers a copy
  with no backend as `NoBackend`, so it does not read `ledger_local`.
- The serving process leads timber's stores, and a command asks it over
  `drive-store.sock` (`commands/serve/drive_store.rs`, protocol 7).
- `Chain` and `HeldSignedPolicies` carry envelopes with no event number.
- The cloud's object of a synced store writes the store's head into the
  account's ledger, at most once an hour. The first head after a quiet
  hour is written at once.
- The cloud's page signs a claim as DSSE's JSON envelope with one
  signature: `keyid` the key's fingerprint, `sig` the base64 of the
  `SSHSIG` blob, in `timber-claim`, over DSSE's encoding (its spec
  `answer-claims`). timber's host key signs in the same namespace.

## Goals / Non-Goals

**Goals:**

- One rule in the core says how a person's act stands, for a move and a
  signed policy alike.
- timber holds no parser of an account's ledger, and no key of a person.
- A check that has no person's signature before it opens no ledger.

**Non-Goals:**

- A command that signs as a person. The ask gives the bytes, and the
  person signs with `ssh-keygen` or on the cloud's page.
- Teams, roles and drive access at an act's entry.
- A machine's report: a revoked machine key's report keeps its rule.
- Removing `trusted_root` (decision 3).

## Decisions

### 1. timber takes weir v0.5.0

v0.5.0 is weir's newest version and holds all that this change needs:
`weir-ledger`'s keys, heads and `counts` (from v0.3.0), and
`OpenStore::take_ledger_head`. What it changes for timber, from
`ebe20357`:

| weir's change | what timber does |
|---|---|
| each crate's revision; `weir-ledger` and `weir-tree` are new to timber | one revision for all in `Cargo.toml`; an entry for each in `nix/git-crates.nix` |
| LiveStore's fork moves to `8e86c50f` | the same revision in `Cargo.toml` and `nix/git-crates.nix` (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`) |
| `Spoken` has `names` in place of `versions` (v0.5.0) | both `spoken()` give the generated `NAMES`; both `SPOKEN` lists leave |
| the generated Rust reads past a property its version lacks (v0.5.0) | both folders of events are written again, from the pinned set |
| weir-schema holds each copy of a weir record to one definition (v0.5.0) | both generated checks run; no schema of timber's changes |
| the host's key is read through the caller's child call (v0.4.0) | `Accounts` gives `AttachedTokens` weir-resident's children |
| host calls are version 4 (v0.3.0) | nothing: weir makes them, and the cloud serves them |
| `Opening` has `ledger_head` and `lost` | both stay none: the judge of a restored history is not this change's |
| host.toml lists each drive's stores (v0.2.2) | nothing: `Accounts::naming` asks `Attachment::syncs` already |

The published schemas' pin stays: weir-ledger carries its own generated
events of the ledger, so timber's pin does not decide what it reads.
timber-verify keeps its own tree; taking `weir-tree` there is another
change.

*Alternative:* v0.3.0, the oldest with the reader. It lacks nothing that
the checks need, but its generated read refuses a property that its
version lacks, so a growth of the cloud's schema would stop timber's
store, and the family would take the later break apart.

### 2. A seam of its own for the keys

`timber_seams::keys` declares the trait `LedgerKeys`:

- `unheld(domain)`, why the host holds no ledger of the domain, or none;
- `holder(domain, key) -> Holder`, `Held { principal, kind, registered,
  revoked }` or `Never`;
- `standing(domain, key, principal, place, own) -> Standing`, `ForGood {
  entry }`, `Waits`, `Revoked { entry }` or `NeverHeld`, where `own` tells
  the heads of the store's own tree, which alone hold an act.

A domain that the host holds no ledger of is unreadable. `Place { store,
drive, host, number }` names an act. The profile finds the ledger by the
domain's digest: `ledger_local` where its first entry is that digest,
else the copy of each attached account, the account that names the
command's drive first. `Seams` holds it as `keys`, and the profile of a
person's key holds a second handle of the same profile.

For an account, the profile maps weir's answers one to one: `holder` to
`Ledger::holder` at the head and `Ledger::id` of the principal,
`standing` to `Ledger::counts`. With no place, `standing` answers from
`holder`. An answer that weir marks stale is unreadable, but for
`ForGood` and `Revoked`, and for a key that `holder` finds, which rest on
entries before the stop: a key registered is never registered for
another, so its principal stands. For
`ledger_local`, `KeyEvent` gains a store's head as `v1.HeadWritten`
writes it, and `timber_core::domain` answers both from its fold, by the
same rule as weir's `Counted`.

*Alternatives:* grow `domain::Ledger` with the account's ledger: that
seam appends and hands out raw entries, so timber would parse the
account's events. Ask weir to read `ledger_local`: its reader holds a
copy to the cloud's signed head, which a local ledger has none of.

### 3. The policy lists a principal

`[signers.<name>] key = "<principal id>@<root>"` under
`[roots.<name>] domain = "sha256:…"`, as
`a-policy-pins-its-trust-domain-by-its-first-entry` spells it.
`NamedSigner.root` becomes the root's name and its pinned domain.
`passkey` is refused by name, so its reader learns the new form.

This departs from `every-gate-names-its-approvers-as-members`, whose
outcome says that no `[signers]` entry names a person. Until
`a-channels-approvers-name-members` reads a team's members, a listing is
the only way that a policy can name who may sign, and the accepted
`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`
rests on the listing's claim. `approvers` still names teams alone.

`trusted_root` still reads, with no signer under it, since the statement
of a signed policy names each root's file
(`a-signed-policy-is-a-policy-change-claim-over-the-policy-file-and-its-roots`).
The pinned domain needs no place there: the policy file's own digest
covers it. That claim's outcome 3, a Sigstore bundle, is what this change
departs from, as the later claim's "Not taken" says.

### 4. The profile of a person's key

`profiles/signer/person_key` takes the place of `passkey`, bound last,
verify-only. It refuses, asking nothing, an envelope without exactly one
signature, a signature that is no `sshsig` in `timber-claim`, and
listings that may not claim the envelope's kind. Then
`weir_sign::signing_key` gives the key, `weir_sign::verify` checks it
over DSSE's encoding, and `holder` gives the principal, matched to the
listings by id and domain. A passkey, a security key and a plain key all
verify; the answer names whether a touch signed. `Made.member` becomes
the principal's id, the key and the touch, which the core hands to
`standing`.

It names the maker even where the key is revoked. Whether the act counts
is the core's to ask, since only the core knows the act's place.

*Alternative:* the core expands a member's listing into one listing for
each key, as it does for a machine's. Then every tell of any claim reads
the ledger first, and a CI job, which holds none, could verify nothing
under a policy that lists a person.

### 5. An act's place comes from the drive's store

The drive store's seam gains `place(digest)`: held with a place, held
with none yet, or absent. A place is given only while the store's read is
from its source, that is, connected, nothing waiting and caught up, or
with no backend. LiveStore gives an event a new number where another
host's event reached the object first, so a number read earlier could be
covered by a head that holds another event.

*Alternative:* a number beside each envelope of `Chain` and
`HeldSignedPolicies`. Each of their many readers would carry a number
that two callers read, and an unsettled number would look like a settled
one.

### 6. One module of the core counts an act

`timber_core::standing` holds the one function: given a person's `Made`
and an envelope's digest, it asks `place` and then `standing`. Its
callers:

| caller | counts | refuses |
|---|---|---|
| record of a move, record of a signed policy | for good, waits | revoked, never held |
| `counted::counted` over held signed policies | for good, waits; at a gate, only for good | passes over the revoked and the never held; a gate refuses on one that waits |
| `mirror`, `apply` | for good | waits, revoked, never held |
| a layout's admission | for good, waits | revoked, never held |
| the walk of an attached chain | for good, waits | revoked, never held |

A signed policy that waits may stand under a move that counts for good
only if one head can hold the move and not the policy. It cannot: a move
is told through the policies recorded before it, in the same store, so
each has a lower number, and a head that holds the move holds them. A
policy recorded after the move is counted as today, by what the store
holds at the check; a gate therefore asks that each signed policy that
the move's approver rests on is for good too, and says which waits.

### 7. A move is recorded at once, and the store follows later

`record_signed` checks and appends as today, then answers how the move
stands. `mirror` attaches a person's claim and moves the channel's name
only once the move counts for good. The chain is the record
(`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved`), so it
holds the move meanwhile, and `timber status` shows it as today, reaching
no ledger.

Three acts bring the store forward once the head arrives, and none is
new: the ask of the version that the channel is at, the same signed file
given again, and the next move. No timer and no watcher is added. An
apply reads the chain and not the store's name, so it needs none of them.

A head that counts for nothing stays in the chain, which only grows. The
ask then answers a move to sign even to that version, so an approver can
repair the channel. `Ready::There` is answered only where the head
counts for good or waits.

The rule that a bound channel takes only versions its bound channel held
stays as it is. It reads the chain as history and counts no yes of it:
the move of the bound channel carries a yes of its own.

### 8. The serving process keeps the copies

`Leading` opens `weir_ledger::opening` for an account at the first ask
and holds it until it ends. The protocol, version 8, gains the asks
`holder`, `standing` and `place`. The first ask of a ledger on a
connection takes the head, waiting at most 10 seconds for the copy to
hold it, reads one `Ledger`, and keeps it for that connection, so a
command counts everything against one head. `let_go` ends the
connection, so an act after a wait on a person reads again.

A take that fails because the cloud cannot be reached leaves the last
head in use: an act that counts for good under an older head counts for
good under each later one. A head that is refused makes the ask
unreadable.

An ask of an account's ledger starts the serving process where none
answers, as a write to a synced drive does. A command never opens a copy
alone, since a copy without a backend reads nothing. In a CI job there is
no `host.toml` and no serving process, and the answer is unreadable.

### 9. The signed file and the bytes to sign

`commands/signed_file.rs` takes the place of `bundle.rs`. It reads DSSE's
JSON as the cloud's page writes it, takes the key from the signature, and
refuses a `keyid` that names another. The `Envelope` is made the same way
on each read, its signer the key's fingerprint, so its digest is stable
and status can name the key with no ledger.

The JSON of the ask and of each change that waits gains `signs`, the
base64 of DSSE's encoding. A person at the machine then runs:

```sh
timber promote 0.2.0 --to stable --json | jq -r .signs | base64 -d > move
ssh-keygen -Y sign -f ~/.ssh/id_ed25519_sk -n timber-claim move
```

and builds the envelope of the statement and `move.sig` with the `jq`
line that the guide gives.

*Alternative:* `--signed` takes the armored signature beside the
statement. That is a second form of one thing, and the page writes the
envelope.

## Risks / Trade-offs

- [A person's move of a synced drive can wait up to an hour for its
  store's head] → Each answer says so and names what brings it forward. A
  head after each signed act is the cloud's to write
  (`each-store-writes-its-signed-head-into-the-ledger`).
- [A CI job cannot apply a person's move, since the cloud gives a job no
  token for the ledger] → The apply is unreadable, naming the domain, and
  never passes. An attached host applies it. The proposal names what it
  waits on.
- [A drive on a host with no sync counts no move for good until
  `timber-writes-its-stores-signed-head-into-the-ledger` lands] → The
  move is recorded and waits, which the claim allows. The reading of
  those heads lands here, so that unit adds only the writer.
- [A host that was offline knows no newer revocation] → A gate reads its
  chain from the store's source, so it is online, and takes the ledger's
  head in the same command.
- [What `ledger_local` rests on] → The local domain rests on the host's
  user, as its key events do.
- [A mixed host, where an older serving process still runs] → The
  protocol's version stops the asks, naming both versions.
- [A consumer's layout may refuse an older version once its approver's
  key is revoked] → The drive's store places the act where it holds it.
  A consumer that holds no such record cannot order the act, and refuses.

## Migration Plan

No policy of the family lists `passkey`, and no chain holds a person's
move that a bundle signed, so nothing moves over. A host takes the new
timber and restarts its serving process. To go back, install the earlier
version: the stores hold no event of a new form, and the ledger's copies
under `ledger/` are read by nothing else and can stay.
