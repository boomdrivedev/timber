# Design

## Context

See proposal.md for why. The design rests on these claims:

- `every-member-sees-every-public-key-and-each-change@dc58b156d026`: each change to a key is a signed entry, and every member sees each change.
- `who-signed-is-read-from-the-key@8f5b7f6df2db`: who signed an act is read from the key that signed it, through the ledger.
- `a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e` and `each-principals-key-events-form-their-own-chain@e8b54a71c64c`: an entry counts only with its signatures by keys standing at its place, and after its principal's last key event.
- `timber-manages-every-key-of-every-principal@8b0d90343d69`, `no-one-adds-a-key-for-another-person@817d5bd2a587`, `a-person-revokes-their-own-key-and-an-owner-revokes-any-members@204a9969d023` and `only-an-owner-adds-or-revokes-a-machines-key@fda3597b1d44`: which key may sign which change.

What stands in the bolt at `fd219408`:

- `crates/timber-core/src/domain.rs`'s `read` replays the ledger from its first entry. `counts` holds each later key event to its rules and its signatures, and `by_an_owner` checks a signature against each standing owner key in turn and answers only whether one verified, not which. `apply` records the change into the domain: a key's `HeldKey` keeps `registered` and `revoked` as entry numbers alone.
- Every key event writes `at`, the time its host's clock gave when the entry was made, as an RFC 3339 string in UTC. `domain_made`, the first entry's message, covers `at`. The messages of a later key, a revocation and a machine's key, `owner_registered`, `owner_revoked`, `machine_registered` and `machine_revoked`, cover the head the signer read and not `at`, as the published `ledger` schema's version 2 gives them.
- `crates/timber/src/commands/keys.rs` prints each key on one line: its type padded to the widest type, its fingerprint, a KMS key's ARN, `entry <n>` and `, revoked at entry <m>`. Its JSON is the core's `Listed` serialized. `timber init --json`, `timber keys add --json` and `timber keys revoke --json` serialize the same `Domain` and `HeldKey`.
- `timber ledger stores` prints each store's head as `entry <n>  <at>  <machine>`, the time as the entry writes it.

## Goals / Non-Goals

**Goals:**

- Each change of each key carries, from the replay that counted it, its entry, its time and the fingerprint of the standing key its signature verified by, and `timber keys` and `timber keys --json` show it.
- No entry is written differently, and no message, event, seam or profile changes.

**Non-Goals:**

- A log of the ledger's entries in their order, apart from the keys.
- A time that a later entry's signature covers (proposal, out of scope).
- The signer of an entry that counts for nothing, or of a store's head, which `timber ledger stores` names by its machine.

## Decisions

### 1. The replay records each change on its key

`read` records each change where it counts it. `HeldKey` gains `changes`, a list in entry order of `KeyChange`: `change`, `registered` or `revoked`; `entry`, the entry's number; `at`, the entry's `at` as written; and `signed_by`, the signer's fingerprint. A key holds one change, its registration, or two, its registration and its revocation, since a key is never registered again. `registered` and `revoked` stay as they are.

`counts` answers, with the `Change` it makes, the fingerprint of the key whose signature counted, and `apply` writes the change with the entry's number and `at`. The first entry's registration is written where `read` makes the owner's principal.

- Not taken: the command replays the entries again at render time to find each signer. The rules of who may sign would then be held in two places, and could disagree about a key's standing at an entry.
- Not taken: a list of the domain's changes in entry order beside the principals. It names each key again, and a member reads a key's changes beneath the key.

### 2. The signer is the standing key the signature verified by

`by_an_owner` answers the standing owner key whose signature verified, not only that one did, and its refusal is as it is. That key is the signer of:

| Change | Signer |
|---|---|
| The domain's first entry | its own key, whose signature over `domain_made` counted |
| A person's later key | the standing owner key that signed `owner_registered` |
| A person's key revoked | the standing owner key that signed `owner_revoked`, the revoked key among them |
| A machine's key registered or revoked | the standing owner key that signed `machine_registered` or `machine_revoked` |

A person's later key is signed by the new key too, over `holds`. That signature shows that the person holds the key, and is always the key's own, so it is not named as the change's signer.

