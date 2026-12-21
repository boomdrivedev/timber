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
