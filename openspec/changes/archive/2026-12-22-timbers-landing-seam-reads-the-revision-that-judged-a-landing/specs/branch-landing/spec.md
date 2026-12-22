## ADDED Requirements

### Requirement: The branch landing names no judging revision

The branch landing SHALL answer every revision with no judging revision,
landed or not, whatever trailers its message carries: on a plain branch
a commit's author writes its message, so no trailer there names the
revision whose gate judged it
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`). A landed
revision is then published and judged under its own revision's policy.

#### Scenario: A commit that carries sluice's trailer

- **WHEN** a commit on the plain branch carries `Sluice-Submission` and `Sluice-Judged-At` trailers naming its parent, and landed is asked of it
- **THEN** it answers landed with no judging revision

## MODIFIED Requirements

### Requirement: The branch's landing group passes, and S13 against it

The conformance suite's landing group SHALL pass over the branch
landing with no remote bound and with one (93, C.6). In both, its
scenarios of verdicts and of the judging revision SHALL be named not
applicable, since the branch records and names none; a landing read as
last fetched SHALL be so only with no remote, since the repository is
then the landing itself. S13 SHALL play against it as "S13 plays over
the branch landing and the moon build" says.

#### Scenario: The landing group over a branch

- **WHEN** the suite's landing group runs over a rig binding the branch landing with no remote
- **THEN** the report names the profile `branch`, names verdicts as the landing recorded them, a landing read as last fetched and the judging revision as the landing named it not applicable with their reasons, and every other scenario passed

#### Scenario: The landing group over a branch on a remote

- **WHEN** the suite's landing group runs over a rig binding the branch landing to a remote
- **THEN** the report names the profile `branch`, names verdicts as the landing recorded them and the judging revision as the landing named it not applicable with their reasons, and every other scenario, a landing read as last fetched among them, passed

#### Scenario: S13 over a plain branch and moon

- **WHEN** a scratch repository's branch, which no landing gate runs, holds a revision whose output moon makes and passes, and the revision is published and then verified under each of two policies
- **THEN** the publish offers the version with no verdict carried; verify under the policy requiring a verdict reports no verdict counted, and under the policy requiring provenance alone reports the provenance counted