The fingerprint names a key that the same listing shows under its principal, so a member reads whose key signed, as `who-signed-is-read-from-the-key` reads it.

- Not taken: the public key that the entry's `sshsig` carries. It is the key a signature claims, and a signature that carries a key not standing at its place, or one whose entry counts for nothing, would name a signer of nothing that counted.
- Not taken: both signatures of a person's later key. The second names the key on the line above it.

### 3. A change's time is the time its entry writes

A change's `at` is the entry's `at`, byte for byte, as `timber ledger stores` shows a head's. Only the first entry's signature covers it. A later entry's time is what the writing host's clock gave, which its leaf holds, and its order against every other entry is what its signature covers, through the head its signer read. The listing names the time as written and claims nothing more for it.

- Not taken: the time in the reader's zone or another form. Two hosts would print one entry two ways, and the JSON's `at` would differ from the entry's.

### 4. The JSON adds `changes` and keeps `registered` and `revoked`

`--json` serializes `HeldKey` with `changes` beside `registered` and `revoked`, each member as decision 1 names its fields. The JSON of `timber init`, `timber keys add` and `timber keys revoke`, which serialize the same `HeldKey`, carry it too.

- Not taken: `registered` and `revoked` as objects with the time and the signer. Every reader of the document today, the tests and the site's examples among them, reads them as numbers.

### 5. Each change is a line beneath its key

`timber keys` prints the key's line, its type padded to the widest type, its fingerprint and, for a KMS key, `aws kms` and its ARN, with no entry. Beneath it, one line for each change, indented four spaces: the change padded to the width of `registered`, `entry` and its number padded to the width of the ledger's head's number, the time, and `signed by` and the fingerprint, each two spaces apart.

```console
$ timber keys
domain local sha256:9be0c1…
owner sha256:9be0c1…
  sk-ssh-ed25519@openssh.com          SHA256:Ab1…
    registered  entry 1  2026-12-13T09:00:00Z  signed by SHA256:Ab1…
  sk-ecdsa-sha2-nistp256@openssh.com  SHA256:Cd2…
    registered  entry 2  2026-12-13T09:01:00Z  signed by SHA256:Ab1…
machine deneb sha256:5a1f…
  ssh-ed25519                         SHA256:Ef3…
    registered  entry 3  2026-12-13T10:30:00Z  signed by SHA256:Ab1…
    revoked     entry 5  2026-12-13T11:00:00Z  signed by SHA256:Cd2…
machine deploy sha256:3c7d…
  ecdsa-sha2-nistp256                 SHA256:Qm4…  aws kms arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab
    registered  entry 4  2026-12-13T10:40:00Z  signed by SHA256:Ab1…
```

An entry that counts for nothing is listed after the principals as it is, and the warning follows as it does.

- Not taken: the time and the signer on the key's own line. A KMS key's line is wide already, and a revoked key would hold two of each.

### 6. The change's decision is proposed to Boom

The change proposes one decision, citing this design and the sources `every-member-sees-every-public-key-and-each-change@dc58b156d026`, `who-signed-is-read-from-the-key@8f5b7f6df2db` and `a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`:

- `a-key-changes-signer-is-the-standing-key-its-signature-counted-by@6283b2e6f5e5`: timber names the signer of each change of a key by the standing key whose signature made its entry count, the first entry's own key for its first, never a new key's own signature or the key that a signature carries; and its time as its entry writes it, which only the first entry's signature covers (decisions 2, 3).

## Risks / Trade-offs

- [A reader that parses the text listing's `entry <n>` from the key's line finds it on the change's line] → The JSON is the form for a program, and it keeps `registered` and `revoked`; the site's examples change with the listing.
- [A host whose clock is wrong writes a wrong time that no signature catches] → The listing names the time as the entry writes it, and the entry's place in the ledger, which the signature covers, orders it against every other change.
- [`by_an_owner` tries the standing keys in order, so where two standing keys could verify one signature, the first is named] → An `sshsig` verifies by one public key alone, and no two standing keys of a domain are the same key (`a-key-the-ledger-has-held-is-never-registered-in-it-again@5e88f2ea3bb9`, proposed, which the replay holds already).
