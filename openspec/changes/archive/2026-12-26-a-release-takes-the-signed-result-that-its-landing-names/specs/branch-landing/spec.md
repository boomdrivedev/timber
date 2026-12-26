# Spec Delta

## ADDED Requirements

### Requirement: The branch landing names no signed result

The landing over a plain branch SHALL answer that no landing of the branch
says anything of signed results, whatever lines its message carries: on a plain branch a
commit's author writes its message. Asked to read a result or for the
command that makes one, it SHALL answer absent.

#### Scenario: A commit that carries sluice's line

- **WHEN** a commit on a plain branch carries `Sluice-Signed-Result: app:build@linux-x64 sha256:` and 64 hex digits
- **THEN** the landing answers that none says anything of results
