# Spec Delta

## ADDED Requirements

### Requirement: The fake landing answers scripted asks

The fake landing SHALL answer an ask for checks with the state a test
scripted for each check, and waiting for one it scripted none for. It
SHALL record each ask as a call of its own, with its branch, its revision
and its checks, SHALL refuse one as a test scripts it, and SHALL answer
unreadable with its words once made unreachable, never from its copy.

#### Scenario: One check scripted

- **WHEN** a test scripts `shop:load-test` running, and it is asked for with `shop:accessibility`
- **THEN** the answer gives the first running and the second waiting, and one call names both

#### Scenario: Made unreachable

- **WHEN** the fake landing is made unreachable with the words `no route`, and a check is asked for
- **THEN** the ask is unreadable with `no route`
