# Spec Delta

## ADDED Requirements

### Requirement: The version that an apply hands over carries its issues

The verified version that an apply hands its target and each tool SHALL carry
the version's issues (`version-issues`), or the answer given in their place
where its commits cannot be read. That answer SHALL stop no apply by itself. A
publish, a promotion and a follow SHALL read no issue.

#### Scenario: Issues handed over

- **WHEN** an apply hands over `1.2.0`, whose commits name `SHOP-142`
- **THEN** the target and each tool are handed the version with `SHOP-142`

#### Scenario: A commit that the history lacks

- **WHEN** the history lacks a commit of `1.2.0`
- **THEN** the target is handed the version with that unread answer, and is asked to apply it
