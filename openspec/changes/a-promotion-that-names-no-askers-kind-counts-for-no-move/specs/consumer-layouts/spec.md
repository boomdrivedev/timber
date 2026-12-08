## ADDED Requirements

### Requirement: A promotion that names no asker's kind admits no version

A promotion attached to a version's index SHALL count toward a promotion
the policy requires only where its body is a promotion's, about that
index, and names its asker's kind, `ci` or `person`, before its
signature is told (`move-checks`, `offering-is-never-trusting`). A
version that no other promotion satisfies SHALL be refused naming the
promotion as the claim found wanting, its words naming each promotion
that names no kind.

#### Scenario: A promotion that names no asker's kind

- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs a version whose index carries no layout-policy claim and one promotion by `ci`, whose body names no asker's kind
- **THEN** the version is refused naming the promotion as the claim found wanting, checked against `ci`, its words name that promotion's claim and that it names no asker's kind, and the layout does not hold the version

#### Scenario: A promotion that names its asker's kind

- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs a version whose index carries no layout-policy claim and one promotion by `ci`, whose body names `ci` as its asker's kind
- **THEN** the version is held under the given at the consumer's revision

#### Scenario: A claim of the promotion's kind whose body is no promotion's

- **WHEN** a consumer whose file names `ci` for promotion and holds no layout line syncs a version whose index carries a claim of the promotion's kind by `ci` whose body is not a promotion's
- **THEN** the version is refused naming the promotion as the claim found wanting, and the claim stays attached as it was
