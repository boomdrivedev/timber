# Spec Delta

## ADDED Requirements

### Requirement: A signed result is a tag of cache/runs

The registry SHALL hold a signed result as the tag `sha256-` and the 64
hex digits of its bytes' digest, in the repository `cache/runs` under the
repository's own, whatever build profile is bound, with a cache manifest
that names its push moment and the bytes.
That repository SHALL hold no attestation, whose tag has the same shape.

#### Scenario: A result pushed

- **WHEN** a store bound for a push for the repository `acme/site` names a signed result
- **THEN** `<root>/acme/site/cache/runs` holds the tag, its cache manifest and the bytes, and the repository's own is asked nothing

#### Scenario: A result read by a publish

- **WHEN** a store bound for a publish resolves the result's name and reads the digest it answers
- **THEN** it answers the result's bytes

#### Scenario: A result pushed again

- **WHEN** a result that the registry holds is named again where it is
- **THEN** the tag is at a new cache manifest that names the same bytes and the new moment

### Requirement: No build profile is named runs

A store SHALL be bound for no build profile named `runs`, whose cache
repository would be the signed results'.

#### Scenario: A build profile of that name

- **WHEN** a registry is bound for a build profile named `runs`
- **THEN** the binding is refused naming it, and the registry is asked nothing
