# proof-verification Specification

## Purpose
The check of a version's proof with the reader's own policy and nothing else:
what it counts, what it refuses, and what it says that no file can show.

## Requirements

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

### Requirement: The last move is judged as an apply judges it

The check SHALL count the proof's last move only where it is to the index that
the proof holds, and where the one check of a move counts it under the policy
given: its signer, its place after the move before it, the version's build
records and each claim that the policy asks for
(`a-reconciler-verifies-before-every-apply@3687b81533e0`).

#### Scenario: A version that counts

- **WHEN** the policy given asks for a provenance and a verdict by `ci`, both are in the proof, and `ci` signed the last move
- **THEN** the answer says that the move counts, and names the claims that met the policy

#### Scenario: A result that lacks

- **WHEN** the policy given asks for a review that the proof does not hold
- **THEN** the last move is refused naming the review

#### Scenario: A move to another version

- **WHEN** the last move is to another index than the one in `indexes`
- **THEN** it is refused naming both

### Requirement: A last move by a listing that has ended is refused

The check SHALL refuse the last move where the policy given lists the key that
signed it with a `valid-before` that has passed at the check's moment, naming
the signer. It SHALL do so whatever time the move names, since that time is the
signer's own word and no file shows when the key signed. An earlier move by
such a key SHALL be told as any other.

#### Scenario: Over before the move's own time

- **WHEN** `studio` signed the last move, which names 22 December, and the reader's line of `studio` ended on 1 December
- **THEN** the last move is refused, saying that the listing `[signers.studio]` has ended

#### Scenario: Over before today

- **WHEN** that line ended on 25 December, and the proof is checked on 29 December
- **THEN** the last move is refused in the same words

### Requirement: Each file is told by its own SHA-256

The answer SHALL name each file of the version with the SHA-256 of its bytes,
as its manifest gives it. The check SHALL refuse a proof where a manifest's
bytes have another digest than the one that they stand under, that lacks a
manifest that the index names, or that holds one that the index does not name,
each by its digest.

#### Scenario: A file's digest

- **WHEN** a proof of one file, `web.tar.gz`, is checked
- **THEN** the answer names `web.tar.gz` with the digest that `sha256sum` prints for its bytes

#### Scenario: A changed manifest

- **WHEN** a manifest in the proof names the SHA-256 of other bytes, under the digest that it had
- **THEN** the check is refused naming both digests

#### Scenario: A missing manifest

- **WHEN** the index names a manifest that the proof does not hold
- **THEN** the check is refused naming that manifest

#### Scenario: One manifest more

- **WHEN** the proof holds a manifest that the index does not name
- **THEN** the check is refused naming that manifest

### Requirement: No two files of a proof have one name

The check SHALL refuse a proof whose index names two files by one name, naming it,
since the name then tells the bytes of neither.

#### Scenario: Two files of one name

- **WHEN** the index names two files `web.tar.gz`, each with a manifest of its own
- **THEN** the check is refused naming `web.tar.gz`

### Requirement: What is no plain file is refused by its name

The check SHALL refuse a proof whose index names an artifact that is no plain
file, naming it, since no answer tells its bytes. The version's notes, which
timber writes and nobody installs, SHALL be named apart in the answer.

#### Scenario: A package beside the files

- **WHEN** the index names `web.tar.gz` and the npm package `shop`
- **THEN** the check is refused naming the npm package `shop` and its manifest

#### Scenario: A version with notes

- **WHEN** the index names `web.tar.gz` and the version's notes
- **THEN** the answer names the file, and the notes by their manifest's digest

### Requirement: A record of an unknown type is told as not checked

The answer SHALL name each record of `claims` that holds no claim that timber
knows, once, by its statement's `predicateType`, or by its payload's type where
it holds no statement, and SHALL say `not_checked` of it. It SHALL change neither
the last move's answer nor the exit
(`timbers-verify-checks-its-own-steps-and-tells-another-tools-as-not-checked@3d2bad7947aa`).

#### Scenario: A type of a later timber

