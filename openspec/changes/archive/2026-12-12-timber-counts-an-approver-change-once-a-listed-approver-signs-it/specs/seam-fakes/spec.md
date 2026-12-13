## ADDED Requirements

### Requirement: The fake policy answers the digests, members and first policy a test sets

The fake policy SHALL answer, for each revision, the policy's digest, its
roots with their digests and the members that a test sets. For the
digests, it SHALL answer those of no bytes and no root where the test sets
none. It SHALL answer the first policy that a test sets, and none where
the test sets none. It SHALL record each call and let a test script each
answer unreadable.

#### Scenario: Digests set for a revision

- **WHEN** a test sets, for revision B, a policy digest, the root `acme` with its digest and the member `chuck`, and the core asks what a signature at B is over
- **THEN** the fake policy answers them as set, and its calls name the revision

#### Scenario: A first policy set

- **WHEN** a test sets B as the first policy reached from the head, and the core asks for it
- **THEN** the fake policy answers B

### Requirement: The fake keeper keeps signed policies

The fake keeper SHALL keep in memory each signed policy it is given, once
by its envelope's digest, and SHALL answer them in the order recorded. Once
a test makes it unreachable, it SHALL answer them as last read. It SHALL
record each call, and let a test script a signed policy's record refused
or unreadable.

#### Scenario: A signed policy kept

- **WHEN** the core records a signed policy through the fake keeper
- **THEN** the fake keeper's calls name the record with its revision and its envelope's digest, and its signed policies answer it

#### Scenario: Signed policies as last read

- **WHEN** a test makes the fake keeper unreachable after it holds one signed policy
- **THEN** its signed policies answer that one as last read, with the time and the words the test sets
