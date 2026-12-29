# host-key-signer Specification

## Purpose
The signer seam (B.4) bound to a key file on the host, held as sluice's
signers hold theirs (C.8): claims signed as the host running timber,
told apart by the public key the policy lists, with no credential kept.

## Requirements

### Requirement: A host key is a key file only its owner reads

The profile SHALL be bound with the signer's name and the path of an
Ed25519 private key in OpenSSH's format with no passphrase, the form
sluice signs with (C.8). A key file whose mode lets anyone but its owner
read it SHALL be refused with the words `which lets others read it` and
`chmod 600`, and nothing signed; a key with a passphrase SHALL be
refused saying timber signs with none to type.

#### Scenario: A key others may read

- **WHEN** a claim is signed with a key file of mode 0644
- **THEN** sign is refused from the signer naming the file, its mode and `chmod 600`, and no envelope is answered

#### Scenario: A key with a passphrase

- **WHEN** a claim is signed with a key file encrypted under a passphrase
- **THEN** sign is refused naming the file and saying timber signs with no passphrase to type

#### Scenario: A key of another algorithm

- **WHEN** a claim is signed with an RSA key file
- **THEN** sign is refused naming the key's algorithm, and no envelope is answered

### Requirement: sign signs as the host's own identity alone

sign SHALL sign a claim only as the signer the profile is bound with:
asked to sign as any other identity, it SHALL answer absent naming that
identity, and nothing is signed (79, 11, core.8). The envelope SHALL
hold the claim's payload, its payload type, the bound signer's name and
one SSH signature over the DSSE pre-authentication encoding of the two,
in timber's own signature namespace.

#### Scenario: Signed as the host

- **WHEN** the profile bound as `host` signs a provenance claim as `host`
- **THEN** the envelope holds that claim, names `host`, and its signature is an armored SSH signature that verifies against the key's public half in timber's namespace over the envelope's pre-authentication encoding, and in no other namespace

#### Scenario: Asked to sign as another

- **WHEN** the profile bound as `host` is asked to sign as `gate`
- **THEN** the answer is absent from the signer naming `gate`, and no key file is read

### Requirement: The key is read at the moment of use and kept nowhere

sign SHALL read the key file each time it signs and SHALL keep nothing
of the key afterwards: not in the profile between signatures, not in the
envelope, and not in any file it writes (64, core.21). A key file a bindings file names that is not there SHALL be
answered absent naming the identity and the path: no identity is at
hand (79). The given host key is read from weir's store of keys, and made
where there is none, as its own requirements say.

#### Scenario: The key replaced between two signatures

- **WHEN** a claim is signed, the key file replaced by another key, and a claim signed again
- **THEN** the second envelope verifies with the new key's public half and not the old one's

#### Scenario: The key file removed after a signature

- **WHEN** a claim is signed with a key a bindings file names, the key file removed, and a claim signed again
- **THEN** the second sign answers absent naming the identity and the key file's path

#### Scenario: Nothing of the key leaves it

- **WHEN** a claim is signed with a key in a temporary directory
- **THEN** the envelope's bytes hold neither the private key's file text nor its secret bytes, and the directory holds only the files the test wrote

### Requirement: A key file that cannot be read is unreadable

A key file that is there and cannot be read, or that does not parse as
an OpenSSH private key, SHALL be answered unreadable naming the file and
carrying the operating system's or the parser's words verbatim, never
absent and never refused (58, 59, core.19).

#### Scenario: A key file that is a directory

- **WHEN** the bound key path is a directory and a claim is signed
- **THEN** sign answers unreadable from the signer naming the path, carrying the operating system's words

#### Scenario: A key file that is not a key

- **WHEN** the bound key file holds text that is no OpenSSH private key
- **THEN** sign answers unreadable naming the file, carrying the parser's words

### Requirement: verify tells a claim by the public key the policy lists

verify SHALL answer the first signer given, in order, whose verifier is
an SSH public key that made a valid signature, in the signing name of
what it is asked as, over exactly the envelope's payload and payload type
(80, C.8). It SHALL read no key file and reach nothing. The name the
envelope gives its signer SHALL decide nothing (core.7).

#### Scenario: Verified with no key file on the machine

- **WHEN** an envelope the host signed is verified on a machine with no key file, against signers listing the host's public key
- **THEN** verify names the host's signer, not expired

