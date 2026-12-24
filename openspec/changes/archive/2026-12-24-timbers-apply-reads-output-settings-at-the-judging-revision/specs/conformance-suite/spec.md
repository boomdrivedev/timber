## ADDED Requirements

### Requirement: The target's group holds a target to the settings that name outputs

The target's group SHALL ask a target which settings of an installation
name outputs, and SHALL hold its answer to what the target's rig
declares. A rig whose target names no output SHALL declare so, and the
scenario SHALL then hold that the target answers none. A table holding a
key the target does not read SHALL be unreadable naming that key.

#### Scenario: A target whose settings name outputs

- **WHEN** the group runs over a target whose rig declares an installation and its output settings
- **THEN** the target answers those settings, each with whether it is required and the outputs it names, in order by key

#### Scenario: A key the target does not read

- **WHEN** the group asks it of an installation whose table holds a key the target does not read
- **THEN** the target answers unreadable naming that key

### Requirement: Output settings at an apply over the fakes

The apply group SHALL hold the core, over the fakes, to reading each
setting that names an output at the version's judging revision, to
reading it at the landed head where that revision does not declare the
installation with the head's target, and to answering absent where the
version lacks an output so named (`installation-apply`).

#### Scenario: A setting changed after the judging revision

- **WHEN** the group applies a version whose judging revision declares the installation with one output, and the head declares it with two
- **THEN** the fake target is handed the one output, and each other setting as the head gives it

#### Scenario: An installation the judging revision lacks

- **WHEN** the group applies an installation that the judging revision does not declare
- **THEN** the fake target is handed the settings as the head gives them

#### Scenario: An output the version lacks

- **WHEN** the settings handed name an output of which the version's index holds no file
- **THEN** apply answers absent naming the output, the installation and the revision, and the fake target records no apply