- **WHEN** `claims` holds a record of the type `https://later.example/withdrawn/v1`, and the last move counts
- **THEN** the answer names that type as not checked, and the exit is 0

### Requirement: Each claim of the version is told

The answer SHALL name each claim of the proof whose kind it knows, with the
file or index that it is about, its kind and its signer, and whether it counts,
is refused or is not checked. A claim that is refused or is not checked and that
the policy does not ask for SHALL change neither the last move's answer nor the
exit.

#### Scenario: A claim by a stranger

- **WHEN** `claims` holds a review by a key that the policy lists nowhere, and the policy asks for none
- **THEN** the review is told as refused, and the last move counts

#### Scenario: A payload that was altered

- **WHEN** one byte of a build record's payload is altered, and no other record of that file is held
- **THEN** the claim is refused, and so is the last move

### Requirement: A claim is held to the repository and the component given

The check SHALL refuse a claim or a move that names another repository or
another component than the reader gave, naming both, and one of timber's own
that names no repository (`claim-names`). It SHALL hold each result that a
build record carries to that repository in the same way.

#### Scenario: One key, two projects

- **WHEN** the reader gives `https://github.com/acme/shop`, and a listed key signed the file's only build record for `https://github.com/acme/site`
- **THEN** the claim is refused naming both addresses, and the last move is refused

#### Scenario: A record that names no repository

- **WHEN** the only build record of a file, of timber's build type, names no repository
- **THEN** it is refused, saying that it names none, and the last move is refused

#### Scenario: A failed test under words of a pass

- **WHEN** a build record says beside a result that `shop:test` passed, and the signed result says that it failed
- **THEN** the result and the last move are refused, and the answer says that the signed result does not say so

#### Scenario: Another repository's result

- **WHEN** the policy asks for a verdict of `shop:test`, and the only one that the file's build record carries is signed by a listed key for `https://github.com/acme/site`
- **THEN** the result and the last move are refused, each naming both addresses

### Requirement: The answer says where the moves begin

The answer SHALL name the version and index of the proof's first move, and
whether that move is the channel's first.

#### Scenario: A proof of two moves

- **WHEN** a proof holds the channel's second move, to `1.1.0`, and its third
- **THEN** the answer says that the proof starts at the move to `1.1.0`, and not that this is the channel's first

### Requirement: A proof holds the move that the reader last took

The reader SHALL give the move that they last took, by the SHA-256 of its signed
payload, or SHALL say that they take their first. The check SHALL refuse a
proof that does not hold that move, naming it and the moves held, and SHALL take
it at any place of the proof. Where they take their first, the answer SHALL say so.

#### Scenario: The move as given

- **WHEN** the reader gives the move to `1.1.0`, and the proof holds it and the move after it
- **THEN** the answer says that the proof holds the move given

#### Scenario: An old proof after a way back

- **WHEN** a channel moved to `1.0.0`, to `1.1.0` and back to `1.0.0`, the reader gives the third move, and the proof is the one of `1.1.0`
- **THEN** the check is refused naming the third move, though `1.0.0` runs and the proof begins with a move to it

#### Scenario: The same version again

- **WHEN** the reader gives the proof's last move
- **THEN** the proof is judged as any other

#### Scenario: The reader's first

- **WHEN** the reader says that they take their first, and every other check holds
- **THEN** the answer says `your first, compared with no move`, and the exit is 0

### Requirement: A proof of one move that names another counts

The check SHALL take a proof that holds one move alone, though that move names
one before it. It SHALL judge that move as any last one, and SHALL refuse the
proof where the reader last took another.

#### Scenario: A version that is applied again

- **WHEN** a channel moved to `1.0.0` and then to `1.1.0`, an installation that runs `1.1.0` applies it once more, and the reader gives the move that they took at the first apply
- **THEN** the proof holds the move to `1.1.0` alone, and it counts

#### Scenario: A deploy that failed after its move was saved

- **WHEN** the reader saved the proof's last move, their deploy failed, and they check the same proof with that move
- **THEN** it counts as before

### Requirement: No earlier address counts in a proof

