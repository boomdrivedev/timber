# Spec Delta

## ADDED Requirements

### Requirement: Init sets up each installation

`timber init` with no subcommand SHALL set up each installation of the
policy, and take `--branch` (by default `main`), `--drive` and `--json`.
Its drive SHALL be `--drive`, else `TIMBER_DRIVE`, else `local`. It SHALL
write no file of the checkout, and `timber init actions` SHALL stay a
command of its own
(`timbers-setup-makes-each-installations-github-environment`). <!-- boom: allow environment -->

#### Scenario: Init alone

- **WHEN** `timber init` runs in a checkout whose landed policy declares an installation
- **THEN** it sets up that installation, and the working tree is as it was

#### Scenario: Init actions beside it

- **WHEN** `timber init actions` runs
- **THEN** it writes the workflow, and reaches no place and nothing on GitHub

#### Scenario: A flag of the setup before the subcommand

- **WHEN** `timber init --drive d1 actions` runs
- **THEN** it exits 2, and nothing is written

### Requirement: Init is bound to the landing, the policy and the targets

`timber init` SHALL be bound as `timber init actions` is, with no store of
artifacts opened, no signer bound to sign and no drive's store opened.

#### Scenario: Nothing of a publish's

- **WHEN** `timber init` runs on a host whose bindings file names a store, a signer and `[credentials]`
- **THEN** it opens no store, signs nothing and reads no credential's file

### Requirement: Init prints one line for each installation

`timber init` SHALL print for each installation its name, as
`<component>/<installation>`, where its deploy runs, how many of its keys
its place holds, and where its sign-in is. After them it SHALL print each
key and each sign-in still missing, each address that changed with the one
kept before, each refusal or unreadable answer in the source's own words,
and each GitHub environment it removed. <!-- boom: allow environment -->

#### Scenario: Three installations

- **WHEN** `control-plane/staging` has all it needs, `control-plane/production` lacks one of two keys, and `docs/live` runs by a kind
- **THEN** the lines say in turn `2 of 2` and `control-plane-staging`, `1 of 2` and `control-plane-production`, and `1 of 1` and this host's weir store, and `WORKOS_API_KEY for control-plane/production is missing` follows them

#### Scenario: A changed address

- **WHEN** `site/live` kept `vault://a.acme.dev/kv`, and the setup now keeps `vault://b.acme.dev/kv`
- **THEN** a line names `site/live` and both addresses

#### Scenario: No installation

- **WHEN** the policy declares no installation
- **THEN** it says so, and exits 0

### Requirement: Init's exit is the worst of its installations

`timber init` SHALL exit 0 where nothing is missing at its end, 4 where a
part is absent, 1 where a key or a sign-in is missing or a part is refused,
and 3 where a part is unreadable. Where they differ it SHALL exit as the
worst: unreadable over refused over absent.

#### Scenario: A key missing

- **WHEN** every part stands but one key that no one gave
- **THEN** it exits 1

#### Scenario: A refusal and an unreadable place

- **WHEN** one installation is refused, and the place of another cannot be read
- **THEN** it exits 3

### Requirement: Init's answer is readable by a program

With `--json`, `timber init` SHALL ask nothing and print one JSON document:
the branch, the revision, the drive, each installation with where it runs,
its place's address, its missing keys, where its sign-in goes and which are
missing, or the answer that was not one, and each GitHub environment <!-- boom: allow environment -->
removed. It SHALL hold no value of a key or a sign-in.

#### Scenario: A key missing as JSON

- **WHEN** `timber init --json` runs in a terminal, and `control-plane/production` lacks `WORKOS_API_KEY`
- **THEN** it asks nothing, prints one JSON document whose installation `control-plane/production` names `WORKOS_API_KEY` as missing, and exits 1
