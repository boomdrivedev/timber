# Spec Delta

## MODIFIED Requirements

### Requirement: The plugin is a folder of timber's tree

The plugin SHALL be the folder `plugins/boomdrive` of timber's tree, taken
at the tag of a version of timber (`plugins-come-from-the-tools-flake`).
No file of it SHALL name a version of timber, and none SHALL name a
command or a runner's task for the check of the policy, which each repository
writes.

#### Scenario: The plugin's files

- **WHEN** the files of `plugins/boomdrive` are listed
- **THEN** they are its policy, its two kinds, its README, its moon project and its check of the policy, and `plugins/**` among the paths of timber's component holds each

## ADDED Requirements

### Requirement: The plugin's kinds lie in flume's folder

The plugin SHALL hold its kinds in `flume/kinds/`, each package in the folder
`<kind>@<version>`, so that a computer names that one folder as flume's source
`timber` (`a-plugin-gives-each-part-under-a-name-one-tool-owns`). It SHALL lock
no kind.

#### Scenario: The folder as a source

- **WHEN** the entries of `plugins/boomdrive/flume/kinds` are listed
- **THEN** they are `apply@1` and `publish@1`, and the plugin holds no `flume.lock`
