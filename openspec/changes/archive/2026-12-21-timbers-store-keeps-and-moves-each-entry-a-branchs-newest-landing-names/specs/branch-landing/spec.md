# Spec Delta

## ADDED Requirements

### Requirement: Newest is each branch's head

The branch landing SHALL answer newest with each branch the remote
holds where one is bound, and the repository's otherwise, at its head,
since the branch's history holds each revision it landed (77, C.6).
Read from the copy, it SHALL answer each branch the copy holds, as last
fetched.

#### Scenario: Two branches

- **WHEN** the repository holds `main` and `bolt/x`, and newest is asked
- **THEN** it answers `bolt/x` and `main`, each at its head

#### Scenario: A branch deleted

- **WHEN** `bolt/x` is deleted on the remote, and newest is asked
- **THEN** it does not answer `bolt/x`