#### Scenario: The envelope names another signer

- **WHEN** an envelope signed by the host's key is changed to name `gate` as its signer and verified against signers listing `gate` with another key and `host` with the host's key
- **THEN** verify names `host`

#### Scenario: The payload type changed

- **WHEN** an envelope's payload type is changed after signing and it is verified against the host's signer
- **THEN** verify is refused, saying none of the signers checked made it

### Requirement: A signature by no listed key is refused naming its key

When no signer given lists the key that made the signature, verify SHALL
be refused, naming the signers it checked, with words naming that key by
its SHA-256 fingerprint and the name the envelope gives itself, so whoever
reads the refusal can tell whose claim it was (S5, 9, 80).

#### Scenario: S5's verdict from another host

- **WHEN** a verdict claim signed with a second host's key is verified against signers listing only the first host's key
- **THEN** verify is refused naming the first host's signer as checked, and its words carry the second key's `SHA256:` fingerprint

### Requirement: An envelope this profile cannot read is refused, not unreadable

An envelope whose signature is no SSH signature, one that is not the text of
the `.sig` file byte for byte as `ssh-keygen` writes it, or one made in another
namespace, SHALL be refused as made by none of the signers checked, never
unreadable, so the core asks the next signer bound (80). A signer given
whose verifier is not an SSH public key SHALL be passed over and still
named among those checked.

#### Scenario: Another profile's envelope

- **WHEN** an envelope signed by the fake signer is verified by this profile
- **THEN** verify is refused, saying none of the signers checked made it

#### Scenario: A signature with Windows line ends

- **WHEN** an envelope's signature is the listed key's `.sig` file with `\r\n` at the end of each line
- **THEN** verify is refused, its words saying that the signature is not the text of a `.sig` file as `ssh-keygen` writes it

#### Scenario: A signature in another namespace

- **WHEN** an envelope's signature was made with the listed key in the namespace `git`
- **THEN** verify is refused, its words naming the namespace the signature was made in

#### Scenario: A signer verified by a key's name

- **WHEN** the signers given are one whose verifier is a key service key's name and one listing the host's public key
- **THEN** verify names the host's signer, and a refusal names both as checked

### Requirement: A listed key that cannot be read is unreadable

A signer given whose verifier names an SSH key type and does not parse
as an OpenSSH public key with options this profile reads SHALL make
verify unreadable, naming that signer and carrying the parser's words,
never a refusal and never passed over (58, 59).

#### Scenario: A listed key with a broken body

- **WHEN** a signer's verifier is `ssh-ed25519` followed by text that is not a key
- **THEN** verify answers unreadable naming that signer and carrying the parser's words

### Requirement: A listing past its valid-before is told as expired

A listed key MAY carry OpenSSH's `valid-before` option, a UTC time ending
in `Z`. Once that time has passed, a signature by the key SHALL be
answered as made by its signer and expired, never as valid and never as
absent (81). A `valid-before` time with no `Z` SHALL be unreadable, so no
host's time zone changes the answer.

#### Scenario: A listing that has expired

- **WHEN** an envelope the host signed is verified against the host's key listed with `valid-before="20000101Z"`
- **THEN** verify names the host's signer and says it has expired

#### Scenario: A listing still standing

- **WHEN** the host's key is listed with a `valid-before` a year from now
- **THEN** verify names the host's signer, not expired

#### Scenario: A time with no zone

- **WHEN** the host's key is listed with `valid-before="20991231"`
- **THEN** verify answers unreadable naming the host's signer and saying the time must end in `Z`

### Requirement: The signer group passes against a key in a temporary directory

The profile SHALL pass the conformance suite's signer group, a fresh key
in a temporary directory per scenario, in the profile's own tests (93).
A scenario that asks verify to be unreachable SHALL be reported not
applicable with the reason that this profile's verify reaches nothing.

#### Scenario: The signer group over the host key

- **WHEN** the profile's tests run the signer group over a rig binding a fresh key in a temporary directory
- **THEN** every scenario passes but the unreachable signer's, which the report names not applicable with its reason

### Requirement: The profile can be bound to verify only

The host-key profile SHALL be bindable with no signer and no key file,
for a host that verifies and signs nothing: verify then tells a claim by
the keys the policy lists exactly as a profile with a key does, and sign
answers absent for every identity, saying no identity is at hand, with
no file read (79, 80, 64).

