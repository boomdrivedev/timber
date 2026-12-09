## ADDED Requirements

### Requirement: A publish's link is a kind of claim

The claim kinds SHALL include `link`: a claim about a version's index,
made for the landed revision and naming no build identity, whose body
names the digest of each signed verdict the landing recorded for that
revision, in the order the landing answers them, and none where it
recorded none (7, 78, 144). It SHALL be written under its own predicate
type as every other kind is.

#### Scenario: A link written and read back

- **WHEN** a link about an index, made for revision `4f2a9c1` and naming the digests of two verdicts, is signed and read back from its envelope
- **THEN** it is a claim of the kind `link` about that index, naming `4f2a9c1`, no build identity and both digests in the order given

#### Scenario: A link of a landing that recorded no verdict

- **WHEN** a link is made for a revision whose landing recorded no verdict, and read back
- **THEN** it names the revision and no verdict

### Requirement: A signer may claim a link, and a policy may require one

The policy SHALL let a signer be listed for `link`, beside the other
kinds (116). A claim the policy requires of kind `link` SHALL be asked
of every artifact, and a link on the version's index SHALL satisfy it
(7).

#### Scenario: A link requirement written and read back

- **WHEN** a requirement of a link by the signers `main` is written in its machine-readable form and read back
- **THEN** it is the same value, of kind `link`, asked of every artifact

#### Scenario: A link on the index

- **WHEN** a version's index carries a link by `main`, and a channel's policy requires a link by `main`
- **THEN** the requirement is satisfied for every artifact the index names

### Requirement: The keeper records a publish with its link whole

The keeper SHALL record a publish with its link, the link's envelope as
signed, and SHALL answer it back byte for byte, its digest the digest of
the envelope as recorded; a publish recorded with no link SHALL be
answered with none. A record of a publish whose link reads under
another digest than the one held SHALL be unreadable naming both, never
answered (`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: A publish recorded with its link

- **WHEN** a publish of `0.2.0` of `lib` is recorded with its link, and the publishes are asked
- **THEN** the keeper answers that publish with its link, byte for byte the envelope recorded

#### Scenario: A publish recorded with no link

- **WHEN** a publish of `0.1.0` of `lib` is recorded with no link, and the publishes are asked
- **THEN** the keeper answers that publish with no link

#### Scenario: A publish recorded twice, the second with another link

- **WHEN** a publish of `0.2.0` of `lib` is recorded with one link, and then with another
- **THEN** both answer held, and the keeper answers one publish of `0.2.0`, with the first link
