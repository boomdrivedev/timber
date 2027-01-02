# principal-keys Specification

## Purpose
`timber keys`: the list of every key of every principal in the local
trust domain's ledger, the check of each key event's proof, and the adds
and revokes of a person's keys, security keys and plain SSH keys, and a
machine's SSH and cloud keys, under the rules of who may change a key,
each change an entry signed in `timber-key`.

## Requirements

### Requirement: timber keys lists every key of every principal

`timber keys` SHALL answer the domain's digest and each principal, the
owner first and then each machine in the order of its first key event:
its kind, a machine's name, its id, and each key it holds or held, with
its type, its fingerprint, the entry that registered it and any entry
that revoked it (`timber-manages-every-key-of-every-principal`,
`every-member-sees-every-public-key-and-each-change`).

#### Scenario: The owner and two machines

- **WHEN** the ledger holds the owner's two security keys, the machine `delta`'s `ssh-ed25519` key and the machine `deploy`'s KMS key, and `timber keys` runs
- **THEN** it names the domain's digest that `timber init` answered, then the owner's id with both keys, then `delta` with its key, then `deploy` with its key and its key ARN, each key with its type, its fingerprint and its entry's number, and exits 0

#### Scenario: A revoked key

- **WHEN** the machine `delta`'s key was registered at entry 3 and revoked at entry 5, and `timber keys` runs
- **THEN** `delta`'s key is listed with entry 3 and as revoked at entry 5

### Requirement: timber keys answers every key as JSON on request

`timber keys --json` SHALL answer one JSON document naming the domain's
digest, each principal with its kind, its name, its id and its last key
event's leaf, and each key with its line in OpenSSH's form, its
fingerprint, its registration and its revocation.

#### Scenario: The document

- **WHEN** `timber keys --json` runs over a ledger of the owner's key and one machine's key
- **THEN** the document names the domain's digest, two principals, each key's OpenSSH line and fingerprint, and each registration's entry number

### Requirement: timber keys with no domain is absent

`timber keys` SHALL answer absent, saying that the host has no trust
domain and naming `timber init`, where the ledger holds no entry.

#### Scenario: A host with no domain

- **WHEN** `timber keys` runs on a host whose ledger holds no entry
- **THEN** it exits 4 naming `timber init`

### Requirement: A principal's id is its first key event's leaf

A principal's id SHALL be `sha256:` and the lowercase hex of the leaf of
its first key event, the owner's being the domain's first entry, and
SHALL never change while its later keys are registered and revoked
(`principal`).

#### Scenario: The owner's id

- **WHEN** `timber keys --json` runs over a domain that `timber init` made
- **THEN** the owner's id is the domain's digest

#### Scenario: A machine's id across its keys

- **WHEN** a machine's first key is registered, a later key of it is registered and its first key is revoked
- **THEN** `timber keys --json` names the machine by the leaf of its first key event throughout

### Requirement: Each key event names its principal's previous key event

Each key event but a principal's first SHALL name the leaf of its
principal's last key event before it, and a key event that names
another SHALL leave the ledger unreadable
(`each-principals-key-events-form-their-own-chain`).

#### Scenario: An entry signed against an older key event

- **WHEN** an entry of the owner's key names a key event of the owner that a later one of the owner's follows
- **THEN** timber refuses it naming the owner's last key event, and the ledger holds what it held

### Requirement: A key event counts only with the domain's proof

timber SHALL check each entry of the ledger, in order from the first,
against the keys that stand at its place: the signatures its rule asks,
each an `sshsig` in `timber-key` over its message
(`a-key-event-counts-only-with-its-domains-proof`).

#### Scenario: An entry written with no owner's signature

- **WHEN** the ledger's store holds an entry that registers a machine's key, signed by a key that is not the owner's
- **THEN** `timber keys` exits 3 naming that entry and why, and lists no key

#### Scenario: An entry whose signature is not over its fields

- **WHEN** the ledger's store holds an entry whose signature verifies over a message of other fields
- **THEN** `timber keys` exits 3 naming that entry and its signature, and lists no key

### Requirement: A key entry that fails a check refuses the whole ledger

