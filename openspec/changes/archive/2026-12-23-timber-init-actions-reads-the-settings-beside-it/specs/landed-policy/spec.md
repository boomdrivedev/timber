# Spec Delta

## MODIFIED Requirements

### Requirement: The policy file is read at the landed revision, never from a checkout

The policy file SHALL be read from the repository's history at the
landed revision and never from a working tree, so the file a checkout
holds, edited or not, changes nothing (65, C.10, core.22). One answer
alone SHALL be read from a working tree: what the policy declares for
timber's workflow, which `timber init actions` writes to land with it
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A checkout's edit is not read

- **WHEN** a checkout's working tree holds a policy file that differs from the one at the landed revision
- **THEN** the components and rule read are those of the file at the landed revision

#### Scenario: A file committed after the revision is not read

- **WHEN** the branch holds a later commit that changes the policy file
- **THEN** the components and rule read at the earlier landed revision are those of the file at that revision
