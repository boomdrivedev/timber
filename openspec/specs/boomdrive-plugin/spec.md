# boomdrive-plugin Specification

## Purpose
timber's Boomdrive plugin, `plugins/boomdrive/`: the part of timber that
a repository of a drive turns on. It gives Boom a policy, so that Boom shows
a gate that does not require timber's check of the policy, and it gives
flume two kinds, by which a computer of the drive publishes and applies.

## Requirements

### Requirement: The plugin's policy requires timber's check at each merge gate

`plugins/boomdrive/boom/policies/timber.toml` SHALL be a plugin's policy
in the format 2 of Boomdrive's policy library, named for the plugin
`timber`. It SHALL require `#check-timber`, and nothing else, at the
submit, bolt and main gates of each tier, `low`, `standard` and
`critical` (`a-plugin-gives-policies-that-require-its-own-checks`).

#### Scenario: The policy as it is

- **WHEN** `plugin-boomdrive:policies` reads the policy
- **THEN** it passes, having found nine gates that each require `#check-timber` alone

#### Scenario: A gate left out

- **WHEN** the same check reads a copy with no `[tier.low.bolt]`
- **THEN** it fails, naming the file and `tier.low.bolt`

### Requirement: The plugin is a folder of timber's tree

The plugin SHALL be the folder `plugins/boomdrive` of timber's tree, taken
at the tag of a version of timber (`plugins-come-from-the-tools-flake`).
No file of it SHALL name a version of timber, and none SHALL name a
command or a runner's task for the check, which each repository writes.

#### Scenario: The plugin's files

- **WHEN** the files of `plugins/boomdrive` are listed
- **THEN** they are its policy, its README, its moon project and its check, and `plugins/**` among the paths of timber's component holds each