The check SHALL refuse a proof with a move that names another address than the
reader gave, naming both, since nothing in the file shows that an earlier address
was the same repository's
(`a-test-result-counts-only-for-a-move-that-names-the-same-address@227fe95574e3`).

#### Scenario: A renamed repository

- **WHEN** the file begins with the first move that names `https://github.com/acme/shop`, that move names one before it, and the reader says that they take their first
- **THEN** the proof counts as any other

#### Scenario: A move of the earlier address

- **WHEN** the first of two moves names `https://github.com/acme/store`, and the last names `https://github.com/acme/shop`
- **THEN** the proof is refused naming both addresses

### Requirement: A reader's policy lists a key by its file

A signer of the policy file of a proof's reader MAY name `public_key`, a file
beside the policy with a P-256 public key in PEM, and `ends`, the time from which
that key counts no more. The check SHALL tell its signatures with no service
asked, and the answer SHALL say of each such signer of a record that nobody was
asked whether its key was disabled
(`what-a-proofs-reader-says-for-itself@862979a190e2`).

#### Scenario: A key of a key service

- **WHEN** the reader's `[signers.acme-versions]` names `public_key = "acme-versions.pem"`, and the key in AWS KMS with that public half signed the build record
- **THEN** the record is told as made by `acme-versions`, and the answer says that nobody was asked whether its key was disabled

#### Scenario: A file that holds no key

- **WHEN** `acme-versions.pem` is not beside the policy, or holds no P-256 public key
- **THEN** the policy file is unreadable, naming the table, the file and why

### Requirement: A reader can take a key's word for a landing

Where a signer of the reader's policy names `vouches_for_landing = true`, a move
or a build record that it signed SHALL count as one of a commit merged into the
governed branch. Every other check SHALL be made as without it. Where the policy
doesn't name it, the landing SHALL be not checked. A key past its end SHALL vouch
for nothing but a build record that counted at the last move
(`a-lapsed-signers-signature-is-made-and-expired@80543c133002`).

#### Scenario: A key's word

- **WHEN** the reader takes the word of `acme-versions`, which signed the build record and the move, and everything else counts
- **THEN** the last move counts, the text says `landed by the word of acme-versions`, `landing` in the JSON is `key`, and the exit is 0

#### Scenario: No word taken

- **WHEN** the same proof is checked by a policy without `vouches_for_landing`
- **THEN** the landing is named as not checked, and the exit is 1

#### Scenario: A workflow

- **WHEN** a run on `main` signed the build record and the move
- **THEN** the text says `landed by its run on main`, and `landing` is `run`

#### Scenario: A way back after a change of the key

- **WHEN** `acme-versions-before`, whose key has ended, signed the build record, and `acme-versions` signed the last move, which names that record, and the reader takes the word of both
- **THEN** the last move counts, by the word of both

#### Scenario: A key that had ended before the move

- **WHEN** `acme-versions-before` ended on 1 December, and the last move, of 22 December, names its build record
- **THEN** the record and the last move are refused

#### Scenario: A build that no move counted

- **WHEN** the last move does not name that record
- **THEN** the record and the last move are refused

### Requirement: The answer names the record that carried the landing

`landing` SHALL be `key`, and `vouched_by` SHALL name the signer, where a key's
word showed the landing of the last move or of a file's build record. A record that
doesn't show this landing, such as a run's at another commit, SHALL NOT change it.

#### Scenario: A run's record of the same bytes

- **WHEN** `acme-versions` signed the build record at the index's commit, and a run on `main` signed one of the same file at another commit
- **THEN** `landing` is `key`, and `vouched_by` names `acme-versions`

### Requirement: Each thing not checked has a fixed word

Each entry of `not_checked` in the JSON SHALL be an object of `why`, the words for a
person, and `kind`, a fixed word: `person`, `bound`, `landing`, `soak`, `check`,
`key_service`, `claim` or `withdrawn`
(`every-tool-prints-an-error-in-one-json-form@964c1dff6018`).

#### Scenario: A person's way back

