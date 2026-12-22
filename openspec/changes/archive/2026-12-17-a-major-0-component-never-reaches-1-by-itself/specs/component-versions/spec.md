## MODIFIED Requirements

### Requirement: A feature or a fix makes a release, anything else a prerelease

When a commit the rule runs over is a feature, a fix or a breaking
change, the version SHALL be a release, bumped from the last release
tag: while its major version is 0 as "While the major version is 0, a
breaking change bumps the minor version" says, and from 1.0.0 by
git-cliff's conventional bump. Otherwise it SHALL be a prerelease of the
next patch, numbered by how many of the component's commits follow the
last release tag (section 9, 21).

#### Scenario: A feature since the last release

- **WHEN** a component's last release tag is at 1.2.3 and a feature commit touching its paths follows
- **THEN** the version is 1.3.0 under the component's prefix

#### Scenario: A fix since the last release

- **WHEN** a component's last release tag is at 1.2.3 and only a fix touches its paths since
- **THEN** the version is 1.2.4

#### Scenario: Only housekeeping since the last release

- **WHEN** a component's last release tag is at 1.2.3 and three commits that are neither a feature, a fix nor a breaking change touch its paths since
- **THEN** the version is a prerelease of 1.2.4 numbered 3, which orders after 1.2.3 and before 1.2.4

#### Scenario: A component never released

- **WHEN** no release tag carries the component's prefix
- **THEN** the version is derived from the rule's initial version

## ADDED Requirements

### Requirement: While the major version is 0, a breaking change bumps the minor version

While a component's last release tag has the major version 0, a feature
or a breaking change since it SHALL bump the minor version, and a fix
alone the patch version, whatever the policy's `[version]` says or
leaves out. No commit SHALL make the version 1.0.0, a person's act
(`a-breaking-change-bumps-the-minor-version-while-the-major-is-0@994d8597522f`).

#### Scenario: A breaking change at 0.137.0

- **WHEN** a component's last release tag is at 0.137.0, its policy holds no `[version]` table, and a `feat!:` commit touching its paths follows
- **THEN** the version is 0.138.0 ("a_breaking_change_bumps_the_minor_version_while_the_major_is_0" in `crates/timber-core/tests/core/version.rs`)

#### Scenario: A breaking change at 0.0.4

- **WHEN** a component's last release tag is at 0.0.4 and a `refactor!:` commit touching its paths follows
- **THEN** the version is 0.1.0

#### Scenario: A feature and a fix at 0.137.0

- **WHEN** a component's last release tag is at 0.137.0 and a feature commit touching its paths follows, or a fix alone
- **THEN** the version is 0.138.0 after the feature, and 0.137.1 after the fix

#### Scenario: A breaking change at 1.0.1

- **WHEN** a component's last release tag is at 1.0.1 and a `feat!:` commit touching its paths follows
- **THEN** the version is 2.0.0, by git-cliff's conventional bump
