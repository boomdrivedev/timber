## MODIFIED Requirements

### Requirement: Attestations are held beside their digest

Every claim a publish makes SHALL be attached to the digest it is about
in the store the artifact is offered to, and kept nowhere apart from
that digest (8, core.27), but for the publish's link, which the
keeper's record of the publish also carries whole
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: Nothing attested elsewhere

- **WHEN** a version is published
- **THEN** every envelope the publish signed is answered by claims-of the digest it names as its subject, and the host's record holds no envelope but the link, byte for byte the one claims-of the index answers

### Requirement: A second publish of a revision ends at the same index

A publish of a revision whose version's name already names an index,
or for a declared component whose bare tag does, as a publish before
version names carried their component left it, SHALL compare each packed
artifact's digest with the one the index names for that ecosystem name.
All the same, it SHALL attach the layout policy and the link where the
index lacks them, make each artifact's name the store lacks at it, write
nothing else, and answer the same index (5, 18, 113, 138, 144, S2).

#### Scenario: The same revision again

- **WHEN** a revision is published twice with projections that pack the same
- **THEN** the second answer names the same index and digests, and the store, the history and the host's record hold after it exactly what they held before it

#### Scenario: A version named before its artifacts were

- **WHEN** the store holds a version's index and its tag but no artifact's name, no layout-policy claim and no link, as a publish before this change left it, and the revision, whose file writes a policy for layouts, is published again
- **THEN** the layout-policy claim and the link are attached to that index, each artifact's name is then made from nothing at it, nothing is put, and the answer names the same index

#### Scenario: A projection that packs differently

- **WHEN** a revision is published twice and the fake projection packs different bytes the second time
- **THEN** the second publish is refused naming the artifact, the digest the index names and the digest packed now, the store records no put and no name, and the version's name still names the first index

## ADDED Requirements

### Requirement: Each publish signs a link to its landing

A publish SHALL sign, for each version it publishes, a link about the
version's index in the identity of the party running it, made for the
landed revision and naming the digest of each verdict the landing
recorded for that revision, every one and not only those naming the
version's builds, or none where it recorded none (11, 78, 144,
`every-publish-signs-a-link-to-its-landing`).

#### Scenario: A landing that recorded two verdicts

- **WHEN** a revision whose landing recorded a passing `test` verdict and a failing `lint` verdict on another build is published as `0.2.0`
- **THEN** `0.2.0`'s index carries one link by the publishing host, naming the revision and both verdicts' envelope digests in the landing's order

#### Scenario: A landing that recorded no verdict

- **WHEN** a revision whose landing recorded no verdict is published
- **THEN** the index carries one link naming the revision and no verdict

### Requirement: The link is attached before the version is named

The link SHALL be attached beside the index after the index is put and
the publisher's layout policy attached, and before any artifact's name
or the version's name is made, so a version the store names carries its
link (8, 138, 144). A link that cannot be signed or attached SHALL stop
the version before its name is made.

#### Scenario: The order of a link

- **WHEN** a version whose revision's file writes a policy for layouts is published
- **THEN** the fake store records the index put, then the layout-policy claim, then the link attached to the index, and only then the first artifact's name

#### Scenario: A signer that cannot sign the link

- **WHEN** the signer signs each provenance and answers the link's signing unreadable with the words `agent locked`
- **THEN** the version is answered unreadable with `agent locked`, its name and every artifact's name resolve to nothing, and the keeper holds no publish of it

### Requirement: A repeat publish signs no second link

A publish of a version whose index carries a link by the publish's
signer, made for the same revision and naming the same verdicts, SHALL
sign none, and SHALL answer and record that link; where the index
carries none of its signer with that body, it SHALL sign one and attach
it (10, 144).

#### Scenario: The same revision again

- **WHEN** a revision is published twice by the same host
- **THEN** the index carries one link, and both answers name it by the same envelope digest

#### Scenario: Another host's repeat

- **WHEN** a revision published by the host `laptop` is published again by the host `main`
- **THEN** the index carries a link by `laptop` and a link by `main`, and the second answer names `main`'s

### Requirement: A publish answers its link

A publish's answer SHALL name, for each version it published, its link:
its kind, its signer, its envelope's digest and the index it is
attached to (19, 57, 144).

#### Scenario: The answer names the link

- **WHEN** a version is published and its answer is read as JSON
- **THEN** it names the link of kind `link`, the publishing host, the envelope digest the fake store holds beside the index, and the index's digest

### Requirement: The keeper's publish carries its link

The publish of each version SHALL be recorded through the keeper with
its link whole, the envelope attached beside the index
(`timbers-records-are-events-of-its-store-for-each-drive`, 61).

#### Scenario: The link recorded

- **WHEN** a version is published
- **THEN** the fake keeper holds one publish of it whose link is byte for byte the link the fake store holds beside the index, and verifies under the publishing host