Where a key entry fails a check, or an event is one that no owner's signature
proves, timber SHALL answer the ledger unreadable to `timber keys`, to an
append and to a tool that asks, as weir's reader does. The words SHALL
give the entry's number, why, that a backup of timber's data folder brings the
ledger back, and that a person then revokes again each key revoked since. A store's head that is not proved SHALL refuse nothing
(`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool`).

#### Scenario: The entries that refuse a ledger

- **WHEN** entry 4 of a ledger is signed by a key that may not sign it, names another previous key event, names a head that the ledger does not hold, registers a key held already, or is a second first entry
- **THEN** the ledger is unreadable naming entry 4, as weir's reader refuses it at entry 4

#### Scenario: A change over such a ledger

- **WHEN** entry 2 of the ledger fails a check, and `timber keys add` or `timber init` runs
- **THEN** it exits 3 naming entry 2, no key is asked for a signature, and the ledger holds what it held

#### Scenario: A head that is not proved

- **WHEN** entry 4 is a store's head that no machine's standing key signed
- **THEN** `timber keys` lists the keys, and `timber ledger stores` names entry 4 as counting for nothing

### Requirement: timber keys warns while fewer than two keys sign as an owner

`timber keys` SHALL warn while fewer than two standing keys sign as an
owner, saying that a lost key leaves no owner who can sign and naming
`timber keys add --me --ssh-key`
(`a-trust-domain-keeps-two-keys-that-sign-as-an-owner`).

#### Scenario: One owner key

- **WHEN** the ledger holds one standing key of the owner and `timber keys` runs
- **THEN** it warns that one key signs as an owner and names `timber keys add --me --ssh-key`, and exits 0

#### Scenario: Two owner keys

- **WHEN** the ledger holds two standing keys of the owner and `timber keys` runs
- **THEN** it gives no warning of the owner's keys

### Requirement: timber keys add registers a person's later key

`timber keys add --me --ssh-key <file> --key <file>` SHALL register the
new key, a security key or a plain SSH key, for the person whose
standing key `--key` names, by an entry that `--key` signs and that the
new key signs too, a security key with a touch. No flag SHALL name
another person (`no-one-adds-a-key-for-another-person`). It SHALL be
refused before any key signs while two standing keys sign as an owner,
as `timber init` refuses a third owner key.

#### Scenario: The owner's second key

- **WHEN** `timber keys add --me --ssh-key spare --key owner` runs with `owner` standing for the owner
- **THEN** the ledger's next entry registers `spare` for the owner, signed by `owner` and by `spare`, and `timber keys` lists both under the owner

#### Scenario: A third owner key

- **WHEN** two standing keys sign as the owner, and `timber keys add --me --ssh-key third --key owner` runs
- **THEN** it exits 1 saying that two keys sign as an owner, no key is asked for a signature, and the ledger holds what it held

### Requirement: timber keys add takes a person's own key or a machine's, as its flag says

`timber keys add` SHALL take exactly one of `--me`, for the person's own
key, and `--machine <name>`, for a machine's. With neither, or with
both, it SHALL be refused before any key is read, naming both flags, and
SHALL never take the key as a person's (`no-one-adds-a-key-for-another-person`).

#### Scenario: Neither flag

- **WHEN** `timber keys add --ssh-key delta.pub --key owner` runs
- **THEN** it is refused naming `--me` and `--machine`, no key is asked for a signature, and the ledger holds what it held

#### Scenario: Both flags

- **WHEN** `timber keys add --me --machine delta --ssh-key delta.pub --key owner` runs
- **THEN** it is refused naming `--me` and `--machine`, no key is asked for a signature, and the ledger holds what it held

### Requirement: --me names no person

`--me` SHALL take no value and name no person: the ledger gives the
person from the standing key that `--key` names
(`who-signed-is-read-from-the-key`), who is a local domain's one owner
(`a-local-trust-domain-holds-one-person-its-owner`). `--me` SHALL take
the new key by `--ssh-key` alone.

#### Scenario: A key in a key service as a person's own

- **WHEN** `timber keys add --me --kms <key ARN> --key owner` runs
- **THEN** it is refused, no key is asked for a signature, and the ledger holds what it held

### Requirement: A key that stands for no person adds no person's key

