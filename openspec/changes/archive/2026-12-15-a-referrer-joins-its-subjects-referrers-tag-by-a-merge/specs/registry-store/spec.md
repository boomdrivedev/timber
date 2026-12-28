## MODIFIED Requirements

### Requirement: The referrers tag where the registry has no referrers API

Where a registry answers no referrers API, attach SHALL record the
referrer in the referrers tag the OCI distribution specification
defines for the subject, by a merge that keeps every entry the read
found and adds the referrer once, and claims-of SHALL read that tag
(C.1). The tag is a list, not a name: a read back that lacks the entry
SHALL be merged again from a fresh read, for up to the profile's bound,
and reported once the bound has passed.

#### Scenario: Attestations on a registry with no referrers API

- **WHEN** two attestations are attached to one artifact in the reference distribution
- **THEN** the subject's referrers tag lists both, and claims-of answers both envelopes byte for byte

#### Scenario: An entry another writer removed

- **WHEN** another writer, which read the referrers tag before attach put it, puts the tag with its own entry added between attach's put and its read back, so the tag no longer lists the attestation just pushed
- **THEN** attach reads the tag again, keeps the other writer's entry, adds the attestation and puts the tag once more, and the tag lists both entries

#### Scenario: An entry put over until the bound passes

- **WHEN** every read back of the referrers tag after attach's put lacks the attestation just pushed, until the profile's bound of 30 seconds has passed
- **THEN** attach is answered unreadable naming the referrers tag and the attestation, and puts no merge once the bound has passed
