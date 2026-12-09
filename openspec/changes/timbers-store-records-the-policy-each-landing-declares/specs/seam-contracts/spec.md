## ADDED Requirements

### Requirement: The keeper records the policy a landing declares

The keeper SHALL record a policy it is given, answering it held: the
branch and the landed revision that declare it, each environment with
its component, the channel it follows and what runs its apply or none,
and each channel in force with its component, the channel it is bound
to or none and the environments it comes after, in the order the policy
answers them (65, 131, 136). Where the store cannot take it, the record
SHALL be unreadable with the store's words.

#### Scenario: A policy recorded and read back

- **WHEN** a policy of revision `4f2a9c1` on `main` declaring `srv` of `lib`, following `beta` and applied by `{ kind = "timber/apply" }`, and the channel `beta` of `lib` bound to none, is recorded, and the policies are asked
- **THEN** the record answers held, and the keeper answers that policy as it was given

#### Scenario: A record the store cannot take

- **WHEN** the store answers a policy's record unreadable with the words `disk full`
- **THEN** the record is unreadable with `disk full`, and the keeper holds no policy

### Requirement: A policy is held once where the newest declares the same

The keeper SHALL write a policy only where the repository's newest
policy it holds declares other environments or channels, holding none
counting as a policy that declares neither; otherwise it SHALL answer it
held and write nothing. It SHALL compare only while it reads its store
from the source, and write the policy whatever it holds otherwise
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: One policy declared by two landings

- **WHEN** one policy is recorded for revision `4f2a9c1` and then for revision `7b0e3d9`
- **THEN** both answer held, and the keeper answers one policy, naming `4f2a9c1`

#### Scenario: A policy back as it was

- **WHEN** a policy A is recorded, then a policy B that declares another environment, then A again
- **THEN** the keeper answers three policies, A, B and A, in that order

#### Scenario: A first policy that declares nothing

- **WHEN** the keeper holds no policy and a policy declaring no environment and no channel is recorded
- **THEN** it answers held, and the policies are absent

#### Scenario: A policy recorded as last read

- **WHEN** a policy is recorded and read back, the keeper's source then cannot be reached, and the same policy is recorded again
- **THEN** the record answers held, and the keeper holds the policy twice

### Requirement: The keeper answers the policies it holds

The keeper SHALL answer every policy it holds of the repository, under
the root it is bound for, in the order recorded, each as recorded;
absent where it holds none, and unreadable naming a record that cannot
be read, never absent. Where it never read its store from the source and
cannot reach it, the policies SHALL be unreadable with the source's
words.

#### Scenario: Two repositories in one keeper's store

- **WHEN** `acme/app` and `acme/site` each record a policy in one drive's store, and `acme/app`'s keeper is asked its policies
- **THEN** it answers `acme/app`'s policy alone

#### Scenario: A keeper never read from its source

- **WHEN** the keeper never read its store from the source, and the source cannot be reached
- **THEN** its policies answer unreadable with the source's words
