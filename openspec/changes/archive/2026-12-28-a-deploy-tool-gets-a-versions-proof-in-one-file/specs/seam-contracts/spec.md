# seam-contracts Delta

## ADDED Requirements

### Requirement: The store answers the bytes that it holds under a digest

bytes-of SHALL answer the exact bytes that the store holds under a digest, of a
manifest as of a blob, and absent where it holds none. Bytes that do not have
that digest SHALL be refused naming both digests
(`bytes-are-written-only-under-their-own-digest@8a7268fddf53`).

#### Scenario: An index's bytes

- **WHEN** an index is put with put-artifact, and bytes-of is asked for the digest that it answered
- **THEN** the bytes answered have that digest

#### Scenario: An index that timber would write in another form

- **WHEN** a store holds an index with an annotation that timber does not write
- **THEN** bytes-of answers the bytes with that annotation, and they have the digest asked

#### Scenario: A digest that is not held

- **WHEN** bytes-of is asked for a digest that was never put
- **THEN** the answer is absent, neither refused nor unreadable
