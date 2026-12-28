# version-proof Specification

## Purpose

What one file holds of the signed records of a version, so that a deploy tool
can check the version by itself, offline, with a list of its own of whom it
trusts.

## ADDED Requirements

### Requirement: The proof is one file in the form that timber's check reads

The proof SHALL be one JSON object with three members and no other: `indexes`,
`claims` and `moves`. Each SHALL have the form that the check of a followed
channel reads (`followed-moves`): `indexes` holds an index's bytes in base64 by
their digest, and `claims` and `moves` each hold a list of envelopes, each
envelope its canonical JSON in base64.

#### Scenario: The proof read by the check's own reader

- **WHEN** the members of a version's proof are given to the check of a followed channel as its records, beside the policy records and files that the check asks for
- **THEN** the check reads every one with the reader it has, finds the index to have its digest, and tells each envelope's signature as it tells that of the same envelope read from the drive

#### Scenario: A proof read back

- **WHEN** a proof is written to its JSON and read back
- **THEN** it holds the same index, the same envelopes in the same order, and writes the same bytes again

### Requirement: The proof holds the version's index as its store holds it

`indexes` SHALL hold the version's index alone, in the exact bytes that the
version's store holds, under the digest that `TIMBER_INDEX` gives.

#### Scenario: The index's digest

- **WHEN** a deploy tool decodes the one entry of `indexes` and computes its SHA-256
- **THEN** the result is the entry's own key and the digest in `TIMBER_INDEX`

#### Scenario: An index with an annotation that timber does not know

- **WHEN** the version's index holds an annotation that timber does not read
- **THEN** the bytes in the proof hold that annotation, and have the index's digest

### Requirement: The proof holds each file's build record

`claims` SHALL hold, for each artifact that the index names, in the index's
order, each provenance of the version's revision that the store holds beside
that artifact. It SHALL hold a provenance whoever signed it, and no claim of
another kind or of another revision.

#### Scenario: Two files

- **WHEN** the index names `worker` and `page`, and a build signed a provenance of each
- **THEN** `claims` holds those two envelopes, each naming its file's digest as its subject

#### Scenario: A provenance of another revision

- **WHEN** the store holds beside `worker` a provenance of the version's revision and one of an older revision
- **THEN** `claims` holds the first alone

#### Scenario: A provenance by a signer that the policy does not name

- **WHEN** the store holds beside `worker` a second provenance of the version's revision, by a signer that the policy names nowhere
- **THEN** `claims` holds both, and the proof says nothing of either signer

### Requirement: The proof holds each move since the version that runs

`moves` SHALL hold each move of the installation's channel after the latest one
to the index that the installation runs, oldest first, up to and including the
move that the apply judged. It SHALL hold no move of another channel, and none
appended after the one that was judged.

#### Scenario: Two moves since

- **WHEN** `production` runs `1.0.0`, and its channel moved from it to `1.1.0` and then to `1.2.0`, which is applied
- **THEN** `moves` holds the move to `1.1.0` and then the one to `1.2.0`

#### Scenario: A version that the channel came back from

- **WHEN** a channel moved to `1.0.0`, `1.1.0`, `1.0.0` and `1.2.0`, and `production` runs `1.0.0`
- **THEN** `moves` holds the move to `1.2.0` alone

#### Scenario: A person's move

- **WHEN** a member moved the channel to `1.2.0` with a passkey
- **THEN** `moves` holds the envelope that the member signed, with that signature, and no word of timber's that they approved

### Requirement: The proof holds every move where no start is known

Where the installation runs nothing, where what it runs cannot be read, or
where no move of the channel is to the index that it runs, `moves` SHALL hold
every move of the channel, oldest first, up to and including the move that the
apply judged.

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
a list of its own, of the keys that it trusts and of what each may deploy, and
that no part of that list comes from the proof.

#### Scenario: A reader with a list of its own

- **WHEN** a deploy tool that trusts one build key and one person's key reads the proof
- **THEN** it finds the envelopes that it checks against those keys, and no member of the proof that names a trusted key
