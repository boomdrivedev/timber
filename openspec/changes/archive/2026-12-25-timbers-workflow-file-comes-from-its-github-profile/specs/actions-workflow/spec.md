# Spec Delta

## ADDED Requirements

### Requirement: The GitHub profile alone writes the workflow

The workflow's text, its path, timber's action, the CI service's name
`github-actions` and each GitHub expression SHALL be in the GitHub profile
of the command line. `timber init actions` SHALL write the profile's text,
and `timber check` SHALL hold the checkout's file to the same text
(`the-core-names-no-outside-system@1db04bfcca10`,
`each-tool-takes-github-where-it-already-makes-a-choice@052924dfe31f`).

#### Scenario: The command and the check read one text

- **WHEN** `timber init actions` writes the workflow in a checkout, and `timber check` runs there
- **THEN** the check refuses nothing of `.github/workflows/timber.yml`

### Requirement: The core gives the installations and what runs each one

For the workflow, the core SHALL give each installation that a CI service
runs, by component and then name, with what runs it, the keys that its place
holds and the credentials that what runs it gives. It SHALL give no text of
a workflow, and its code for this SHALL name no GitHub
(`the-core-names-no-outside-system@1db04bfcca10`).

#### Scenario: What runs each installation

- **WHEN** the policy declares `live` of `site` and `preview` of `api`, each run by `ci = "github-actions"`, and `deneb` run by `kind = "timber/apply"`
- **THEN** the core gives `preview` of `api` and then `live` of `site`, each with the CI service `github-actions` as what runs it, and not `deneb`, whose target it asks nothing

#### Scenario: The core's code names no GitHub

- **WHEN** the core's source `actions.rs` is searched for `github`, in any case
- **THEN** it appears nowhere

### Requirement: A test holds the workflow's bytes

A test SHALL hold the whole text of the workflow, byte for byte, for a policy
with none of the parts that the text is made from, and for policies that
name them: a channel pattern, a commit of timber's action, sign-ins, and a
GitHub release's credential, each alone or beside others, and all of them at
once.

#### Scenario: Every part at once

- **WHEN** the policy names the pattern `alpha/*` for `bolt/*`, a commit of timber's action, the sign-in `access_token` and an installation `github` whose GitHub release names `FLAKE_RELEASES`
- **THEN** the workflow's text is the recorded one, byte for byte

#### Scenario: One byte of the text changed

- **WHEN** a change to the profile writes one byte of the workflow another way
- **THEN** the test fails, showing the line