#### Scenario: Verify on a host with no key

- **WHEN** the verify-only profile is asked who made an envelope the host `laptop` signed, given a policy listing `laptop`'s public key
- **THEN** it answers `laptop`, having read no key file

#### Scenario: Sign on a host with no key

- **WHEN** the verify-only profile is asked to sign a claim as any identity
- **THEN** it answers absent, saying no identity is at hand, and reads no file

### Requirement: The given host key is made on first use

A sign by the host key bound as the given one, where neither half of it is
there, SHALL make an Ed25519 key with no passphrase and sign with it (118,
C.8). The private half SHALL lie in weir's store of keys alone, the macOS
keychain or a Linux user's `systemd-creds`, and in no file that timber writes
(`a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec`).
It SHALL be read back once when it is kept, and read at the moment of each
signature.

#### Scenario: The first sign

- **WHEN** the given host key is asked to sign a claim as the host's name and no key is there
- **THEN** the store keeps the key, `signing.key.pub` is the one file made, the envelope verifies against the public half it holds, and that line, read as a policy listing, tells the envelope as made by the host's name

#### Scenario: The second sign

- **WHEN** the given host key signs a second claim
- **THEN** it signs with the key the first sign made, and neither the store nor the file is written again

#### Scenario: A store that gives back another

- **WHEN** the store takes the key and gives back another secret
- **THEN** sign answers unreadable in weir's words, which hold nothing of the key, and no public half is written

#### Scenario: Verify makes nothing

- **WHEN** the host key bound verify-only verifies an envelope on a host with no given key
- **THEN** no key and no file is made

### Requirement: Each data folder has a given host key of its own

The store SHALL keep the given host key under the folder that holds its
public half, each link in that folder's path resolved. A run with another data
folder SHALL neither read nor replace that key. A run that reaches the same
folder by another path SHALL sign with the folder's key.

#### Scenario: Two data folders

- **WHEN** the given host key signs in two data folders of one user
- **THEN** the store keeps two keys, and each folder's `signing.key.pub` is the public half of its own

#### Scenario: A link to a data folder

- **WHEN** a run reaches a data folder through a link, and the link then leads to another folder
- **THEN** each run signs with the key of the folder that the link leads to

### Requirement: The given host key's public half is a file

The given host key's public half and its name SHALL lie in
`timber/host/signing.key.pub` in the user's data directory
(`$XDG_DATA_HOME`, or `~/.local/share` where that variable is unset or
empty), one line that names the signer, as a policy lists it. Its directory
SHALL be made with mode 0700 where it is not there. The file SHALL be written
only once the store has given the key back.

#### Scenario: A run that stopped between the two

- **WHEN** the store keeps the key and no `signing.key.pub` is there
- **THEN** the next sign, or `timber init`, writes the public half of that key and signs with it, and makes no other

#### Scenario: A directory that cannot be written

- **WHEN** the directory cannot be made
- **THEN** sign answers unreadable naming it, carrying the operating system's words, and no key is made

### Requirement: The given host key is never replaced

A given host key that stands SHALL never be replaced. Two first signs at once
SHALL end with one key. A store that cannot be read, one that keeps no key for
a `signing.key.pub` that is there, and one that keeps another key than that
file's SHALL each be answered unreadable, saying so, and no second key SHALL
be made (core.54).

#### Scenario: Two first signs at once

- **WHEN** two processes sign with the given host key at once and no key is there
- **THEN** one key is made, and both envelopes verify against it

#### Scenario: A store that is locked

- **WHEN** the store cannot be read, whether or not `signing.key.pub` is there
- **THEN** sign answers unreadable in weir's words, saying that no other key is made and how a person unlocks the store, and nothing is kept or written

#### Scenario: A key that is gone from the store

- **WHEN** `signing.key.pub` is there and the store keeps no key
- **THEN** sign answers unreadable naming that file, and no key is made

### Requirement: A read of the given host key ends within a limit

A read of the given host key from the store SHALL end at `KEY_READ_FOR`, the
10 seconds that weir gives a read of a host's key, and a sign then SHALL
answer unreadable, saying so
(`no-wait-on-another-tool-holds-a-resident-past-its-bounds`). While a read
that passed its limit goes on, no other read of the process SHALL ask the
store, and each SHALL answer at once.

