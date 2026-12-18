## ADDED Requirements

### Requirement: A `[version]` key that would bump a 0.x component otherwise is refused

The profile SHALL refuse declarations whose `[version]` gives
`breaking_always_bump_major = true` or `features_always_bump_minor =
false`, naming the key and
`a-breaking-change-bumps-the-minor-version-while-the-major-is-0`.
`breaking_always_bump_major = false` and `features_always_bump_minor =
true` SHALL read, and the rule SHALL be the one a file that names
neither gives.

#### Scenario: A breaking change bumping the major version

- **WHEN** the file at the revision gives `[version] breaking_always_bump_major = true`
- **THEN** declarations are refused, naming `breaking_always_bump_major = true` and `a-breaking-change-bumps-the-minor-version-while-the-major-is-0` (the case `a-breaking-change-bumping-the-major-version.toml` of the policy file's `wrong/` table)

#### Scenario: A feature bumping the patch version

- **WHEN** the file at the revision gives `[version] features_always_bump_minor = false`
- **THEN** declarations are refused, naming `features_always_bump_minor = false` and the claim (the case `a-feature-bumping-the-patch-version.toml`)

#### Scenario: The family's bump named

- **WHEN** the file at the revision gives `[version] features_always_bump_minor = true` and `breaking_always_bump_major = false`, as timber's own `.config/timber.toml` does
- **THEN** declarations read, under the rule its prefix, initial version and prerelease give ("the_one_component_is_read_from_the_top_level_under_its_rule" and "timbers_own_policy_reads")
