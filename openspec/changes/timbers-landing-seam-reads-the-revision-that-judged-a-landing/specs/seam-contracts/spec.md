## ADDED Requirements

### Requirement: Landed names the revision whose gate judged the landing

With a yes, landed SHALL also answer the judging revision: the revision
that the landed commit names as the one whose gate judged its landing,
on its first-parent line, or none where it names none. A no SHALL name
none (77, `the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`). The
answer's JSON SHALL carry the revision as `judging`, and SHALL leave the
key out where it names none, so an answer without it reads back as one
that names none.

#### Scenario: A landing that names its judging revision

- **WHEN** landed answers yes for a revision whose landing commit names `4f2a9c1` as its judging revision, and the answer is read back from its JSON
- **THEN** it reads back landed, naming `4f2a9c1` as its judging revision

#### Scenario: An answer that names none

- **WHEN** an answer of landed whose JSON holds no `judging` key is read
- **THEN** it reads as one that names no judging revision

### Requirement: The declarations name the policy file a revision lacks

The policy seam's declarations SHALL say, for a revision that holds no
policy file, which file the revision lacks, as the policy profile names
it, beside the one component that such a revision declares; and SHALL
name no file for a revision that holds one
(`the-policy-seam-answers-the-repositorys-declarations`). The answer's
JSON SHALL leave the key out where it names none.

#### Scenario: A revision with no policy file

- **WHEN** the policy file profile is asked the declarations of a revision whose tree holds no `.config/timber.toml`
- **THEN** it answers the one component `repository`, saying the revision lacks `.config/timber.toml`

#### Scenario: A revision with a policy file

- **WHEN** the policy file profile is asked the declarations of a revision whose tree holds `.config/timber.toml`
- **THEN** its answer names no file the revision lacks
