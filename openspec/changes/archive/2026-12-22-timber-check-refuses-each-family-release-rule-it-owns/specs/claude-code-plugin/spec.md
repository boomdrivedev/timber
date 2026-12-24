# Spec Delta

## MODIFIED Requirements

### Requirement: setting-up-timber teaches the check of the policy

`setting-up-timber` SHALL teach that a repository pins timber with its
other tools and runs `timber check` from a task that it writes itself,
with the tag `check-timber` alone; that the task's inputs name the policy,
the roots' files, `.config/sluice.toml`, the workflows and the pin's file;
and that the task and each gate's entry `#check-timber` land in one change
(`a-gate-never-passes-on-a-check-that-nothing-gives`).

#### Scenario: Asked to check the policy before a merge

- **WHEN** a fresh session with the plugin, in a repository that moon and sluice serve, is asked to have a bad `.config/timber.toml` refused before it merges
- **THEN** it writes a task that runs `timber check` with the tag `check-timber`, adds `#check-timber` to the gates in the same change, and writes no check of the policy of its own

## ADDED Requirements

### Requirement: setting-up-timber teaches the rules of a release that the check holds

`setting-up-timber` SHALL give each rule of a release that `timber check`
refuses, with its claim, and SHALL name the three that it does not hold
yet: that the runner has each output's task, that a component's paths hold
every file its outputs are built from, and that each run ends with
`timber push --left`
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

#### Scenario: Asked whether a pass covers a component's paths

- **WHEN** a fresh session with the plugin is asked whether a pass of `timber check` means that a component's paths hold every input of its build
- **THEN** it says that the check does not hold that rule yet