`timber keys add --me --ssh-key` SHALL be refused, writing nothing,
where `--key` names a key that stands for no person: a machine's key, a
revoked key, or a key the ledger never held.

#### Scenario: A machine's key signs for a person's key

- **WHEN** `timber keys add --me --ssh-key spare --key delta` runs with `delta` a machine's standing key
- **THEN** it exits 1 saying that the key that signs stands for no person, and the ledger holds what it held

### Requirement: A person's key is a security key or a plain SSH key

`timber keys add --me --ssh-key` SHALL take an
`sk-ssh-ed25519@openssh.com`, an `sk-ecdsa-sha2-nistp256@openssh.com` or
an `ssh-ed25519` key, and SHALL refuse any other type, naming it and
saying which types a person's key is of
(`timber-manages-every-key-of-every-principal`,
`timbers-key-store-decides-which-key-signs`).

#### Scenario: A plain key for a person

- **WHEN** `timber keys add --me --ssh-key spare --key owner` runs with `spare` and `owner` `ssh-ed25519` keys, and `owner` standing for the owner
- **THEN** the ledger's next entry registers `spare` for the owner, and each key says that it signs with no touch

#### Scenario: A key of another type for a person

- **WHEN** `timber keys add --me --ssh-key other --key owner` runs with `other` an `ecdsa-sha2-nistp256` key
- **THEN** it exits 1 naming `ecdsa-sha2-nistp256`, and no key is asked for a signature

### Requirement: A key the ledger has held is never registered again

timber SHALL refuse to register a key that the ledger holds or held for
any principal, standing or revoked, naming the principal and the entry
that registered it.

#### Scenario: A revoked key added again

- **WHEN** the owner's key `spare` was revoked and `timber keys add --me --ssh-key spare --key owner` runs
- **THEN** it exits 1 naming the entry that registered `spare` and its revocation, and the ledger holds what it held

### Requirement: An owner adds a machine's SSH key

`timber keys add --machine <name> --ssh-key <file> --key <file>` SHALL
register the machine's `ssh-ed25519` public key by an entry that
`--key`, a standing owner key, signs. A name that the ledger holds no
machine of SHALL make a new machine principal, and a name it holds SHALL
add a later key of that machine
(`only-an-owner-adds-or-revokes-a-machines-key`).

#### Scenario: A new machine

- **WHEN** `timber keys add --machine delta --ssh-key delta.pub --key owner` runs and the ledger holds no machine `delta`
- **THEN** the ledger's next entry registers `delta`'s key, signed by `owner`, and `timber keys` lists `delta` with an id of its own

#### Scenario: A machine's later key

- **WHEN** the ledger holds the machine `delta` and `timber keys add --machine delta --ssh-key next.pub --key owner` runs
- **THEN** the entry registers `next.pub`'s key as a later key of `delta`, naming `delta`'s last key event, and `delta`'s id stays the same

### Requirement: An owner adds a machine's key in a cloud key service

`timber keys add --machine <name> --kms <key ARN> --key <file>` SHALL
read the key's public half from AWS KMS with the host's credentials,
register it as an `ecdsa-sha2-nistp256` key with its key ARN, by an
entry that a standing owner key signs, and SHALL be refused naming the
key where its key spec is not `ECC_NIST_P256` for signing.

#### Scenario: A KMS key

- **WHEN** `timber keys add --machine deploy --kms arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab --key owner` runs against a key of spec `ECC_NIST_P256` and usage `SIGN_VERIFY`
- **THEN** the ledger's next entry registers its public half as `ecdsa-sha2-nistp256` with the ARN, and `timber keys` lists it under `deploy`

#### Scenario: A KMS key of another spec

- **WHEN** the key that `--kms` names is of spec `RSA_2048`
- **THEN** it exits 1 naming the key and its spec, and no key is asked for a signature

#### Scenario: KMS out of reach

- **WHEN** KMS cannot be reached
- **THEN** it exits 3 with KMS's words, and the ledger holds what it held

### Requirement: A machine's key is a key with no touch

`timber keys add --machine` SHALL take only an `ssh-ed25519` key file or
a KMS key, and SHALL refuse a security key, saying that a machine has no
person to touch it.

