# Spec Delta

## ADDED Requirements

### Requirement: An apply hands over the issues, over the fakes

The core's group for apply SHALL hold an apply to handing its target and its
tools the issues that the version's commits name, and to the same answer with
the unread answer in their place.

#### Scenario: One issue

- **WHEN** a commit of the version names `SHOP-142`, and an apply deploys it to an installation that one tool is told of
- **THEN** the fakes record the target's apply and both states with `SHOP-142`

#### Scenario: A commit that the history lacks

- **WHEN** the version's record names a commit that the history lacks
- **THEN** the version is applied, and the fakes record the unread answer in place of the issues
