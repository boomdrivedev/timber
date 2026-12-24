# landed-policy Specification

## Purpose
What timber reads of a repository at a revision its branch has landed:
the authors' components and version rule from the policy file at that
revision, and the policy for an audience, never from a checkout.

## Requirements

### Requirement: Nothing is read at a revision the branch has not landed

The core SHALL ask the landing seam whether the branch has landed the
revision before it reads anything of the repository at that revision.
When the branch has not landed it, the answer SHALL be a refusal naming
the branch and the revision, and nothing else SHALL be read (14, 65, 77).

#### Scenario: A revision the branch has not landed

- **WHEN** the core is asked to read the policy at a revision the landing seam says the branch has not landed
- **THEN** the answer is refused, naming the branch and the revision, and no file, commit, tag or policy is read

#### Scenario: The landing seam cannot be read

- **WHEN** the landing seam answers unreadable for a branch and revision
- **THEN** the answer is that same unreadable answer, carrying the landing's own words, and never a refusal or an absence

### Requirement: The policy file is read at the landed revision, never from a checkout

The policy file SHALL be read from the repository's history at the
landed revision and never from a working tree, so the file a checkout
holds, edited or not, changes nothing (65, C.10, core.22). One answer
alone SHALL be read from a working tree: what the policy declares for
timber's workflow (`the-policy-is-read-from-a-landed-revision`). `timber
check` reads a checkout's beside it, and what it reads governs nothing.

#### Scenario: A checkout's edit is not read

- **WHEN** a checkout's working tree holds a policy file that differs from the one at the landed revision
- **THEN** the components and rule read are those of the file at the landed revision

#### Scenario: A file committed after the revision is not read

- **WHEN** the branch holds a later commit that changes the policy file
- **THEN** the components and rule read at the earlier landed revision are those of the file at that revision

### Requirement: The authors declare components

Each component the policy file declares SHALL carry its name, its
outputs, the paths whose changes version it and the prefix its tags
carry (123). A file that gives two components one name or one prefix
SHALL be refused naming both components.

#### Scenario: Two components declared

- **WHEN** the policy file at the landed revision declares two components with their outputs, paths and prefixes
- **THEN** both are read, each with its own outputs, paths and prefix

#### Scenario: Two components with one prefix

- **WHEN** the policy file declares two components that carry the same tag prefix
- **THEN** the answer is refused, naming both components and the prefix

### Requirement: A repository that declares no component is one component

When the repository holds no policy file at the landed revision, or its
file declares no component, the repository SHALL be one component whose
paths are the whole repository and whose prefix is the rule's default
(123).

#### Scenario: No policy file

- **WHEN** the landed revision holds no policy file
- **THEN** the repository is one component over every path, with the default prefix and the default rule

#### Scenario: A file with no component

- **WHEN** the policy file at the landed revision sets the version rule and declares no component
- **THEN** the repository is one component over every path, under that rule

### Requirement: A policy file that cannot be read is unreadable

A policy file at the landed revision that cannot be parsed SHALL be
answered unreadable, naming the file and the revision and carrying the
parser's own words, and never treated as absent or as one component
(58, 59, core.19).

#### Scenario: A malformed file

- **WHEN** the policy file at the landed revision is not well formed
- **THEN** the answer is unreadable, naming the file and the revision, with the parser's words verbatim

### Requirement: The policy for an audience is asked only at a landed revision

The core SHALL ask the policy seam for an audience's requirements only
for a revision the landing seam has said is landed, and SHALL answer
what the policy seam answers (65, 82, 83).

#### Scenario: The policy asked after the landing

- **WHEN** the core is asked the acceptance policy at a revision the branch has landed
- **THEN** the landing seam is asked first, the policy seam is asked for acceptance at that revision, and its answer is returned as given

#### Scenario: The policy not asked before the landing

- **WHEN** the core is asked a policy at a revision the branch has not landed
- **THEN** the policy seam is never asked

### Requirement: The core takes the declarations from the policy seam

The core SHALL take a repository's components, outputs, build tasks,
version rule and projections from the policy seam's declarations at a
landed revision, SHALL ask for them only at a revision the landing seam
has said is landed, and SHALL read no policy file itself
(`the-policy-seam-answers-the-repositorys-declarations`,
`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).

#### Scenario: The policy's answer is the one used

- **WHEN** the history's policy file at a landed revision declares the component `web`, the policy seam answers declarations at that revision with the component `lib` alone, and the core is asked to publish that revision
- **THEN** the version published is of `lib`, and nothing of `web` is derived, claimed or packed

#### Scenario: Declarations not asked before the landing

- **WHEN** the core is asked to publish a revision the branch has not landed
- **THEN** the policy seam's declarations are never asked

#### Scenario: A policy whose declarations cannot be read

- **WHEN** the policy seam answers declarations unreadable with the words `the policy is not well formed`, and the core is asked to publish
- **THEN** the answer is that unreadable answer with those words, and nothing is claimed or packed

#### Scenario: The core names no policy file

- **WHEN** the sources of the core are searched for `.config/timber.toml`
- **THEN** it appears in none of them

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