#### Scenario: A security key for a machine

- **WHEN** `timber keys add --machine delta --ssh-key spare.pub --key owner` runs with `spare.pub` an `sk-ssh-ed25519@openssh.com` key
- **THEN** it exits 1 saying that a machine's key is an SSH key or a key in a cloud key service

### Requirement: Only an owner adds or revokes a machine's key

timber SHALL refuse, writing nothing, an add or a revoke of a machine's
key whose `--key` is not a standing key of an owner.

#### Scenario: A machine's key signs for a machine

- **WHEN** `timber keys add --machine deploy --kms <key ARN> --key delta` runs with `delta` a machine's standing key
- **THEN** it exits 1 saying that only an owner adds a machine's key, and the ledger holds what it held

### Requirement: timber keys revoke revokes a key by its fingerprint

`timber keys revoke <fingerprint> --key <file>` SHALL revoke the key
that the fingerprint names by an entry that `--key` signs: a key of the
person whose standing key `--key` is, the revoked key among them, or a
machine's key where `--key` is an owner's
(`a-person-revokes-their-own-key-and-an-owner-revokes-any-members`).

#### Scenario: The owner revokes a lost key

- **WHEN** `timber keys revoke SHA256:lost --key owner` runs with `lost` and `owner` the owner's standing keys
- **THEN** the ledger's next entry revokes `lost`, signed by `owner`, and `timber keys` lists `lost` as revoked at that entry

#### Scenario: An owner revokes a machine's key

- **WHEN** `timber keys revoke SHA256:delta --key owner` runs with `delta` a machine's standing key
- **THEN** the ledger's next entry revokes it, signed by `owner`

### Requirement: A revocation names each signer of the policy that still lists the key

The answer of `timber keys revoke`, its JSON too, SHALL name each signer of
the policy at the landed head of the repository that it runs in whose table
still lists the revoked key, an SSH key or a key in a key service, and SHALL
say that another repository whose policy lists the key needs the same change.
In no repository, or in one with no policy, it SHALL say the second alone. A
policy that cannot be read SHALL leave the revocation as made, and the answer
SHALL warn why.

#### Scenario: A signer that lists the revoked key

- **WHEN** `[signers.studio]` lists the key `SHA256:delta`, and an owner revokes it in that repository
- **THEN** the answer names `[signers.studio]`, and says that other repositories which list the key need the same change

#### Scenario: Outside a repository

- **WHEN** the owner revokes the key in a folder of no repository
- **THEN** the key is revoked, and the answer says that each repository which lists the key needs the change

### Requirement: No revocation is refused for the owner keys it leaves

timber SHALL take a revocation that leaves fewer than two standing owner
keys, or none, and SHALL then warn as `timber keys` does, so that an
owner can always revoke a stolen key
(`a-trust-domain-keeps-two-keys-that-sign-as-an-owner`).

#### Scenario: The last owner key revoked

- **WHEN** `timber keys revoke SHA256:owner --key owner` runs with `owner` the owner's one standing key
- **THEN** the revocation is appended, and the answer says that no key signs as an owner

### Requirement: A local domain whose owner has no standing key takes no new one

In a local domain, an owner's later key SHALL be registered only by an entry
that a standing key of the owner signs. Once none stands, no command of timber
SHALL register one
(`no-one-adds-a-key-for-another-person@060315308058`).

#### Scenario: A revoked key signs for a new one

- **WHEN** `timber keys add --me --ssh-key new --key spare` runs, and `spare` was revoked at entry 4
- **THEN** it is refused naming that entry, as `a_key_that_stands_for_no_person_adds_no_persons_key` holds

#### Scenario: The last key revoked

- **WHEN** the owner revokes their one standing key
- **THEN** the domain holds no owner's key, and the answer says that no owner can sign a change, as `the_last_owner_key_revoked_by_itself_is_taken_and_warns` holds

### Requirement: A revocation names a key the ledger holds

`timber keys revoke` SHALL answer absent where the ledger never held
the key the fingerprint names, and SHALL answer the revocation, writing
nothing, where the key is revoked already.

#### Scenario: A key revoked twice

