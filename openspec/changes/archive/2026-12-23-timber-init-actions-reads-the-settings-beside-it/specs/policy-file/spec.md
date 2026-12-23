# Spec Delta

## ADDED Requirements

### Requirement: The workflow's policy is read from the working tree

Asked what the policy declares for timber's workflow, the profile SHALL
read `.config/timber.toml`, and each root file it names, from the
checkout's working tree, committed or not. From that one read it SHALL
answer the channel patterns, the installations and the commit of
timber's action. It SHALL give no other answer from a working tree
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A file not committed

- **WHEN** a repository with no commit holds a policy file declaring `[channels."alpha/*"]` with `branches = "bolt/*"`, and the workflow's policy is asked
- **THEN** the answer names the pattern `alpha/*` with `bolt/*`

#### Scenario: No file in the working tree

- **WHEN** the working tree holds no `.config/timber.toml`, and the workflow's policy is asked
- **THEN** the answer names no pattern, no installation and no commit, and is not absent

### Requirement: A working tree's policy that cannot be read is unreadable

Where the working tree's policy file, a root file it names, its
channels, its installations, its declarations or its `[workflow]` cannot
be read, the workflow's policy SHALL be the answer that the same file
gets at a revision, naming the file and the checkout in place of the
revision.

#### Scenario: A malformed file in the checkout

- **WHEN** the working tree's policy file is not well formed, and the workflow's policy is asked
- **THEN** the answer is unreadable naming `.config/timber.toml` and the checkout, with the parser's words verbatim

#### Scenario: A root file the checkout lacks

- **WHEN** `[roots.acme]` names `.config/timber/roots/acme.json`, and the working tree holds no such file
- **THEN** the answer is unreadable naming the policy file, the checkout, `[roots.acme]` and the path

## MODIFIED Requirements

### Requirement: `[workflow] action` names timber's action's commit while timber's release is stuck

The workflow's policy SHALL carry `[workflow] action`: the commit of
`boomdrivedev/timber-action`, by its full 40-hex hash, that `timber.yml`
names in place of `v1`; none where the file names no `[workflow]`
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).
A `[workflow]` outside that form SHALL answer unreadable, naming the
file, the checkout and `[workflow]`.

#### Scenario: A fix build's commit

- **WHEN** the file holds `[workflow]` with `action = "ac1f56638787cfcb935fb41984584ae95ca201f5"`
- **THEN** the profile answers the commit `ac1f56638787cfcb935fb41984584ae95ca201f5`

#### Scenario: No workflow table

- **WHEN** the file names no `[workflow]`
- **THEN** the profile answers none

#### Scenario: A short hash

- **WHEN** the file holds `[workflow]` with `action = "ac1f566"`
- **THEN** the answer is unreadable, naming the file, the checkout, `[workflow]` and `ac1f566`

#### Scenario: A key besides action

- **WHEN** the file holds `[workflow]` with `action` and `release = "v1"`
- **THEN** the answer is unreadable, naming `[workflow]` and `release`