#### Scenario: A store that waits on a person

- **WHEN** the store asks a person to unlock it, nobody answers, and a store's head is to be signed
- **THEN** the sign answers unreadable at the limit, and one while that read goes on answers at once, with the store asked once

#### Scenario: The store unlocked

- **WHEN** a person then unlocks the store, and a head is to be signed
- **THEN** the key signs it

### Requirement: A computer with no key store makes no given key

Where weir has no store on the computer, sign SHALL be refused, and no key
and no file SHALL be made. The words SHALL say why there is no store, and
SHALL name `[signing]` and a key file that the person makes.

#### Scenario: An older systemd

- **WHEN** the given host key signs on a Linux computer whose systemd is older than 256
- **THEN** sign is refused naming that version, `ssh-keygen` and `[signing]`, and nothing is made

### Requirement: A key file of an earlier timber is refused

Where anything lies at `timber/host/signing.key` in the user's data
directory, where an earlier timber kept this key, each use of the given host
key SHALL be refused: a sign, `timber init`, a note's sign and its note key.
It SHALL neither read the file nor pass over it. The words SHALL give two
ways: to name the file in `[signing]`, or to move it and its public half away.
A file that `[signing]` names SHALL be read as any key file, there too.

#### Scenario: A file at the old path

- **WHEN** a key file is at that path and the given host key is asked to sign
- **THEN** it is refused naming both ways, the file is as it was, and the store is as it was

#### Scenario: The file named

- **WHEN** `[signing]` names that file with its signer, and a claim is signed
- **THEN** the file's key signs it

### Requirement: The given host key signs as the host's name

The given host key's signer SHALL be the name `signing.key.pub` gives where
that file is there, and otherwise the host's own name as the operating
system answers it, its first label in lower case, which becomes the
name `signing.key.pub` gives once the key is made (11, 104). A host name
that is empty or cannot be read SHALL be answered unreadable naming the
host's name, carrying the operating system's words where it has them.

#### Scenario: A fresh host

- **WHEN** the host's name is `Laptop.local` and no `signing.key.pub` is there
- **THEN** the given signer is `laptop`, and the key made on first use names `laptop` in `signing.key.pub`

#### Scenario: The host renamed after the key was made

- **WHEN** `signing.key.pub` names `laptop` and the host is now named `desk`
- **THEN** the given signer is still `laptop`

#### Scenario: A public half that cannot be read

- **WHEN** `signing.key.pub` is there and holds no OpenSSH public key line naming a signer
- **THEN** a publish answers unreadable naming `signing.key.pub`, carrying the parser's words, and nothing is signed

### Requirement: Only a sign or timber init makes the given host key

Only a sign, or `timber init`, which registers the key in the host's trust
domain
(`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`),
SHALL make the given host key.

#### Scenario: A binding makes none

- **WHEN** a publish is bound on a host with no given key, and signs nothing
- **THEN** no key and no file is made

### Requirement: The profile reads a listing that names an SSH key type

