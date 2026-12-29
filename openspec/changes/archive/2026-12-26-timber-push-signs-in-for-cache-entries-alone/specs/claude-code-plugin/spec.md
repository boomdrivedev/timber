## MODIFIED Requirements

### Requirement: setting-up-timber teaches the rules of a release that the check holds

`setting-up-timber` SHALL give each rule of a release that `timber check`
refuses, with its claim, and SHALL name the three that it does not hold
yet: that the runner has each output's task, that a component's paths hold
every file its outputs are built from, and that each run ends with the push
that `.config/sluice.toml` names, `[cache] push = "timber push {folder}"`
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

#### Scenario: Asked whether a pass covers a component's paths

- **WHEN** a fresh session with the plugin is asked whether a pass of `timber check` means that a component's paths hold every input of its build
- **THEN** it says that the check does not hold that rule yet

#### Scenario: Asked how a run ends

- **WHEN** a fresh session with the plugin is asked how each run's cache entries reach the store
- **THEN** it writes `[cache] push = "timber push {folder}"` into `.config/sluice.toml`, and no `[tests] release` command that fetches main
