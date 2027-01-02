# trust-domain Specification

## Purpose
`timber init --key` and the local trust domain it makes with no cloud:
the domain's first entry, which holds the owner's key, a security key or
a plain SSH key, its digest, the owner's second key, the warning while
one key signs as an owner, and the check of each entry's proof.

## Requirements

### Requirement: timber init writes the domain's first entry

On a host whose ledger holds no entry, `timber init` SHALL write the
domain's first entry, which registers the owner's key that `--key`
names, a security key or a plain SSH key, signed by that key, and SHALL
answer the domain's digest and exit 0
(`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`).

#### Scenario: A host with no domain

- **WHEN** `timber init --key <file>` runs on a host whose ledger holds no entry, the file's public half an `sk-ssh-ed25519@openssh.com` key
- **THEN** the ledger's first entry registers that key for the owner and carries its signature, and the answer names the domain's digest and exits 0

#### Scenario: An owner with a plain SSH key

- **WHEN** `timber init --key <file>` runs on a host whose ledger holds no entry, the file's public half an `ssh-ed25519` key
- **THEN** the ledger's first entry registers that key for the owner and carries its signature, `timber keys` lists the key as the owner's, and an act that the key signs counts as the owner's

### Requirement: The domain's digest is the leaf of its first entry

A local trust domain's digest SHALL be `sha256:` and the lowercase hex
of its first entry's leaf, and the owner's id SHALL be that digest,
since the first entry is the owner's first key event (`trust-domain`,
`principal`, `a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: The digest and the owner's id

- **WHEN** `timber init --key <file> --json` makes a domain
- **THEN** the document's domain digest is the leaf that the ledger holds for its first entry, and its owner's id is the same digest

### Requirement: timber init prints the table that pins the domain

`timber init`'s answer SHALL print the `[roots]` table that pins the
domain in `.config/timber.toml`, a root named `local` whose `domain` is
the domain's digest, and SHALL write no file of any repository
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: The pin printed

- **WHEN** `timber init --key <file>` makes a domain whose digest is `sha256:9be0…`
- **THEN** its answer prints `[roots.local]` and `domain = "sha256:9be0…"`, and the checkout it runs in is unchanged

### Requirement: timber init answers the domain a host already has

On a host whose ledger holds entries, `timber init --key` SHALL answer the
domain as its entries give it, its digest, the owner's id and each
standing owner key, SHALL write no first entry and ask no key to sign
but for a second key and for the computer's own key where the ledger does
not hold it, and SHALL exit 0.

#### Scenario: init run twice

- **WHEN** `timber init --key <file>` makes a domain, and the same command runs again with standard input not a terminal
- **THEN** the second answers the same digest and the owner's key, the ledger holds what it held, and no key is asked to sign

### Requirement: timber init makes no second ledger

Where `ledger/host/signing-key.json` is there and the ledger holds no
entry, the computer had a ledger that is gone, and `timber init --key` SHALL
be `unreadable`, SHALL ask no key to sign and SHALL write nothing. Its words
SHALL name the folder that a backup brings back, and that a person moves away
to begin a new ledger, and SHALL say that once a backup is back a person revokes
again each key that they revoked since it was made.

#### Scenario: A ledger that is gone

- **WHEN** `timber init --key <a>` made a domain, the store's folder is then deleted, and the same command runs again
- **THEN** it exits 3 naming `ledger/host`, no key is asked to sign, and no store is made

### Requirement: A host with no domain names the owner's key

On a host whose ledger holds no entry, `timber init --second-key` with no
`--key` SHALL be refused, saying that the host has no trust domain and naming
`--key`, and SHALL write nothing and exit 1.

#### Scenario: No key named

- **WHEN** `timber init --second-key <file>` runs with no `--key` on a host whose ledger holds no entry
- **THEN** it is refused naming `--key`, exits 1, and the ledger holds no entry

### Requirement: An owner's key is a security key or a plain SSH key

`timber init` SHALL take as the key of `--key` or `--second-key` a
security key, `sk-ecdsa-sha2-nistp256@openssh.com` or
`sk-ssh-ed25519@openssh.com`, or a plain SSH key, `ssh-ed25519`. It
SHALL refuse a key of any other type, naming the key and its type before
any key is asked to sign, and SHALL exit 1
(`timbers-key-store-decides-which-key-signs`,
`every-tool-takes-a-passkey-and-both-security-key-types`,
`a-person-signs-each-act-with-the-key-itself`).

#### Scenario: A key of another type

- **WHEN** `timber init --key <file>` runs on a host with no domain, the file's public half an `ecdsa-sha2-nistp256` key
- **THEN** it is refused naming the file and `ecdsa-sha2-nistp256`, exits 1, no key is asked to sign, and the ledger holds no entry

#### Scenario: A key file with no public half

- **WHEN** `timber init --key <file>` runs and no `<file>.pub` is beside the file
- **THEN** it is refused naming `<file>.pub`, exits 1, and the ledger holds no entry

### Requirement: A key says what it signs, and whether with a touch

Before a person's key signs an entry, timber SHALL say on standard error, in
plain words, which key it asks, by its file and its fingerprint, what the
signature does, and on which computer: a security key asks for its touch, and
a plain SSH key says that it signs with no touch and that each act it signs
says so (`timbers-key-store-decides-which-key-signs`).

#### Scenario: A plain key asked to sign

- **WHEN** `timber init --key <file>` makes a domain, the file's public half an `ssh-ed25519` key
- **THEN** it names the key's file, its fingerprint and the computer, says that the key becomes the person's on it and that it signs with no touch, and asks for no touch

#### Scenario: A security key asked to sign

- **WHEN** `timber init --key <file>` runs on a host with no domain, the file's public half an `sk-ssh-ed25519@openssh.com` key
- **THEN** it asks for the touch of that key, by its file and its fingerprint, to make it the person's key on this computer and begin the computer's ledger

### Requirement: The words before a touch name the computer

The words before the first signature SHALL name the computer by the name that
its own key signs as, where the computer has one. The words before the
signature that registers that key SHALL name it by that name and its
fingerprint.

#### Scenario: A new domain on a named computer

- **WHEN** `timber init --key <a>` makes a domain on a computer whose key signs as `delta`
- **THEN** the words before the first signature name `delta`, and the words before the second name `delta`'s key and its fingerprint

### Requirement: timber init registers this computer's own key

Right after the owner's first entry, `timber init` SHALL register the key
that timber signs with on this computer as a machine's, under the name it
signs as, by an entry that the key of `--key` signs
(`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`).
Its answer SHALL name the machine, the key and the entry.

#### Scenario: A new domain

- **WHEN** `timber init --key <a>` makes a domain on a computer whose key signs as `delta`
- **THEN** entry 1 registers `a` for the owner and entry 2 the computer's key for the machine `delta`, signed by `a`, and `a` is told what it signs before each signature

#### Scenario: A head on a new domain

- **WHEN** `timber init --key <a>` made a domain, and a tool then gives timber the head of its store
- **THEN** timber signs and writes it, with no other command between

### Requirement: Setup makes the given key where there is none

Where the computer signs with the given host key and there is none,
`timber init` SHALL make the key as its first sign would
(`host-key-signer`), in weir's store of keys and in no file. It SHALL make
and keep it before any key signs, so the words before each signature name it.
It SHALL never replace a key that is there.

#### Scenario: No key

- **WHEN** `timber init --key <a>` makes a domain on a host with no bindings file and no given key
- **THEN** the given key is made, and entry 2 registers it

#### Scenario: A run that stopped before the first signature

- **WHEN** `timber init --key <a>` made the given key, `a` gave no signature, and the same command runs again
- **THEN** the first run leaves no ledger, and entry 2 of the second registers the key that the first made

#### Scenario: A key file of an earlier timber

- **WHEN** a file is at the path where an earlier timber kept the given key, and `timber init --key <a>` makes a domain
- **THEN** the domain stands without the computer's key, the file is as it was, and the answer names the file, `[signing]` and the move away, and exits 1

### Requirement: timber init run again adds the computer's key

Where the domain stands and holds the computer's key for no machine, `timber
init --key` SHALL add that one entry, so a run that stopped between the two
is mended by the next. Where the ledger holds the key, a revoked one too, it
SHALL write nothing for it. With no `--key` it SHALL register none.

#### Scenario: A run that stopped

- **WHEN** the owner's key signed entry 1 and did not sign for the computer's key, and `timber init --key <a>` runs again
- **THEN** the ledger takes one entry, which registers the computer's key

#### Scenario: All stands

- **WHEN** the ledger holds the owner's key and the computer's, and `timber init --key <a>` runs with standard input not a terminal
- **THEN** no key is asked to sign, and the ledger holds what it held

### Requirement: A computer's key that is not registered is said

Where the computer's key cannot be made or read, or it signs as no machine's
name, or the ledger holds it for the owner, `timber init` SHALL leave the
domain, and a second key, as they would be without it, SHALL say why, and
SHALL exit with the refusal's code.

#### Scenario: A name of another form

- **WHEN** the computer's key signs as `my_mac`, and `timber init --key <a>` makes a domain
- **THEN** the domain stands, and the answer names `timber keys add --machine` and exits 1

### Requirement: A ledger without the computer's key says what to do

Where the computer's key cannot be made or read, one line of `timber init`'s
answer, among the `warnings` of its JSON too, SHALL say that no store's head
is signed until the ledger holds the key, and SHALL name the command that adds
it. A second key's refusal SHALL hide none of it.

#### Scenario: A key store that is locked

- **WHEN** `timber init --key <a>` makes a domain, and the store cannot be read
- **THEN** the domain stands with no entry for the computer's key, and the answer says why, that a yes counts but not for good, and to run `timber init --key` again

### Requirement: Some computers register no key at setup

`timber init` SHALL register no computer's key on a host attached to an
account, whose ledger its attach froze
(`a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen`), and none where
`[signing]` names a key service's key, which signs as its ARN and signs no
store's head, or a workflow identity, which has no key. An owner registers a
key service's key with `timber keys add --machine`.

#### Scenario: An attached host

- **WHEN** an account's `host.toml` is on the host, and `timber init --key <a>` runs
- **THEN** the ledger takes no entry for the computer's key, and no key is made

### Requirement: timber init says where no yes counts for good

Where `[signing]` names a key service's key or a workflow identity, which
signs no store's head, `timber init --key` SHALL say in one line that a yes
counts on this computer, but not for good, in its text and among the
`warnings` of its JSON answer. It SHALL say nothing of it on a host attached
to an account.

#### Scenario: A key service's key

- **WHEN** `[signing]` names `kms`, and `timber init --key <a>` makes a domain
- **THEN** the domain stands, the ledger takes no entry for the computer's key, one line says that a yes counts but not for good, and the command exits 0

### Requirement: A local trust domain holds one person

A local trust domain SHALL hold one person, the owner of its first entry,
whatever number of keys they have. Each later person's key in it SHALL be that
owner's, and an entry that registers a person's key for anyone else SHALL be one
that fails a check. No command of timber SHALL add a second person
(`a-local-trust-domain-holds-one-person-its-owner`,
`no-one-adds-a-key-for-another-person`).

#### Scenario: An entry for another person

- **WHEN** entry 2 of the host's ledger registers a person's key for a principal that is not the owner of entry 1, and `timber keys` runs
- **THEN** it exits 3 naming entry 2 and the domain's owner, and lists no key

### Requirement: timber init registers the owner's second key

With `--second-key`, `timber init` SHALL register that key for the
owner by an entry that a standing owner key, the one `--key` names,
signs, and that the new key signs too, each in the namespace
`timber-key`, and SHALL answer both owner keys
(`a-trust-domain-keeps-two-keys-that-sign-as-an-owner`,
`no-one-adds-a-key-for-another-person`).

#### Scenario: Both keys at the first run

- **WHEN** `timber init --key <a> --second-key <b>` runs on a host with no domain
- **THEN** the ledger holds the first entry, registering `a`, and a later one, registering `b` for the owner with a signature by `a` and one by `b`, and the answer names both keys and gives no warning

#### Scenario: The second key at a later run

- **WHEN** a domain holds one owner key `a`, and `timber init --key <a> --second-key <b>` runs
- **THEN** the ledger's next entry registers `b` for the owner, signed by `a` and by `b`, and the domain's digest is unchanged

### Requirement: timber init asks for the second key on a terminal

Where `--key` names the owner's one standing key, or the key whose first
entry the run writes, `--second-key` is not given and standard input is
a terminal, `timber init` SHALL ask for the file of the owner's second
key, register the key that the answer names as `--second-key` would, and
add none for an empty answer
(`a-trust-domain-keeps-two-keys-that-sign-as-an-owner`).

#### Scenario: The ask answered

- **WHEN** `timber init --key <a>` makes a domain on a terminal, and the answer to its ask names the file `b`
- **THEN** the ledger holds the entry that registers `b` for the owner, and the answer gives no warning

#### Scenario: The ask passed over

- **WHEN** `timber init --key <a>` makes a domain on a terminal, and the answer to its ask is empty
- **THEN** the ledger holds no second key of the owner, and the answer warns that one key signs as an owner

#### Scenario: No terminal

- **WHEN** `timber init --key <a>` makes a domain with standard input not a terminal
- **THEN** it asks nothing, and its answer warns that one key signs as an owner

### Requirement: timber init warns while one key signs as an owner

`timber init` SHALL warn while fewer than two standing keys sign as an
owner, saying that a lost key leaves no owner who can sign and naming
the command that adds the second, and SHALL still exit 0 on its answer
(`a-trust-domain-keeps-two-keys-that-sign-as-an-owner`).

#### Scenario: One owner key

- **WHEN** `timber init` answers a domain whose owner holds one standing key
- **THEN** it warns that one key signs as an owner, names `timber init --second-key`, and exits 0

#### Scenario: Two owner keys

- **WHEN** `timber init` answers a domain whose owner holds two standing keys
- **THEN** it gives no warning of the owner's keys

### Requirement: A second key is refused before any key signs

`timber init` SHALL refuse a second key, before any key is asked to sign
and writing nothing, where the ledger holds or held that key, where two
standing keys already sign as an owner, or where the key of `--key` is
not a standing owner key, naming why, and SHALL exit 1.

#### Scenario: The same key twice

- **WHEN** `timber init --key <a> --second-key <a>` runs on a host with no domain
- **THEN** it is refused naming the key as one the ledger would hold already, exits 1, and the ledger holds no entry

#### Scenario: A third owner key

- **WHEN** a domain holds two standing owner keys, and `timber init --key <a> --second-key <c>` runs
- **THEN** it is refused saying that two keys sign as an owner, exits 1, and the ledger holds what it held

#### Scenario: A signing key that is not the owner's

- **WHEN** a domain holds one owner key `a`, and `timber init --key <x> --second-key <b>` runs with `x` no key of the ledger
- **THEN** it is refused naming `x` as no standing owner key, exits 1, and no key is asked to sign

### Requirement: A key that does not sign writes nothing

Where a key gives no signature that the check takes, as for a touch
that never comes, `timber init` SHALL be refused naming the key and
`ssh-keygen`'s words, and SHALL write no entry of that key; an entry
written before it SHALL stand.

#### Scenario: The first key gives no signature

- **WHEN** `timber init --key <file>` runs on a host with no domain, and the key gives no signature
- **THEN** it is refused naming the key and the signer's words, exits 1, and the ledger holds no entry

#### Scenario: The second key gives no signature

- **WHEN** `timber init --key <a> --second-key <b>` runs on a host with no domain, `a` signs, and `b` gives no signature
- **THEN** it is refused naming `b`, exits 1, the ledger holds the entries before it and none of `b`, and the answer names the domain's digest and warns that one key signs as an owner

### Requirement: Each owner key's entry is signed after the head its signer read

The entry that registers the owner's second key SHALL name the owner's
previous key event and the ledger's head that its signer read, and
SHALL be appended only after that head, else refused naming the head,
so a cut or moved ledger shows
(`each-principals-key-events-form-their-own-chain`,
`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`).

#### Scenario: The ledger moved while the keys signed

- **WHEN** `timber init --key <a> --second-key <b>` reads the ledger's head, and another entry is appended before its own is
- **THEN** its entry is refused naming the ledger's head, exits 1, and the ledger holds the other entry and not this one

### Requirement: An entry counts only with the domain's proof

timber SHALL read the ledger from its first entry, and count an entry
only where each signature that its rule asks verifies in `timber-key`,
over the message rebuilt from its own fields, by a key that stands at
its place: the first entry's by its own key, the second key's by a
standing owner key and by the new key
(`a-key-event-counts-only-with-its-domains-proof`).

#### Scenario: A second key with no signature of its own

- **WHEN** the ledger's store holds an entry that registers a key for the owner, signed by the owner's standing key and with no valid signature by the new key
- **THEN** `timber init` answers unreadable naming that entry, and exits 3

#### Scenario: A signature in another namespace

- **WHEN** the ledger's store holds an entry whose signature verifies over its message in the namespace `boom`
- **THEN** the ledger is unreadable naming that entry

### Requirement: A security key's entry counts only with its touch

A signature by a security key SHALL count only where it carries the
user-presence flag. A plain SSH key's carries none, and counts as its
owner's (`timbers-key-store-decides-which-key-signs`).

#### Scenario: A signature made with no one present

- **WHEN** the ledger's store holds an entry that a security key signed with no user-presence flag
- **THEN** the ledger is unreadable naming that entry

### Requirement: A first entry that does not count leaves the ledger unreadable

Where the ledger's first entry fails a check, `timber init` SHALL
answer unreadable, naming the first entry and why it does not count,
write nothing and exit 3, since no domain stands without it.

#### Scenario: A first entry signed over other fields

- **WHEN** the ledger's store holds a first entry whose signature verifies over a message of another key
- **THEN** `timber init` answers unreadable naming entry 1 and its signature, exits 3, and the ledger holds what it held

### Requirement: timber init answers as JSON on request

`timber init --json` SHALL print one JSON document naming the domain's
digest, the owner's id, each standing owner key with its line in
OpenSSH's form, its fingerprint and the number of its entry, each entry
the run wrote, and whether it warns.

#### Scenario: The document of a new domain

- **WHEN** `timber init --key <a> --second-key <b> --json` makes a domain
- **THEN** the document names the digest, the owner's id, the two keys with their OpenSSH lines, fingerprints and entries 1 and 3, entries 1 to 3 as written by the run, and no warning

### Requirement: The ledger holds no secret

Each entry that `timber init` writes SHALL hold public keys and
signatures alone, and timber SHALL read no private half of a key: the
signer that `ssh-keygen` is reads it
(`every-member-sees-every-public-key-and-each-change`).

#### Scenario: The entries of a new domain

- **WHEN** `timber init --key <a> --second-key <b>` makes a domain and the ledger's entries are read
- **THEN** they hold the two keys' public halves and their signatures, and no byte of either key's file but its public half

### Requirement: timber init keeps which key signs on this computer

A run of `timber init --key <file>` that ends with the host's domain
SHALL keep the file's absolute path, the key's name and its fingerprint
in `ledger/host/signing-key.json`, as the key that signs on this computer
(`a-person-names-their-key-once-and-timber-asks-for-it`). `--name` SHALL
give the name, and `--askpass` the program that gives the key's
passphrase, whose absolute path is kept with the key. No entry of the
ledger SHALL hold the paths or the name.

#### Scenario: No name given

- **WHEN** `timber init --key <a>` runs with no `--name`
- **THEN** the key keeps the name it was kept by for that file, or else takes the file's own name, and another key in that file takes the file's own name too

#### Scenario: A domain that the host has already

- **WHEN** `timber init --key <a>` runs on a host whose domain holds `a` as a standing owner key
- **THEN** `a` is kept as the key that signs, and no key is asked to sign

#### Scenario: A named key

- **WHEN** `timber init --key <a> --name "the blue key"` makes a domain
- **THEN** `a`'s absolute path is kept with the name `the blue key`, and no entry of the ledger holds either

#### Scenario: A program for the passphrase

- **WHEN** `timber init --key <a> --askpass <program>` runs, then `timber init --key <a>`, then `timber init --key <a> --askpass ''`
- **THEN** the program is kept with `a` after the first run and after the second, and none is kept after the third

#### Scenario: A key that is no standing owner key

- **WHEN** a domain holds one owner key `a`, and `timber init --key <x>` runs with `x` no key of the ledger
- **THEN** it is refused, and the key kept before stays

#### Scenario: A file that cannot be written

- **WHEN** the domain is made and `signing-key.json` cannot be written
- **THEN** the domain is answered with a warning that says why, and the run exits 3

### Requirement: A key's name is one line that a person can read

A key's name SHALL be one line of up to 64 characters with no mark that
sets the text's direction. A name of another form, given with `--name`,
taken from the file or read back, SHALL be neither kept nor answered.

#### Scenario: A file whose name is no key's name

- **WHEN** `timber init --key <a>` makes a domain with no `--name`, and `a`'s own name is longer than 64 characters
- **THEN** the domain is answered with a warning that names `--name`, the run exits 1, and no key is kept

### Requirement: timber init begins a new ledger once the old one's folder is away

Where timber kept a last head of `ledger_local` and `ledger/host/` of its data
folder is not there, `timber init --key <file>` SHALL begin a new ledger, and
keep its head in the place of the old one's. No other act SHALL begin one there
(`timber-refuses-a-hosts-own-ledger-that-does-not-go-on-from-the-last-head-it-read`).

#### Scenario: A new ledger begun

- **WHEN** a ledger was last read at entry 5, a person moves `ledger/host/` of the data folder away, and `timber init --key <file>` runs twice
- **THEN** the first run makes a new domain, the second answers that domain and writes no first entry, and `last-head.json` keeps the new ledger's head

#### Scenario: No owner's key named

- **WHEN** `ledger/host/` of the data folder is gone, the last head is kept, and `timber init --second-key <file>` runs with no `--key`
- **THEN** it exits 3 saying which entries are missing, no key is asked to sign, and no ledger is made

### Requirement: timber init says that the old ledger is gone

A run that begins a new ledger in the place of one whose last head timber kept
SHALL say once how many entries the old one had, that nothing signed before
counts in the new one, that each policy that pins the old domain has to pin the
new one, and that a person goes back by putting the old folder back and moving
`last-head.json` away.

#### Scenario: What the run says

- **WHEN** a ledger was last read at entry 5, `ledger/host/` of the data folder is moved away, and `timber init --key <file>` runs twice
- **THEN** the first run says on standard error that the ledger of 5 entries is gone, and what follows from it, and the second says nothing of it

### Requirement: timber init says that an attached host's key is left out

On a host attached to an account, `timber init --key` SHALL say in one line,
in its text and among the `warnings` of its JSON answer, that it registers no
key of this computer's, since the attach froze the computer's own ledger. The
line SHALL change no exit code.

#### Scenario: An attached host's line

- **WHEN** an account's `host.toml` is on the host, and `timber init --key <a>` runs
- **THEN** one line says that this computer's key is left out and that the attach froze the ledger, and the exit is as it would be without the line

#### Scenario: A host with no account

- **WHEN** no account's `host.toml` is on the host, and `timber init --key <a>` registers the computer's key
- **THEN** no such line is said