reads SHALL answer that the profile reads a listing whose verifier has a
word naming an SSH key type, one that begins `ssh-`, `ecdsa-` or `sk-`,
whether or not the rest of it parses, and that it does not read any
other listing. It SHALL read no file and reach nothing to answer
(`a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A host key listed

- **WHEN** reads is asked of a listing `ssh-ed25519 AAAA… host@laptop`, and of one with the option `valid-before="20300101000000Z"` before its key type
- **THEN** it answers that the profile reads each

#### Scenario: A listed key with a broken body

- **WHEN** reads is asked of a listing that is `ssh-ed25519` followed by text that is not a key
- **THEN** it answers that the profile reads it, and verify against that signer answers unreadable naming it

#### Scenario: Listings of no SSH key type

- **WHEN** reads is asked of the listings `hello` and `arn:aws:kms:us-east-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab`
- **THEN** it answers that the profile reads neither

### Requirement: Each signature is told in the one signing name of what it is asked as

verify SHALL tell a merge queue's result in the merge queue's signing
name, `sluice-run`, alone, and every claim of timber's in timber's,
`timber-claim`, alone. It SHALL try no signature in a second name. A
signature in the other name SHALL be refused as made by none of the
signers checked, its words naming the name it was made in and the one asked.

#### Scenario: A result signed by sluice

- **WHEN** a record that a computer signed as sluice signs one is verified as a result, against a signer listing its key
- **THEN** verify names that signer

#### Scenario: A result signed in timber's name

- **WHEN** the same statement is signed by the same key in `timber-claim` and verified as a result
- **THEN** verify is refused, its words naming `timber-claim` and `sluice-run`

#### Scenario: A move signed in the merge queue's name

- **WHEN** a promotion is signed by a listed key in `sluice-run` and verified as a claim of timber's
- **THEN** verify is refused, its words naming both names

#### Scenario: sluice's own example

- **WHEN** the signed run that sluice publishes as its example is verified as a result, against its example key
- **THEN** verify names that key's signer

### Requirement: sign signs in timber's name alone

sign SHALL sign every claim in `timber-claim`, a verdict among them, so
nothing that timber signs verifies as a merge queue's result.

#### Scenario: A verdict that timber signed

- **WHEN** the profile signs a claim of the kind verdict and the envelope is verified as a result against its own key
- **THEN** verify is refused

### Requirement: The profile gives the listing that would name a key

Asked for the listing that would name an envelope's maker, the profile
SHALL answer the public key of the envelope's first SSH signature that is
good over its payload in the signing name asked, as a policy's `ssh` line
lists it. It SHALL answer none where no signature is good, and SHALL read
no file.

#### Scenario: A result by a key no policy lists

- **WHEN** the listing is asked of a result that a computer signed
- **THEN** it is `ssh-ed25519` and the key's body, and a signer of that listing is told as the result's maker

#### Scenario: A changed result

- **WHEN** the result's payload is changed after it was signed
- **THEN** the answer is none

#### Scenario: The other name

- **WHEN** the listing is asked, as a result's, of an envelope signed in `timber-claim`
- **THEN** the answer is none

### Requirement: The profile gives the fingerprint of a listed key

Asked for the fingerprint of an `ssh` listing, the profile SHALL answer the
SHA-256 fingerprint of its key, as `ssh-keygen -l` prints it, and none for a
listing that is no SSH key. A comment after the key SHALL change nothing.

#### Scenario: One key listed two ways

- **WHEN** the fingerprint is asked of a key's listing with a comment and of the same one without
- **THEN** both answers are the same, and are what `ssh-keygen -l` prints of the key

### Requirement: The host key signs a note as the host's own identity alone

The profile SHALL sign a note only as the signer it is bound with, by
an Ed25519 signature over the note's text under the key name of its
first line, its key hash the first four bytes of the SHA-256 of that
name, a newline, the byte 1 and the key's 32 bytes, as C2SP's signed
note gives it; asked as another identity, it SHALL answer absent
naming it.

#### Scenario: A note signed as the host

- **WHEN** the profile bound as `delta` signs a checkpoint's text as `delta`
- **THEN** the signed note verifies under the key's public half by a C2SP verifier of the note's first line

#### Scenario: A note asked as another

- **WHEN** the profile bound as `delta` is asked to sign a note as `gate`
- **THEN** it answers absent naming `gate`, and no key file is read

### Requirement: The host key answers its note key from the key file

note key SHALL answer the public half of the bound key file, read at the
moment of use as sign reads it, refused as sign refuses a key others may
read, a key with a passphrase or a key of another algorithm, and SHALL
keep nothing of the key afterwards (64, core.21). The given host key's SHALL
be read from `signing.key.pub`, and the store not asked.

#### Scenario: A key others may read

- **WHEN** note key is asked of a key file of mode 0644
- **THEN** it is refused naming the file, its mode and `chmod 600`

### Requirement: A note's sign makes no host key

A note key or a note's sign by the given host key SHALL make no key:
where no `signing.key.pub` is there, it SHALL answer absent naming
that path, and make no directory and no file.

#### Scenario: A host whose given key was never made

- **WHEN** the given host key is asked to sign a note, and it has no public half
- **THEN** it answers absent naming the path, and `timber/host` is not made

### Requirement: A host key's signature gives its key's fingerprint

The signature SHALL give the key's SHA256 fingerprint as its key id. The
key id SHALL be a hint: verify SHALL decide nothing by it.

#### Scenario: The key that signed

- **WHEN** the profile bound as `host` signs a claim
- **THEN** the signature's key id is the SHA256 fingerprint of the key's public half
