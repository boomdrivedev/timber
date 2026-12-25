## ADDED Requirements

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

## MODIFIED Requirements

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
