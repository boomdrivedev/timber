# Spec Delta

## ADDED Requirements

### Requirement: setting-up-timber teaches the check of the policy

`setting-up-timber` SHALL teach that a repository pins timber with its
other tools and runs `timber check` from a task that it writes itself,
with the tag `check-timber` alone; that the task's inputs name the policy,
the roots' files and the file that holds the pin; and that the task and
each gate's entry `#check-timber` land in one change
(`a-gate-never-passes-on-a-check-that-nothing-gives`).

#### Scenario: Asked to check the policy before a merge

- **WHEN** a fresh session with the plugin, in a repository that moon and sluice serve, is asked to have a bad `.config/timber.toml` refused before it merges
- **THEN** it writes a task that runs `timber check` with the tag `check-timber`, adds `#check-timber` to the gates in the same change, and writes no check of the policy of its own
