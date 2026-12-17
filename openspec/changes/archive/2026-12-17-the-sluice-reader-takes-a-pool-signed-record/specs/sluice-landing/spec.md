## ADDED Requirements

### Requirement: A run record is read in either of sluice's forms

The landing SHALL read a run record in either form sluice writes: a
host's bare DSSE envelope, and a pool's Sigstore bundle of
`application/vnd.dev.sigstore.bundle.v0.3+json`, whose `dsseEnvelope`
holds the statement and its one signature. Both forms of one statement
SHALL read to the same run and envelope
(`a-run-record-is-an-in-toto-statement-in-a-dsse-envelope@bdfb16bfbf00`).

#### Scenario: Both forms of one statement

- **WHEN** a pool's bundle, and a bare envelope that holds the bundle's own `dsseEnvelope`, are read
- **THEN** both read to the same run and the same envelope, but for the bundle that the pool's signature carries

### Requirement: A bundle sluice does not write is unreadable

A bundle of another media type, a bundle with no DSSE envelope, and a
bundle whose envelope holds other than one signature SHALL each be
unreadable, naming the remote, the signer's ref and the record's path,
and saying what the bundle lacks
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A bundle of another media type

- **WHEN** a record is a bundle of `application/vnd.dev.sigstore.bundle.v0.2+json`
- **THEN** it is unreadable, naming the remote, the signer's ref and the record's path, and saying that the bundle is of v0.2 and not of v0.3

#### Scenario: A bundle without its envelope

- **WHEN** a record is a bundle that holds a `messageSignature` and no `dsseEnvelope`
- **THEN** it is unreadable, naming the record, and saying that the bundle holds no DSSE envelope

#### Scenario: A bundle of two signatures

- **WHEN** a record is a bundle whose envelope holds two signatures
- **THEN** it is unreadable, naming the record, and saying that the envelope holds 2 signatures and not one

## MODIFIED Requirements

### Requirement: Every envelope is carried whole

Each verdict SHALL carry the record it was found in whole, as sluice
wrote it: a host's envelope, its payload type, payload and every
signature with its key id; a pool's bundle, every byte, its verification
material among them, never its envelope alone. Each verdict SHALL say
where it was found: the remote, the signer's ref and the record's path
(12, C.5, core.8). The landing SHALL verify no signature and sign
nothing.

#### Scenario: The envelope as sluice wrote it

- **WHEN** a verdict's envelope from a host's record is written back in DSSE's own form
- **THEN** it holds the same payload type, payload, key ids and signatures as the record sluice wrote

#### Scenario: A pool's bundle kept whole

- **WHEN** a verdict's envelope from a pool's record is written back as sluice wrote it
- **THEN** its bytes are the bundle's, byte for byte, the verification material and the newline after the JSON among them
