# proof-verification Specification

## Purpose
The check of a version's proof with the reader's own policy and nothing else:
what it counts, what it refuses, and what it says that no file can show.

## Requirements

### Requirement: A proof is checked with what the reader gives alone

The check SHALL take the proof and the reader's own anchors: a policy file, the
channel, the repository's address, the component, the governed branch and the
moment. It SHALL read each root file that the policy names from the policy
file's own folder, and nothing else: no store, checkout, bindings file or
service (`a-bundle-is-verified-under-a-given-root-with-no-service@e2b1e1c9e6aa`).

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

### Requirement: Each claim of the version is told

The answer SHALL name each claim of the proof whose kind it knows, with the
file or index that it is about, its kind and its signer, and whether it counts,
is refused or is not checked. A claim that is refused and that the policy does
not ask for SHALL not refuse the move.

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

The reader MAY give the digest of the move that they last took, as a move's
`predecessor` names one. The check SHALL refuse a proof that does not hold that
move, naming it and the moves held, and SHALL take it at any place of the
proof. Where the reader gives none, the answer SHALL say so.

#### Scenario: The move as given

- **WHEN** the reader gives the move to `1.1.0`, and the proof holds it and the move after it
- **THEN** the answer says that the proof holds the move given

#### Scenario: An old proof after a way back

- **WHEN** a channel moved to `1.0.0`, to `1.1.0` and back to `1.0.0`, the reader gives the third move, and the proof is the one of `1.1.0`
- **THEN** the check is refused naming the third move, though `1.0.0` runs and the proof begins with a move to it

#### Scenario: The same version again

- **WHEN** the reader gives the proof's last move
- **THEN** the proof is judged as any other

#### Scenario: No move given

- **WHEN** the reader gives none, and every other check holds
- **THEN** the answer says `last move taken not given`, and the exit is 0

### Requirement: The answer gives the last move's digest

The answer SHALL give the digest of the proof's last move, in the text and as
`move` in the JSON, for the reader to give the next time.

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
key, and a person's key that the policy file does not hold.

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
