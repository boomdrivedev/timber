# Spec Delta

## MODIFIED Requirements

### Requirement: The policy is read from the file at the revision asked

The profile SHALL read `.config/timber.toml` from the tree of the
revision it is asked about, in the repository's history, and never from
a working tree (65, core.22). Its reading of a working tree for
`timber check` is no answer of the seam, and SHALL judge the file as it
judges a revision's.

#### Scenario: A checkout's edit is not read

- **WHEN** the working tree's policy file names a signer the file at the revision does not
- **THEN** the acceptance policy at that revision names only the signers of the committed file

#### Scenario: One tree, committed and checked out

- **WHEN** a policy file whose `[workflow]` names `action = "v1"` is committed, and `timber check` reads it in the checkout
- **THEN** the words that refuse it are those the seam answers at the revision, naming no revision
