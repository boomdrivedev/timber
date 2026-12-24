# Spec Delta

## ADDED Requirements

### Requirement: A revision is in force while it is its branch's head

The core SHALL read the policy of a revision that a command is asked for as
the one in force where the revision is its branch's head in the host's
history, and where that head cannot be read. It SHALL read it as an older
revision's otherwise.

#### Scenario: A publish of the head

- **WHEN** a publish is asked for the branch's head, whose policy holds an unknown key
- **THEN** it is unreadable naming the key, and nothing is claimed or packed

#### Scenario: A publish of an older revision

- **WHEN** a publish is asked for a landed revision below the head, whose policy holds an unknown key
- **THEN** the version is published, and the answer names the key

### Requirement: What rests on an earlier policy reads it as an older revision's

The core SHALL read as an older revision's: the policy at a published
version's own revision, for verifying it and for its notes, and the
policies that a channel's counted approvers come from, below the branch's
head. A move, an apply and a status SHALL read the head's as the one in
force.

#### Scenario: Verifying an old version

- **WHEN** a version is verified whose revision's policy holds an unknown key, and the head's policy holds none
- **THEN** the version is verified under its own revision's policy, and the answer names the key

#### Scenario: A counted policy with an unknown key

- **WHEN** a channel's counted policy is an earlier revision that holds an unknown key, and the head's policy holds none
- **THEN** the counted approvers are those that revision names, as before the head changed

#### Scenario: A move under a head with an unknown key

- **WHEN** a promotion is asked, and the head's policy holds an unknown key
- **THEN** it is refused as unreadable naming the key, and no channel moves

### Requirement: An answer names each key that it left out

An answer that rests on an older revision's policy SHALL carry
`unknown_keys`, each key once for a revision, with `revision`, `table`,
`key`, and `instead` where one is close. The text SHALL say the same, a
line for each. Where nothing was left out, the field SHALL be absent and
the text unchanged. An answer that the server gives in a package manager's
own form is outside this requirement.

#### Scenario: The JSON of a publish

- **WHEN** a publish of an older revision leaves out `aprovers` of `[channels.stable]`
- **THEN** its JSON holds `unknown_keys` with that revision, `[channels.stable]`, `aprovers` and `approvers`

#### Scenario: The policy's move of a channel

- **WHEN** the policy's move of a channel counts a person's move, attached in the store, under an earlier policy that holds an unknown key
- **THEN** its answer names the key, where the channel moved and where it was there already

#### Scenario: A package manager's own form

- **WHEN** the server renders a layout for a package manager under an older revision's policy that holds an unknown key
- **THEN** the package manager gets the layout in its own form, which names no key

#### Scenario: Nothing left out

- **WHEN** no policy that an answer rests on holds an unknown key
- **THEN** its JSON holds no `unknown_keys`