- **WHEN** `ada`, whose key the reader lists, moved the channel back, and the reader takes the word of the key that signed the build record
- **THEN** the last move is not checked, `person` is the one `kind`, and the exit is 1

#### Scenario: A person's move of a bound channel

- **WHEN** `ada` moved a channel that is bound to another
- **THEN** the list has `bound` and `person`

#### Scenario: A publish after a way back

- **WHEN** a publish moved the channel on after a person's way back, and `--from` names the move before the way back
- **THEN** the last move counts, and the exit is 0

### Requirement: A version that the reader's policy withdraws is not checked

Where the reader's policy withdraws the last move's version, the last move SHALL be
not checked, its `kind` `withdrawn`, with the policy's reason, since no file shows
whether the move came before the withdrawal
(`a-withdrawn-version-stays-published-and-no-channel-moves-to-it@1079a0da1f97`).

#### Scenario: The last move's version is withdrawn

- **WHEN** the reader's policy withdraws `1.1.0`, and the last move took the channel to `1.1.0` with every claim that the policy asks
- **THEN** the last move is not checked, `withdrawn` is the one `kind`, and the exit is 1

### Requirement: A person's move by no listed key is a claim

`person` SHALL say that a key that the policy lists made the last move, and that
only the ledger says whether that key is a person's. `claim` SHALL say that no file
shows who signed the last move, or a claim that the policy asks for, where it names
a person whom the policy lists with no key.

#### Scenario: A move that only names a person

- **WHEN** the last move names a person whom the policy lists with no key, and its signature doesn't read or is by a key that the policy lists nowhere
- **THEN** the last move is not checked, `claim` is the one `kind`, no signer is named, and the exit is 1

### Requirement: The list of what is not checked holds what is asked for alone

`not_checked` SHALL hold only what the policy asks for and what the last move
needs, and SHALL be empty wherever that move counts.

#### Scenario: A claim that nothing asks for

- **WHEN** a test names a person whom the policy lists with no key, the policy doesn't ask for it, and the last move counts
- **THEN** the test is told as not checked, the list is empty, and the exit is 0

#### Scenario: A claim that the policy asks for

- **WHEN** the policy asks for that test
- **THEN** the last move is not checked, `claim` is the one `kind`, and the exit is 1

### Requirement: Only a key for versions alone vouches

The policy file SHALL be unreadable where a signer names `vouches_for_landing`
and is listed by neither `public_key` nor `ssh`, or its `kinds` hold another than
`provenance` and `promotion`, since one key is not trusted for a version and for
its checks. It SHALL be unreadable too where another signer lists the same key, as a
file or as SSH writes it, naming both tables.

#### Scenario: One key for both

- **WHEN** a signer that vouches has the kinds `provenance` and `verdict`
- **THEN** the policy file is unreadable, naming the table and why

#### Scenario: One key under two names

- **WHEN** `[signers.acme-versions]` vouches, and `[signers.acme-checks]`, for results, names the same key
- **THEN** the policy file is unreadable, naming both tables

### Requirement: No member stands twice

The check SHALL refuse a proof where one object gives one member twice, naming the
member: in the file or in an envelope, which then can't be read, or in an index, a
manifest or a payload, that of a carried result among them. It SHALL refuse one of
these that is not read whole for another reason. Two readers would read two records
of it.

#### Scenario: A number that is too large

- **WHEN** an index holds the number `1e999` in a member that nobody knows, and gives another member twice
- **THEN** the proof is refused

#### Scenario: Two versions in one signed move

- **WHEN** a listed key signed a move whose payload gives `to` twice
- **THEN** the proof is refused naming `to`

#### Scenario: Two lists of moves

- **WHEN** the file gives `moves` twice
- **THEN** it cannot be read, its words name `moves`, and the exit is 3

### Requirement: A result by a listing that has ended is refused

The check SHALL refuse a claim by a signer whose listing has ended, unless it counted
at the last move: that move, by a signer whose listing stands, names it, and the
listing ended after the time that the move gives itself
(`a-lapsed-signers-signature-is-made-and-expired@80543c133002`).

#### Scenario: A result by an old key

