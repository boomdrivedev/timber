# Spec Delta

## ADDED Requirements

### Requirement: A reader can name one signer in place of a policy file

`timber verify --proof` SHALL take `--signer` in place of `--policy-file`, never
both: a workflow's identity with its branch, as the certificate has it, or a file
with a P-256 public key in PEM or an SSH public key. It SHALL check as under a
policy that lists that signer alone for build records and moves and asks for a
build record by it. A key given so SHALL vouch for no landing
(`what-a-proofs-reader-says-for-itself@862979a190e2`).

#### Scenario: A workflow

- **WHEN** the reader gives the identity of the workflow on `main` that signed the build record and the last move
- **THEN** the last move counts, and the exit is 0

#### Scenario: A key's file

- **WHEN** the reader gives the file of the key that signed them
- **THEN** `landing` is the one thing not checked, and the exit is 1

#### Scenario: Another signer

- **WHEN** the reader gives the file of a key that signed neither
- **THEN** the last move is refused, and the exit is 1

#### Scenario: A channel that takes from another

- **WHEN** the reader gives the signer of the last move, which moved `stable` once its requirements were met by a version that `beta` held
- **THEN** the last move is refused, since the reader names no channel that `stable` takes from

#### Scenario: A person's move by another key

- **WHEN** the reader gives the signer of the build record, and a person moved the channel back by a key of their own
- **THEN** the last move is refused, and the exit is 1

#### Scenario: A person's move by the signer given

- **WHEN** the signer that the reader gives made the last move as a person's
- **THEN** whether its key is a person's is among the things not checked, and the exit is 1

#### Scenario: A file that holds no key

- **WHEN** the file given holds no public key
- **THEN** it is unreadable, named by the path that the reader gave

### Requirement: With nobody to trust nothing is checked

With neither a policy file nor a signer, the command SHALL check nothing, SHALL
tell who signed each kind of record by what the records themselves name, SHALL say
that nothing of it was checked, and SHALL exit 2. It SHALL name no default.

#### Scenario: Neither given

- **WHEN** a reader gives a proof whose build record and move a workflow signed, and neither `--policy-file` nor `--signer`
- **THEN** the words name that workflow's identity and both ways to say whom to trust, no answer is printed, and the exit is 2

### Requirement: The reader's own files are held to the proof

The reader MAY give any number of files. For each, the check SHALL compare the
SHA-256 of its bytes with the one that the proof gives for the version's file of
the same name. It SHALL answer each file apart, as one that matches or as
refused, and the exit SHALL be 0 only where each file matches and the last move
counts.

#### Scenario: A download that is the version's

- **WHEN** a reader gives `web.tar.gz` with the bytes that the version holds, and the last move counts
- **THEN** the answer says that `web.tar.gz` matches, and the exit is 0

#### Scenario: Right bytes of a version that does not count

- **WHEN** `web.tar.gz` has the bytes that the proof gives, and the last move is refused
- **THEN** the answer says that the file matches the proof, says that the move is refused and why, and the exit is 1

#### Scenario: No file given

- **WHEN** the reader gives no file
- **THEN** the proof is checked as before, and the answer names no file as given

### Requirement: A refused file is named with the reason

The answer SHALL name each file that is refused and say why: that its SHA-256 is
another than the one that the proof gives, with both; or that the version has no
file of its name, with the names that it has. Where the bytes are those of
another file of the version, it SHALL name that file.

#### Scenario: A changed program

- **WHEN** one byte of `web.tar.gz` was changed
- **THEN** `web.tar.gz` is refused naming its own SHA-256 and the one that the proof gives, and the exit is 1

#### Scenario: Another system's program under this one's name

- **WHEN** the file named `shop-x86_64-linux.tar.gz` holds the bytes of the version's `shop-aarch64-linux.tar.gz`
- **THEN** it is refused, saying that its bytes are those of `shop-aarch64-linux.tar.gz`

#### Scenario: A file that the version lacks

- **WHEN** the reader gives `extra.tar.gz`, and the version holds `web.tar.gz` alone
- **THEN** it is refused, saying that the version has no `extra.tar.gz` and has `web.tar.gz`

#### Scenario: One wrong file of two

- **WHEN** the reader gives two files, and one has other bytes
- **THEN** the answer says that the one matches and that the other is refused, and the exit is 1

### Requirement: A file that is not there is told apart from a wrong one

A given file, a proof, a policy file or a key's file that is not there SHALL be
answered absent, and one that cannot be read, unreadable, each naming the file by
the path that the reader gave. Neither SHALL be told as refused.

#### Scenario: A proof that was not downloaded

- **WHEN** the reader names `timber-proof.json`, which is not in the folder
- **THEN** the answer is absent, naming the proof and `timber-proof.json`, and the exit is 4

#### Scenario: A program that was not downloaded

- **WHEN** the reader gives `web.tar.gz`, which is not in the folder
- **THEN** the answer is absent naming `web.tar.gz`, and the exit is 4

### Requirement: The guide shows the whole check of a download

The guide SHALL show how a person checks a program from a release with a released
timber: what to download, the whole command to copy, and the answer of a right
file and of a changed one. It SHALL say where the reader learns the signer from,
and what the check cannot show.

#### Scenario: A reader with a new computer

- **WHEN** a person who has timber's program alone follows the guide's part on a download
- **THEN** each file that they need is in the release or written out in the guide, and no step signs in anywhere

## MODIFIED Requirements

### Requirement: The guide lists what a release's proof makes public

The guide SHALL list what `proof = true` makes public: who signed, a key of AWS
KMS by its ARN, which holds the number of the AWS account, the checks and how they
ended, the channel's moves, the times and the commits. It SHALL list the kinds of
record that the file holds, and say that it names no installation and no
credential, that a copy can't be called back, and that the release has no such file
for the few seconds in which a later apply replaces it.

#### Scenario: A project that signs by a key service

- **WHEN** a person reads the guide before they write `proof = true`
- **THEN** it tells them that the number of their AWS account becomes public, and which kinds of record the file holds

### Requirement: A proof is checked with what the reader gives alone

The check SHALL take the proof and the reader's own anchors: a policy file or one
signer, the channel, the repository's address, the component, the governed branch,
the files that they have and the moment. It SHALL read each root file that the
policy names from the policy file's own folder, and nothing else: no store,
checkout, bindings file or service
(`a-bundle-is-verified-under-a-given-root-with-no-service@e2b1e1c9e6aa`).

#### Scenario: A host with nothing of timber's

- **WHEN** a proof is checked on a host with no bindings file, no checkout and no network
- **THEN** it is answered as on the host that deploys

#### Scenario: A policy in the proof's words

- **WHEN** the policy file given lists no key that signed the version's build records
- **THEN** the last move is refused, whoever the publisher's own policy lists
