# Spec Delta

## ADDED Requirements

### Requirement: A publish reads whether its store moved

After its root and before the policy is read or any component derived,
a publish SHALL read the store that the drive's newest publish record
names. Where the drive store holds no publish, or that store's name is
the one the publish binds, it SHALL carry nothing and say nothing of a
move. Any other answer of the drive store SHALL be the publish's answer
(61, `a-change-of-registry-takes-effect-at-the-next-publish`).

#### Scenario: A first publish

- **WHEN** the drive store holds no publish of the drive, and a landed revision is published
- **THEN** nothing is carried, and the answer says nothing of a move

#### Scenario: The same store

- **WHEN** the newest publish record names the store `first`, and the publish binds `first`
- **THEN** no store but `first` is opened, and the answer says nothing of a move

### Requirement: A publish after a move carries each entry a branch's newest landing names

Where the newest record names another store than the one bound, the
publish SHALL put into the bound store each cache entry whose build
identity a passing verdict of a branch's newest landing names, read from
the store the record names, before any component is derived (52, 135,
`each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store`).
Each entry SHALL be its bytes, then its name made from nothing.

#### Scenario: A move from one registry to another

- **WHEN** the newest record names `first`, the publish binds `second`, and passing verdicts of the newest landings of `main` and `bolt/x` name entries that `first` holds and `second` does not
- **THEN** `second` holds each of those entries at `first`'s digest before any tag is claimed, and the version is offered from them

#### Scenario: A bolt's entries carried at main's publish

- **WHEN** the first publish after a move is of `main`, and a passing verdict of `bolt/x`'s newest landing names an entry only `first` holds
- **THEN** `second` holds that entry, and `bolt/x`'s later landing on `main` publishes from it

#### Scenario: Nothing named

- **WHEN** the newest record names `first`, the publish binds `second`, and the landing records no verdicts
- **THEN** `first` is not opened, and the answer names the move with no entry

### Requirement: A carry reads the store left only for an entry the bound store lacks

A carry SHALL resolve each named entry in the bound store first, and
SHALL open and read the store left only for an entry the bound store
lacks. An entry the bound store holds, or whose name it holds at any
digest when the carry makes it, SHALL be answered held already, unmoved
(70, core.6). An entry the store left lacks SHALL be answered not held,
and the carry SHALL go on.

#### Scenario: A carry again

- **WHEN** a publish carries every named entry, and a later publish reads the same move
- **THEN** each entry is answered held already, and the store left is not opened

#### Scenario: An entry the store left lacks

- **WHEN** a named entry is in neither store
- **THEN** it is answered not held, the carry goes on, and a version whose output it is refuses naming the output and its build identity

### Requirement: A carry that cannot finish ends the publish

Any answer of either store in a carry but held, absent or a name made,
the opening of the store left among them, SHALL be the publish's answer
before any tag is claimed. A refusal SHALL be recorded as each refusal
of a publish is, and an answer absent or unreadable SHALL record none.
No publish SHALL be recorded, so the newest record still names the
store left and the next publish carries again (58, 59).

#### Scenario: A store left that cannot be read

- **WHEN** the store the newest record names answers unreadable, and a named entry is not in the bound store
- **THEN** the publish answers unreadable in that store's words, no tag is claimed, the drive store records no publish and no refusal, and its newest publish still names the store left

#### Scenario: A carry the bound store refuses

- **WHEN** the bound store refuses the bytes of a named entry that the store left holds
- **THEN** the publish is refused in the bound store's words, no tag is claimed, the drive store records the refusal, and its newest publish still names the store left

#### Scenario: The publish after a refused carry

- **WHEN** a carry is refused after it carried one of two entries, the store left then answers, and the next publish runs
- **THEN** the first entry is answered held already, the second carried, and the version published

### Requirement: A publish answers the cache entries it carried

A publish's answer SHALL name the store left and the store bound, and
each named entry's build identity, carried, held already or not held,
with the digest of each held, and SHALL say nothing of a move where it
carried nothing (57).

#### Scenario: A carry in the answer

- **WHEN** a publish carries one entry and finds another held already
- **THEN** its answer names `first` and `second`, the first entry carried at its digest, and the second held already at its digest