- **WHEN** `old-queue`, whose line has ended, signed the only pass of `shop:test`, and the last move does not name it
- **THEN** the result and the last move are refused

#### Scenario: A result that counted before its key ended

- **WHEN** `old-queue` ended on 25 December, and the last move, of 22 December, by `host`, whose key stands, names that result
- **THEN** the result counts

#### Scenario: A result whose key ended before the move

- **WHEN** the line of `older-queue` ended on 1 December, and that move names its result
- **THEN** the result and the last move are refused

### Requirement: A record in a proof has one signature

The check SHALL count no move, claim or carried result whose envelope has another
number of signatures than one.

#### Scenario: Two signatures

- **WHEN** the result that a build record carries has the merge queue's signature twice
- **THEN** the result and the last move are refused

### Requirement: A test with no address never counts in a proof

The check SHALL refuse a test that says that its repository has no address, whoever
signed it, since its reader is on another computer than its signer
(`a-result-with-no-address-counts-by-the-computers-own-key-alone@75fa635e071e`).

#### Scenario: A test that says it has none

- **WHEN** the policy asks for a test, and the only one in the proof says that its repository has no address
- **THEN** the test and the last move are refused

### Requirement: The answer gives the last move by what was signed

The answer SHALL give the SHA-256 of the signed payload of the proof's last move,
in the text and as `move` in the JSON, for the reader to give the next time. An
envelope that was written another way, with the same payload, SHALL give the same.

#### Scenario: A space added on the way

- **WHEN** whoever hands on a proof adds a space to its last envelope, outside the payload
- **THEN** the signature counts as before, `move` is the same, and the next proof, which holds the envelope as it was signed, holds that move

#### Scenario: The next proof

- **WHEN** a reader deploys a version and gives the answer's `move` with the proof of the next one
- **THEN** that proof holds it

### Requirement: The moves before the last are told and decide nothing

The answer SHALL name each move before the last with its version and who signed
it, where the policy given tells that. It SHALL say that these moves are not
judged, since the proof holds no index and no claim of their versions. What it
says of their signers SHALL not change the exit.

#### Scenario: A key that has left the policy

- **WHEN** the first move was signed by a key that the policy given no longer lists, and the last move counts
- **THEN** the first move is named with no signer told, and the exit is 0

### Requirement: The moves of a proof are one chain of one channel

The check SHALL be refused where two moves name one predecessor, where a move
after the first names one that the proof lacks, or where a move is of another
channel, repository or component than the reader gave.

#### Scenario: A move left out

- **WHEN** the middle one of three moves is taken out of the proof
- **THEN** the check is refused naming the missing move's digest and the move that names it

#### Scenario: Another channel's move

- **WHEN** the reader gives `stable`, and one move is of `beta`
- **THEN** the check is refused naming both channels

### Requirement: What no file can show is not checked and never counts

Where the policy asks for what the proof can't show, the answer SHALL name each
such thing as not checked, and the last move SHALL not count: a soak, a
required check, what a bound channel held, a landing's results, a key service's
key, and a person's key that the policy file does not hold. A claim whose signer
no file can tell SHALL take nothing from a claim beside it that counts.

#### Scenario: A soak and a bound channel

- **WHEN** the policy asks `stable` for a soak on `staging` and binds it to `beta`, and everything else counts
- **THEN** the answer names both as not checked, and the last move is not counted and not refused

#### Scenario: A refusal beside it

- **WHEN** the policy asks for a soak, and a build record that it asks for is lacking
- **THEN** the last move is refused naming the build record, and the soak is named as not checked

### Requirement: The answer says as of when and by whom

The answer SHALL say `as of` the time that the last move names, and SHALL never
say that the version is the newest. It SHALL name the person who signed the last
move, or say plainly that it has no person's signature.

#### Scenario: A move by the policy

- **WHEN** `ci` signed the last move for a publish
- **THEN** the answer names `ci` and says `no person's signature`

#### Scenario: A person's move

- **WHEN** a person whose key the policy file holds signed the last move
- **THEN** the answer names that person as its signer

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
