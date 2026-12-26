# Spec Delta

## ADDED Requirements

### Requirement: A plain branch has no recent landing that names a result

Asked for the recent landings that name results, the landing over a plain
branch SHALL answer none, whatever lines a message carries. It SHALL refuse
a shallow clone, a partial clone and one that lacks a branch of its remote
as the landing over sluice does, and be unreadable where the remote does not
answer.

#### Scenario: A commit that carries sluice's line

- **WHEN** a commit of today on a plain branch carries a `Sluice-Signed-Result` line
- **THEN** the answer is empty

#### Scenario: A shallow clone

- **WHEN** the clone was made with a depth of one
- **THEN** the answer is refused, saying that the clone is shallow
