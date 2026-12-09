## ADDED Requirements

### Requirement: The publish group holds the publish's link

The publish group SHALL hold publish, over the fakes and below its
marker, citing 7, 11, 78 and 144, to signing one link about each
version's index in the publishing host's identity, naming the landed
revision and each verdict's digest, attached before any name is made,
recorded whole with the version's publish, and signed once for one
signer's repeat.

#### Scenario: A version's link

- **WHEN** a world's landing records two verdicts for the landed revision, and it is published as `0.2.0`
- **THEN** `0.2.0`'s index carries one link by the publishing host, naming the revision and both verdicts' digests, attached before the first artifact's name; the fake keeper's publish of `0.2.0` holds that link byte for byte; and the answer names it

#### Scenario: A landing with no verdict

- **WHEN** a world whose landing records no verdict is published
- **THEN** the index carries one link naming the revision and no verdict

#### Scenario: The same revision again

- **WHEN** a revision is published twice by one host
- **THEN** the fake signer signs no link for the second, the index carries one link, and both answers name it

### Requirement: The keeper's group holds each publish's link

The keeper's group SHALL hold a keeper, citing 60, 61 and 63, to
answering a publish recorded with its link with that link byte for byte,
and one recorded with none with none, and to holding a publish once by
its component and version whatever link a later record of it carries.

#### Scenario: A publish's link read back

- **WHEN** a publish of `0.2.0` of `lib` with its link and a publish of `0.1.0` of `lib` with none are recorded, and the publishes are asked
- **THEN** `0.2.0` is answered with its link byte for byte, and `0.1.0` with none

#### Scenario: A publish recorded again with another link

- **WHEN** a publish of `0.2.0` of `lib` is recorded with one link and then with another
- **THEN** both answer held, and one publish of `0.2.0` is answered, with the first link

### Requirement: The record's group rebuilds each link

The record's group SHALL hold a rebuild, citing 63 and 144, to recording
each publish with the first link the store holds beside its index made
for the tag's revision, none where it holds none, and to answering held
a publish the keeper holds with no link.

#### Scenario: A link rebuilt

- **WHEN** a version is published, the keeper's record is deleted, and the record is rebuilt
- **THEN** the keeper holds the version's publish with its link byte for byte as before the deletion

#### Scenario: A publish held with no link

- **WHEN** the keeper holds a version's publish with no link, its index carries one, and the record is rebuilt
- **THEN** the publish is answered held, and the keeper's publish still holds no link

### Requirement: 144 leaves the register

144 SHALL be cited by the publish group's link scenarios and SHALL NOT
be in the register. 141 SHALL stay in the register, pending on
`every-claim-takes-the-catalogued-kind-that-carries-it`, its reason
naming the publish's link, in-toto's Link, among the kinds that move to
their catalogued types.

#### Scenario: The coverage check after this change

- **WHEN** `moon run conformance:coverage` runs
- **THEN** 144 is cited by the publish group and pending in no entry, 141 is cited by no scenario and pending naming the link among its kinds, and the check passes
