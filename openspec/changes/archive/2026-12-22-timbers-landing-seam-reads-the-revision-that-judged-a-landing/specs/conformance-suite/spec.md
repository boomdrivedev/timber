## ADDED Requirements

### Requirement: The landing group holds a landing to its judging revision

The landing's group SHALL hold a landing that names judging revisions to
77 and C.5: a revision the rig lands naming a judging revision answers
landed with that revision, read from the landing and as last fetched,
and a revision not landed names none
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`). For a rig
whose landing names none, such as a plain branch, the scenario SHALL be
not applicable.

#### Scenario: The judging revision as the landing named it

- **WHEN** the rig lands a revision whose landing names the revision before it as its judging revision, and landed is asked of it and of a revision not landed
- **THEN** the first answers landed with the revision the rig named, and the second answers not landed with none

#### Scenario: A landing that names no judging revision

- **WHEN** the group runs over a rig that says its landing names no judging revision
- **THEN** the report names the judging revision as the landing named it not applicable, with the rig's reason

### Requirement: The publish group reads the declarations at the judging revision

The publish group SHALL hold publish, over the fakes and below its
marker, to reading the declarations and the layout policy at the judging
revision that the landing names, and to recording the policy of the
landing's own revision before them
(`a-publish-records-its-landings-policy-after-its-root-and-before-its-components@379bced4f93b`).

#### Scenario: A landing that adds a component

- **WHEN** the landing's revision declares `lib` and `web`, its judging revision declares `lib` alone, and the landed revision is published
- **THEN** the answer holds `lib`'s version alone, its declarations name the judging revision, and the fake drive store records the policy of the landing's own revision before `lib`'s publish

#### Scenario: A judging revision with no policy file

- **WHEN** the judging revision holds no policy file and the landed revision is published
- **THEN** the answer holds no component, its declarations say that the judging revision declares no component, naming the revision and the file it lacks, and the fake drive store records the landing's own policy

#### Scenario: A judging revision whose declarations cannot be read

- **WHEN** the fake policy answers the judging revision's declarations unreadable with the words `bad file`, and the landed revision is published
- **THEN** the answer holds no component, its declarations answer unreadable with `bad file`, and the fake drive store records the landing's own policy

## MODIFIED Requirements

### Requirement: Verify's answers over the fakes

The verify group SHALL hold verify to 9, 10, 58, 59, 65, 81, 116 and
117: the policy read at the revision whose gate judged the version's
landing, an expired signer told and still counting, a signer beyond its
reach not counting, a changed attestation from no named signer, and a
store that cannot be read answered as unreadable.

#### Scenario: The policy read at the landed revision

- **WHEN** a version whose landing names no judging revision is verified after the policy file was edited in the checkout and in a later commit
- **THEN** the policy is asked once, at the version's revision, which judged its own landing, after the landing said it is landed

#### Scenario: An expired signer

- **WHEN** a version's provenance signer has expired since it signed
- **THEN** verify says the claim was made by that signer and that it has expired, and the claim counts

#### Scenario: A signer beyond its reach

- **WHEN** a signer the policy names for provenance alone signed a verdict
- **THEN** the verdict is listed, made by that signer, and not counted

#### Scenario: A changed attestation

- **WHEN** an attestation attached to an artifact was changed after signing
- **THEN** verify lists it as made by no named signer, not counted, and it stays attached

#### Scenario: Claims that cannot be read

- **WHEN** the store cannot be read for an artifact's claims
- **THEN** verify answers unreadable with the store's words unchanged, never an empty list
