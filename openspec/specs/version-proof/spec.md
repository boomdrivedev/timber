# version-proof Specification

## Purpose
What one file holds of the signed records of a version, so that a deploy tool
can check the version by itself, offline, with a policy of its own.

## Requirements

### Requirement: The proof is one file that says its own form

The proof SHALL be one JSON object with five members and no other: `format`,
which is `timber-proof/1`, `indexes`, `manifests`, `claims` and `moves`.
`indexes` and `manifests` SHALL hold bytes in base64 by their digest. `claims` and `moves` SHALL
each be a list of envelopes, each envelope its own bytes in base64, as
the check of a followed channel reads them (`followed-moves`).

#### Scenario: A proof read back

- **WHEN** a proof is written to its JSON and read back
- **THEN** it holds the same index, the same manifests and the same envelopes in the same order, and writes the same bytes again

### Requirement: Any DSSE library opens an entry of the proof

An envelope that timber signs SHALL stand in the proof in DSSE's own JSON form:
`payload` in base64, `payloadType`, and `signatures`, each with `sig` in base64
and with `keyid` where its signer's kind has one. `signer` and `material` SHALL
stand beside them in a signature.

#### Scenario: A public library

- **WHEN** a public DSSE library that is not timber's reads the decoded bytes of an entry of the guide's example
- **THEN** it opens the envelope, and gives the payload that timber reads and the bytes that the key signed

### Requirement: An entry of the proof is read as it was written and keeps its bytes

timber's reader SHALL pass over a member of an envelope that it does not know.
An envelope's digest SHALL be the SHA-256 of the bytes that its entry holds,
and neither the proof's writer nor its reader SHALL write an envelope again to
compute one.

#### Scenario: An entry with a member that timber does not know

- **WHEN** one entry of `claims` is an envelope with a member that timber does not know
- **THEN** it is read, and its digest is the SHA-256 of its own entry's bytes

### Requirement: The guide shows an entry of the proof opened

The guide SHALL show one entry opened, and SHALL say that any DSSE or in-toto
library opens an entry and that a reader passes over a member that it does not
know.

#### Scenario: A reader of the guide

- **WHEN** a person reads the guide's part on the proof
- **THEN** it shows one entry's envelope as JSON, and says what opens it and what a reader passes over

### Requirement: The guide lists each rule by which a proof counts

The guide SHALL give one ordered list of all that has to be true for a proof to
count, so that a reader in another language is written from it alone. It SHALL
name for each rule a case that breaks it, or how a right case is made to.
timber's own tests SHALL hold a reader of the guide's rules alone to each case
that keys signed.

#### Scenario: Each case breaks one rule

- **WHEN** a reader that follows the guide's list, with nothing of timber's own check, reads a case that is wrong
- **THEN** it refuses it for the rule that names the case, and it refuses no case that is right

### Requirement: A form that a reader does not know is refused

timber's reader of a proof SHALL refuse a `format` or a member at the top that
it does not know, naming it. A form with another member SHALL have a greater
number. A claim of a kind that the reader does not know SHALL refuse nothing, so
a record that has to stop a reader SHALL come with a new `format`, and never as a
new kind of claim alone.

#### Scenario: A later form

- **WHEN** a file's `format` is `timber-proof/2`
- **THEN** it is refused naming `timber-proof/2` and the form that this timber reads

#### Scenario: Another member

- **WHEN** a file of the form `timber-proof/1` has a member `trusted`
- **THEN** it is refused naming `trusted`

#### Scenario: A claim of an unknown kind

- **WHEN** one envelope of `claims` holds a statement of a type that timber does not know
- **THEN** the file is read, and the other claims are told as they are without it

### Requirement: The proof holds the version's index as its store holds it

`indexes` SHALL hold the version's index alone, in the exact bytes that the
version's store holds, under the digest that `TIMBER_INDEX` gives.

#### Scenario: The index's digest

- **WHEN** a deploy tool decodes the one entry of `indexes` and computes its SHA-256
- **THEN** the result is the entry's own key and the digest in `TIMBER_INDEX`

#### Scenario: An index with an annotation that timber does not know

- **WHEN** the version's index holds an annotation that timber does not read
- **THEN** the bytes in the proof hold that annotation, and have the index's digest

### Requirement: The proof holds the manifest of each artifact

`manifests` SHALL hold the manifest of each artifact that the index names, and
no other, in the exact bytes that the version's store holds, under the digest
that the index gives. The one layer of a file's manifest is the SHA-256 of the
file's own bytes, so a signed record that names the index names each file.

#### Scenario: From a file to the index

- **WHEN** a deploy tool computes the SHA-256 of `worker` in the folder that `TIMBER_FILES` names
- **THEN** it is the digest of the one layer of a manifest in `manifests`, and that manifest's own SHA-256 is the digest that the index gives `worker`

### Requirement: The proof holds every claim of the version

