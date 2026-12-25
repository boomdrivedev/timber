## MODIFIED Requirements

### Requirement: timber and its site are the components of timber's policy

`.config/timber.toml` SHALL declare `timber`, prefix `v`, whose outputs
`timber-<system>.tar.gz` `cli:dist-<system>` makes, and `site`, prefix
`site-v`, whose output `timber-site.tar.gz` `site:release` makes, each packed as
`file`, each component's paths holding its tasks' inputs, and
`breaking_always_bump_major = false`. `root:release` SHALL fail where a
task is missing or reads outside its component's paths.

#### Scenario: The tree as it lands

- **WHEN** `root:release` reads `.config/timber.toml` and the tasks of `cli` and `site`
- **THEN** it passes: each output's task is a task of its project, each of its inputs is among its component's paths, and `[version]` gives `breaking_always_bump_major = false`

#### Scenario: timber reads its own policy

- **WHEN** the policy file profile's test `timbers_own_policy_reads` reads the tree's `.config/timber.toml`
- **THEN** nothing of it is unreadable, and it declares `timber` with its three outputs and their tasks, `site` with `timber-site.tar.gz` and `site:release`, the installations `github` of `timber` and `live` of `site`, `beta` and `stable` as given, and the commit of timber's action that `[workflow] action` names while timber's release is stuck

#### Scenario: A task that moon lacks

- **WHEN** `[build.outputs."timber-x86_64-linux.tar.gz"]` names `task = "cli:dist-x86-linux"`
- **THEN** `root:release` fails, naming the output and the task ("a task moon lacks" in `check-release-cases.sh`)

#### Scenario: An input outside the component

- **WHEN** a dist task reads `schema/**` and the component's paths leave it out
- **THEN** `root:release` fails, naming the task and `schema/**`

#### Scenario: The given bump of the major version

- **WHEN** `[version]` names no `breaking_always_bump_major`
- **THEN** `root:release` fails, naming `[version]` and `breaking_always_bump_major`

#### Scenario: A site output another task makes

- **WHEN** `[build.outputs."timber-site.tar.gz"]` names `task = "site:build"`
- **THEN** `root:release` fails, naming `timber-site.tar.gz`, `site:build` and `site:release`
