# Spec Delta

## ADDED Requirements

### Requirement: Init takes a sign-in from standard input

`timber init --sign-in-stdin <component>/<installation>` SHALL read the
sign-in of that installation's place from standard input, one line for each
name of the policy's `sign_in`, in its order, and put it as one a person gave,
over one that stands. It SHALL ask nothing, make nothing by a definition, and
set up no other installation.

#### Scenario: A sign-in piped

- **WHEN** a program's output `abc` is piped to `timber init --sign-in-stdin site/live`, and `sign_in` names `service_account_token`
- **THEN** `abc` is kept with the address where `site/live` runs, and is in no output and no argument

#### Scenario: Two names

- **WHEN** `sign_in` names `role_id` and `secret_id`, and standard input holds two lines
- **THEN** the first is put as `role_id` and the second as `secret_id`

#### Scenario: One that stands

- **WHEN** a sign-in stands for `site/live`, and another is piped
- **THEN** the piped one stands in its place

### Requirement: A standard input that is no sign-in puts nothing

With `--sign-in-stdin`, `timber init` SHALL be refused, and replace nothing, where
standard input is a terminal, holds another number of lines than `sign_in`
names, or holds an empty one; where `sign_in` is empty; and where the policy
declares no such installation. The refusal SHALL say which, with no part of
what standard input held.

#### Scenario: Too few lines

- **WHEN** `sign_in` names two, and standard input holds one line
- **THEN** it is refused saying that two lines are needed and one was given, and the sign-in that stands is as it was

#### Scenario: A terminal

- **WHEN** `timber init --sign-in-stdin site/live` runs with standard input a terminal
- **THEN** it is refused saying to pipe the sign-in, and nothing is read

#### Scenario: An installation the policy lacks

- **WHEN** `--sign-in-stdin` names `site/other`, which the policy does not declare
- **THEN** it is refused naming `site/other` and each installation declared

### Requirement: Init says what it made

After its installations, `timber init` SHALL print one line for each place,
key and sign-in that it made, naming it, its provider, its account and its
installation, and `--json` SHALL hold the same under `made`, an empty list
where it made none. Neither SHALL hold a value.

#### Scenario: A whole place made

- **WHEN** `timber init` made the vault `acme-site-live`, the key `CLOUDFLARE_KEY` and a sign-in for `site/live`
- **THEN** three lines name them with 1Password, Cloudflare and the account of each, and the exit is 0

#### Scenario: Nothing made

- **WHEN** a second run finds all there and is asked for JSON
- **THEN** `made` is an empty list