- **WHEN** `timber keys revoke` names a key that entry 5 revoked
- **THEN** it exits 0 naming entry 5, and the ledger holds what it held

#### Scenario: A fingerprint the ledger never held

- **WHEN** `timber keys revoke SHA256:none --key owner` runs
- **THEN** it exits 4 naming the fingerprint

### Requirement: Each entry is signed in timber-key, a security key's with its person present

Each signature of an entry SHALL be an `sshsig` in the namespace
`timber-key`, over the message that the published schema gives for its
event, which names the domain's digest, and a security key's SHALL carry
the user-presence flag (`a-person-signs-each-act-with-the-key-itself`).

#### Scenario: A signature in another namespace

- **WHEN** an entry's signature is made over its message in the namespace `boom`
- **THEN** timber refuses the entry naming the namespace, and a ledger whose store holds it is unreadable

#### Scenario: A signature with no user-presence flag

- **WHEN** a security key's signature over an entry's message carries no user-presence flag
- **THEN** timber refuses the entry saying that the person was not present

### Requirement: A key change is appended only after the head its signer read

`timber keys add` and `timber keys revoke` SHALL append their entry only
where the ledger's head is the one read before its key signed, and
SHALL be refused otherwise, naming the head, so that no change is
signed over a ledger that moved.

#### Scenario: The ledger moved while a key signed

- **WHEN** `timber keys add` reads head 3, and another entry is appended as 4 before its key signs
- **THEN** it exits 1 naming head 4, and the ledger holds 4 entries

### Requirement: A key change writes no secret

`timber keys add` and `timber keys revoke` SHALL write public keys,
signatures, names and digests alone into the ledger, and no private
key, key handle or token
(`every-member-sees-every-public-key-and-each-change`).

#### Scenario: After a security key and a machine's key

- **WHEN** `timber keys add` runs with a security key and with a machine's SSH key
- **THEN** no event of the ledger holds the bytes of any key file that the commands were given, but its public key

### Requirement: timber keys passes over each store's head

`timber keys` SHALL list no store's head, and a head SHALL change no
principal's key events; each head is `timber ledger stores`' to show.

#### Scenario: A ledger of keys and heads

- **WHEN** the ledger holds the owner's key, the machine `delta`'s key and three heads of `timber_local`, and `timber keys` runs
- **THEN** it lists the owner and `delta` with their keys as before, and no line names a head

### Requirement: timber keys lists each change of a key with its time and its signer

`timber keys` SHALL list beneath each key one line for each change of
it, its registration and then any revocation, each naming the change,
its entry's number, the time its entry writes and the fingerprint of the
key that signed it, so a member reads who signed each change and when
(`every-member-sees-every-public-key-and-each-change`).

#### Scenario: A key registered and revoked

- **WHEN** the machine `delta`'s key was registered at entry 3, written at `2026-12-13T10:30:00Z` and signed by the owner's key `owner`, and revoked at entry 5, written at `2026-12-13T11:00:00Z` and signed by the owner's key `spare`, and `timber keys` runs
- **THEN** beneath `delta`'s key one line names `registered`, entry 3, `2026-12-13T10:30:00Z` and `owner`'s fingerprint, and the next names `revoked`, entry 5, `2026-12-13T11:00:00Z` and `spare`'s fingerprint, and it exits 0

#### Scenario: A standing key

- **WHEN** the owner's key `spare` was registered at entry 2 and no entry revoked it, and `timber keys` runs
- **THEN** beneath `spare` one line names its registration, and no line names a revocation of it

### Requirement: timber keys --json names each change of a key

`timber keys --json` SHALL name for each key, beside its `registered`
and `revoked` entry numbers, its `changes` in the order of their
entries, each with `change`, `registered` or `revoked`, its `entry`,
its `at` as its entry writes it, and `signed_by`, the fingerprint of
the key that signed it.

#### Scenario: The changes of a revoked key

- **WHEN** `timber keys --json` runs over a ledger whose entry 3 registered the machine `delta`'s key, signed by `owner`, and whose entry 5 revoked it, signed by `spare`
- **THEN** `delta`'s key names `registered` 3 and `revoked` 5, and two `changes`: `registered` at entry 3 with its entry's `at` and `owner`'s fingerprint, then `revoked` at entry 5 with its entry's `at` and `spare`'s fingerprint