`claims` SHALL hold every claim that the store holds beside the index, and then
every one beside each artifact that the index names, in the index's order, each
once. It SHALL hold them whoever signed them and whatever the policy asks for.

#### Scenario: Build records and results

- **WHEN** a build signed a provenance and a verdict of `worker` and of `page`, and a link of the index
- **THEN** `claims` holds the link, the two claims of `worker` and the two of `page`

#### Scenario: A claim that no policy asks for

- **WHEN** the store holds beside `worker` a claim by a signer that the policy names nowhere
- **THEN** `claims` holds it, and the proof says nothing of its signer

### Requirement: The moves begin with the first one to the version that runs

`moves` SHALL hold the first move of the installation's channel to the index
that the installation runs, and then each one after it, oldest first, up to and
including the move that the apply judged. It SHALL hold no move of another
channel, and none appended after the one that was judged. So it holds the move
that a deploy tool last took, whichever of the moves to that version that was.

#### Scenario: Two moves since

- **WHEN** `production` runs `1.0.0`, and its channel moved from it to `1.1.0` and then to `1.2.0`, which is applied
- **THEN** `moves` holds the move to `1.0.0`, the one to `1.1.0` and the one to `1.2.0`

#### Scenario: A version that the channel came back to

- **WHEN** a channel moved to `1.0.0`, `1.1.0`, `1.0.0` and `1.2.0`, and `production` runs `1.0.0`
- **THEN** `moves` holds the four moves

#### Scenario: A person's move

- **WHEN** a member moved the channel to `1.2.0` with a passkey
- **THEN** `moves` holds the envelope that the member signed, with that signature, and no word of timber's that they approved

### Requirement: The moves go back to the one that the deploy tool names

Where the installation's target names the move that the deploy tool last took, and
that one is before the first move to the index that runs, `moves` SHALL begin with
it. Where the channel's chain lacks the move named, or the target cannot say which
it is, `moves` SHALL hold every move. What is named SHALL cut no move off.

#### Scenario: A tool that stopped before it saved

- **WHEN** the tool took `1.1.0`, deployed `1.2.0` and stopped before it saved that move, and the channel moves to `1.3.0`
- **THEN** `moves` holds the moves to `1.1.0`, `1.2.0` and `1.3.0`

### Requirement: The moves begin anew under a new address

`moves` SHALL hold no move before the first one of those at its end that name the
address of the last one. Nothing that runs, or that the deploy tool names, SHALL
lengthen it past that move, since a reader can't tell that an earlier address was
the same repository's.

#### Scenario: A rename between two moves

- **WHEN** `beta` moved to `1.0.0` in `acme/store`, the repository was renamed `acme/shop`, `beta` moved to `1.1.0`, and `site/production` runs `1.0.0`
- **THEN** `moves` holds the move to `1.1.0` alone

### Requirement: The guide says when a tool saves the move

The guide SHALL say that a tool saves the move after the check and before the
deploy, what a tool that saves later gives the adapter's `read`, and when a memory
that was lost may be treated as a first.

#### Scenario: A crash at any step

- **WHEN** a tool that follows the guide's order stops after any step
- **THEN** the next proof holds the move that it remembers

### Requirement: The proof holds every move where no start is known

Where the installation runs nothing, where what it runs cannot be read, or
where no move of the channel is to the index that it runs, `moves` SHALL hold
every move of the channel from its first, oldest first, up to and including the
move that the apply judged.

#### Scenario: A first deploy

- **WHEN** nothing runs on `production`, and its channel moved to `1.0.0`, `1.1.0` and `1.2.0`
- **THEN** `moves` holds the three moves

#### Scenario: An adapter that reads nothing

- **WHEN** the adapter's definition names no `read`, and the channel moved three times
- **THEN** `moves` holds the three moves

#### Scenario: A version from another channel

- **WHEN** `production` runs an index that its channel was never moved to
- **THEN** `moves` holds every move of its channel

### Requirement: Each record in the proof stands as its signer made it

timber SHALL put each envelope in the proof as the store or the drive holds it,
with its payload and every signature unaltered, and SHALL sign neither the
proof nor anything for it
(`a-carried-act-counts-only-by-its-makers-own-signature@3ae4a3155196`,
`timber-signs-only-what-its-own-party-observed@291a3616c2e9`).

#### Scenario: An envelope's digest

- **WHEN** an apply hands over a proof
- **THEN** each envelope in it has the digest of the one that the store or the drive holds, and no envelope in it is one that this apply signed

### Requirement: The proof never says whom to trust

The proof SHALL hold no signer list, no policy, no trusted root and no answer
of timber's check. The guide SHALL say that a deploy tool reads the proof with
a policy of its own, and that no part of that policy comes from the proof.

#### Scenario: A reader with a list of its own

- **WHEN** a deploy tool that trusts one build key and one person's key reads the proof
- **THEN** it finds the envelopes that it checks against those keys, and no member of the proof that names a trusted key
