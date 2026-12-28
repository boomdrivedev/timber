# Spec Delta

## ADDED Requirements

### Requirement: A copy keeps the names a version was pushed under

Copying a version SHALL hold its index and each artifact in the target in
the bytes the source holds, under either set of timber's names. A
manifest that no set of names writes in the source's digest SHALL be
refused naming both digests, and SHALL NOT be written
(`bytes-are-written-only-under-their-own-digest`).

#### Scenario: A version of each set copied into a registry

- **WHEN** a version held in a layout, with an attestation on its index, is copied into an empty registry, once for each set of names
- **THEN** the registry holds the index and each artifact under the layout's digests, and claims-of answers the attestation byte for byte

#### Scenario: A manifest of neither form

- **WHEN** a layout holds an index whose bytes carry one annotation more than timber reads, and its version is copied
- **THEN** the copy is refused naming the source's digest and the digest that timber would write, and the target holds no index
