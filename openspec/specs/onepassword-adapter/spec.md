# onepassword-adapter Specification

## Purpose
timber's own definition `onepassword`, which makes a vault for an
installation's keys and a service account that reads that vault alone, through
1Password's own command `op`.

## Requirements

### Requirement: timber ships the onepassword adapter that an address picks

timber SHALL ship a definition named `onepassword`, with a `place` and no
`apply`, picked by an address of the scheme `onepassword+token` or
`onepassword`, and SHALL open the place with the person's own session by
`onepassword://<account>@<vault>`, so SecretSpec reaches the account that the
person picked.

#### Scenario: The shipped definition reads

- **WHEN** timber's own `onepassword` definition is read
- **THEN** it reads with no refusal, names `op` at `2.*`, a `place` with the consent `fingerprint`, and no `apply`

#### Scenario: The account that was picked

- **WHEN** `store` is `onepassword+token://acme-{installation}`, and the person picks the second of two accounts
- **THEN** the vault is made, and its keys are stored, in that account

### Requirement: The onepassword adapter makes a vault with its mark

The definition SHALL list the account's vaults, make one with `op vault create`
under the place's name, and write the mark into its description, from which it
reads the mark again.

#### Scenario: A vault made

- **WHEN** the setup of `acme/shop` makes the place of `site/live`
- **THEN** `op` is given `vault`, `create`, `acme-site-live`, `--description` and `made by timber init for acme/shop`, with the account

### Requirement: The onepassword adapter makes a service account that reads one vault

The definition SHALL make the sign-in `service_account_token` with `op
service-account create`, given `read_items` on the one vault and no other
right, and SHALL take the token from its output alone.

#### Scenario: A sign-in made

- **WHEN** the setup makes the sign-in of `site/live`
- **THEN** `op` is given one `--vault`, `acme-site-live:read_items`, and neither `write_items` nor `--can-create-vaults`

### Requirement: The onepassword adapter's runs see no other sign-in to 1Password

Each run of the definition that finds or makes a thing SHALL see no variable of
the host's that begins `OP_`, and SHALL see `OP_BIOMETRIC_UNLOCK_ENABLED` as `true`, so that `op`
reaches the person's account through 1Password's app, which asks them.

#### Scenario: A token in the shell

- **WHEN** the shell sets `OP_SERVICE_ACCOUNT_TOKEN`, and the setup makes a vault
- **THEN** no run of `op` that makes it sees that variable

### Requirement: The onepassword adapter is proven by hand

A test tagged `check-setup-onepassword` SHALL make a vault, its mark and a
service account in the account that `TIMBER_TOOLS_SETUP_ONEPASSWORD` names,
read each back, delete the vault, and name the service account for the person to
delete, since `op` deletes none. It SHALL refuse to run without the setting,
naming it. No gate task SHALL run it (`no-gate-check-needs-a-persons-sign-in`).

#### Scenario: Run without the setting

- **WHEN** `moon run command:setup-onepassword` runs with the setting unset
- **THEN** it fails naming `TIMBER_TOOLS_SETUP_ONEPASSWORD`, and no `op` is started

#### Scenario: Asked twice

- **WHEN** it runs twice within a minute in one terminal
- **THEN** 1Password asks for the fingerprint in each run