#### Scenario: The changes of a standing key

- **WHEN** `timber keys --json` runs over a domain that `timber init` made
- **THEN** the owner's key names one change, `registered` at entry 1 with its entry's `at`, and no revocation

### Requirement: A change's signer is the standing key its signature counted by

The key that signed a change SHALL be the key whose signature made its
entry count: for the domain's first entry, its own key; for a later
change, the standing owner key whose signature verified, the revoked
key among them, and never a person's new key's own signature
(`who-signed-is-read-from-the-key`,
`a-key-event-counts-only-with-its-domains-proof`).

#### Scenario: The domain's first entry

- **WHEN** `timber init --key owner` made the domain, and `timber keys` runs
- **THEN** the registration of `owner` at entry 1 names `owner`'s fingerprint as its signer

#### Scenario: A person's later key

- **WHEN** `timber keys add --me --ssh-key spare --key owner` registered `spare` at entry 2, signed by `owner` and by `spare`, and `timber keys` runs
- **THEN** the registration of `spare` names `owner`'s fingerprint as its signer, and not `spare`'s

#### Scenario: A key that signs its own revocation

- **WHEN** `timber keys revoke SHA256:lost --key lost` revoked the owner's key `lost` at entry 4, and `timber keys` runs
- **THEN** the revocation of `lost` names `lost`'s fingerprint as its signer

#### Scenario: A machine's key registered by the owner's second key

- **WHEN** `timber keys add --machine delta --ssh-key delta.pub --key spare` registered `delta`'s key at entry 3, with `spare` a standing owner key, and `timber keys` runs
- **THEN** the registration of `delta`'s key names `spare`'s fingerprint as its signer

#### Scenario: An entry that fails a check

- **WHEN** the ledger's entry 2 registers a machine's key signed by a key that is not the owner's, and `timber keys` runs
- **THEN** it exits 3 naming entry 2 and why, and lists no key

### Requirement: timber names the key that signs for the person

timber SHALL say which key signs for the person on this computer: its
name, the file that `ssh-keygen -Y sign -f` takes, whether a touch signs
with it, its public half and its fingerprint
(`timbers-key-store-decides-which-key-signs`). It SHALL read the key's
public half alone, and name a key only while it is a standing key of the
ledger's owner.

#### Scenario: A security key and a plain one

- **WHEN** the key kept for this computer is a security key, or a plain one, and a tool asks which key signs
- **THEN** the answer gives its name and its file, with `touch` true for the security key and false for the plain one

#### Scenario: A key that was revoked

- **WHEN** the key kept for this computer was revoked, and a tool asks which key signs
- **THEN** the answer is `absent`, with the key's fingerprint and `timber init --key`

#### Scenario: A ledger with no key named

- **WHEN** the host has a ledger and no key was kept for this computer
- **THEN** the answer is `absent`, naming `timber init --key`

### Requirement: The key is named with the program that gives its passphrase

Where the person set a program that gives the key's passphrase, the
answer SHALL name it as `askpass`, for `ssh-keygen` to run as
`SSH_ASKPASS`; timber SHALL not run it, and where it is not there the
answer SHALL be `unreadable`, naming it
(`rollway-signs-with-the-key-that-timber-names`).

#### Scenario: A key with a passphrase

- **WHEN** the person set a program for the key's passphrase, and a tool asks which key signs
- **THEN** the answer gives the program's path as `askpass`, and an answer for a key with none set has no `askpass`

### Requirement: The key named is the one that the file holds

Where the file's public half is another key than the one that the person
named, or the file that signs is not there, the answer to `signing_key`
SHALL be `unreadable`. timber SHALL look whether that file is there and
never open it.

#### Scenario: Another key in the file

- **WHEN** the file named for one of the owner's keys comes to hold the owner's other key, and a tool asks which key signs
- **THEN** the answer is `unreadable`, says that the file now holds another key than the one named, and names `timber init --key`

#### Scenario: A file that is gone

- **WHEN** the key's public half is there and the file beside it that signs is not, and a tool asks which key signs
- **THEN** the answer is `unreadable`, naming the file
