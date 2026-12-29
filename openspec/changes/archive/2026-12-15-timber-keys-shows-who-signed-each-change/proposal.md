# Proposal

## Why

Each change to a key is a signed entry of the ledger, and every member
sees every public key and each change
(`every-member-sees-every-public-key-and-each-change@dc58b156d026`).
`timber keys` lists each key with the number of the entry that
registered it and of any that revoked it, but not when, and not which
key signed the change. A member cannot read from it who signed each
change and when, so the change is not yet shown as the claim says.

## What Changes

- **Each change of a key.** `timber keys` lists, under each key, its
  changes: its registration and any revocation, each with its entry's
  number, the time its entry writes, and the fingerprint of the key
  that signed it. The key's own line keeps its type, its fingerprint
  and a KMS key's ARN.
- **The signer is the key whose signature counted.** The key named is
  the standing key that the replay of the ledger verified the entry's
  signature by: the key itself for the domain's first entry, and a
  standing owner key for every later change, the revoked key among
  them. The new key's own signature of a person's later key shows that
  the person holds it, and is not who signed the change. A member reads
  whose key it is from the same listing, as a tool reads who signed an
  act from its key (`who-signed-is-read-from-the-key@8f5b7f6df2db`).
- **`timber keys --json`.** Each key keeps its `registered` and
  `revoked` entry numbers, and adds `changes`, each with its kind, its
  entry, its time and its signer's fingerprint. The JSON of `timber
  keys add`, `timber keys revoke` and `timber init`, which hold the same
  domain, carry it too.

Out of scope:

- `timber init`'s text answer and the text answers of `timber keys add`
  and `timber keys revoke`, which keep their lines.
- A time signed into a later key event. The published `ledger` schema's
  messages for a later key and a revocation cover the head the signer
  read, and not the time, so a change's time is the one its entry
  writes and its leaf holds. Signing it is a change of boomdrive-cloud's
  published schema, and a later change of timber after it.
- An entry that counts for nothing, which stays listed with why and
  names no signer: it changed no key.
- An account's ledger, a member's passkeys and changes by another
  member. They wait on boomdrive-cloud's route where a host posts a
  signed key entry, and are a later change of timber.
- timber's Keys page at app.timber.dev, which is boomdrive-cloud's.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `principal-keys`: `timber keys` and `timber keys --json` list each
  change of each key with its entry, its time and the fingerprint of
  the key that signed it; the signer is the standing key that the
  entry's signature verified by.

## Impact

- Changed: `crates/timber-core/src/domain.rs`, the replay records each
  change of a key with its entry, its time and the standing key its
  signature verified by; `crates/timber-core/tests/core/domain.rs`, its
  tests.
- Changed: `crates/timber/src/commands/keys.rs`, the listing's lines
  of each change, and its tests.
- Changed: `site/src/content/docs/guides/integrations/signers.mdx`,
  the example of `timber keys`.
- No seam, profile, published event or message changes. The ledger is
  read as it is, and no entry is written differently.
