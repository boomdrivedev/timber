# landed-policy Specification

## Purpose
What timber reads of a repository at a revision its branch has landed:
the authors' components and version rule from the policy file at that
revision, and the policy for an audience, never from a checkout.

## Requirements

### Requirement: Nothing is read at a revision the branch has not landed

The core SHALL ask the landing seam whether the branch has landed the
revision before it reads anything of the repository at that revision,
or at the judging revision the landing names for it. When the branch has
not landed it, the answer SHALL be a refusal naming the branch and the
revision, and nothing else SHALL be read (14, 65, 77).

#### Scenario: A revision the branch has not landed

- **WHEN** the core is asked to read the policy at a revision the landing seam says the branch has not landed
- **THEN** the answer is refused, naming the branch and the revision, and no file, commit, tag or policy is read, at the revision or at any revision it names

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

When the repository holds no policy file at a landed revision read under
its own policy, or its file declares no component, the repository SHALL
be one component whose paths are the whole repository and whose prefix
is the rule's default (123). A judging revision that a landing names and
that holds no policy file declares no component.

#### Scenario: No policy file

- **WHEN** the landed revision holds no policy file, and its landing names no judging revision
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

### Requirement: A judging revision that a landed revision names is read as landed

The core SHALL read the repository at the judging revision that the
landing named with its yes for a landed revision, as at a landed
revision, though the branch never landed the judging revision itself,
and SHALL read at no other revision the branch has not landed
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`,
`timber-reads-each-landing-from-its-landing-commit-alone`).

#### Scenario: A bolt's opening landing

- **WHEN** a bolt's first landing names the revision of `main` it was cut from as its judging revision, and the landing is published on the bolt
- **THEN** the policy seam's declarations are asked at that revision of `main`, and the publish is not refused as not landed

#### Scenario: A landing that names no judging revision

- **WHEN** a landed revision whose landing names no judging revision is published
- **THEN** the policy seam's declarations are asked at the landed revision itself

### Requirement: A publish's declarations are read at the judging revision

The core SHALL read the declarations of a landing's publish at its
judging revision, and at the landed revision where the landing names
none; and SHALL derive that landing's version again, for its notes or a
rebuild, under the same declarations
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`). The
declarations of the landing's own revision govern only the landings
after it.

#### Scenario: A landing that adds an output

- **WHEN** a landing adds the output `docs` to `lib` and its task to the gate, and its judging revision declares `lib` with `site` alone
- **THEN** the landing's version of `lib` carries `site` alone, and the next landing's version of `lib` carries `site` and `docs`

#### Scenario: Two entries of one push

- **WHEN** one push lands two entries over the revision `B`, the first changing `lib`'s paths in the policy, and the second landing commit is published
- **THEN** its declarations are read at `B`, not at the first landing commit

#### Scenario: Notes derived again

- **WHEN** a version published under its judging revision's declarations is rebuilt, and its notes are derived again
- **THEN** the declarations are read at the same judging revision, and the notes name the same commits

### Requirement: A judging revision with no policy file declares no component

Where the landing names a judging revision that holds no policy file,
the publish's declarations SHALL say that the judging revision declares
no component, naming the revision and the file it lacks as the policy
seam names it, and no component SHALL be derived, built or offered
(`a-publish-records-its-landings-policy-after-its-root-and-before-its-components@379bced4f93b`).
This SHALL be an answer, neither absent nor refused.

#### Scenario: A landing that adds the policy file

- **WHEN** a landing adds `.config/timber.toml`, its judging revision holds none, and the landing is published
- **THEN** no component is published, the declarations name the judging revision and the file it lacks, and the landing's own policy is recorded

#### Scenario: A landed revision with no file and no judging revision named

- **WHEN** a landed revision whose landing names no judging revision holds no policy file, and it is published
- **THEN** the repository is one component over every path, as for any revision with no policy file
