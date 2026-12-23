# Spec Delta

## ADDED Requirements

### Requirement: setting-up-timber teaches what --strict-workflows is for

`setting-up-timber` SHALL say that `timber check --strict-workflows` is for
a repository that runs every publish, deploy, site build and check through
its tools' own actions, and wants a workflow refused that does one by steps
of its own or installs Nix. It SHALL say which workflows the check reads
without the flag, and that a repository with workflows of its own leaves
the flag out
(`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it`).

#### Scenario: A repository that tests in a workflow

- **WHEN** a fresh session with the plugin sets up the check in a repository whose `ci.yml` runs `npm test`, and the person asks for no rule on workflows
- **THEN** the task that it writes runs `timber check` with no flag, and `ci.yml` stays as it is

#### Scenario: Asked to keep workflows to the tools' actions

- **WHEN** a fresh session with the plugin is asked to have a workflow refused that deploys by its own steps
- **THEN** it writes `timber check --strict-workflows` in the task, and no check of the workflows of its own
