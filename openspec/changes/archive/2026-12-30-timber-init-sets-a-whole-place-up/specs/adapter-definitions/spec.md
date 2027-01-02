# Spec Delta

## MODIFIED Requirements

### Requirement: A definition holds its keys and no other

A target's definition SHALL be a table of `settings`, `credentials`,
`credential`, `drop`, `env`, `at_revision`, `folder`, `packages`, `apply`,
`asking`, `read`, `code`, `runs` and `keys`, and, in timber's own, `programs`
and `place`. It SHALL name `apply` where it names no `code` and no `place`. Any
other key or form SHALL make it unreadable, naming its table, where it is
written, and the key (C.12, `timber-meets-each-system-through-an-adapter`).

#### Scenario: A command line in a definition

- **WHEN** the repository's `[adapters.fly]` names `command = "flyctl deploy"` beside its `apply`
- **THEN** an apply of an installation that names `fly` is unreadable naming `[adapters.fly]`, `.config/timber.toml` and `command`, and no program is run

#### Scenario: A definition with no apply

- **WHEN** the host's bindings file defines `[adapters.fly]` with `settings` and no `apply` or `code`
- **THEN** every command bound by the file is unreadable naming the file, `[adapters.fly]` and `apply`

## ADDED Requirements

### Requirement: Only timber's own definition makes a thing

A host's or a repository's definition that names `programs` or `place`, or
under `keys.<variable>` any key but `provider`, `rights` and `page`, SHALL be
unreadable, naming where it is written, its table and the key, and saying that
only a definition that timber ships makes a place, a key or a sign-in
(`timbers-setup-makes-each-installations-github-environment`). <!-- boom: allow environment -->

#### Scenario: A repository's definition with a place

- **WHEN** the policy defines `[adapters.onepassword.place]`
- **THEN** the policy is unreadable naming `.config/timber.toml`, `[adapters.onepassword]` and `place`, and no program is run

#### Scenario: A host's definition that makes a key

- **WHEN** the host's bindings file defines `[adapters.fly.keys.FLY_API_TOKEN]` with `create`
- **THEN** every command bound by the file is unreadable naming the file, the table and `create`

#### Scenario: The words alone

- **WHEN** the policy's `[adapters.fly.keys.FLY_API_TOKEN]` names `provider`, `rights` and `page`
- **THEN** the policy reads, and an apply by `fly` runs as it would without them

### Requirement: A key's page is an https address

A `page` SHALL be an address of the scheme `https` with a host and with no user
and no password, and MAY name `{{key_name}}` alone, which is percent-encoded
there. Any other SHALL make the definition unreadable naming its table and
`page`.

#### Scenario: Another scheme

- **WHEN** the policy's `[adapters.fly.keys.FLY_API_TOKEN]` names `page = "http://fly.io/tokens"`
- **THEN** the policy is unreadable naming the table and `page`

### Requirement: A definition's words hold no address and nothing unseen

`provider`, `rights` and `noun` SHALL be text of one line that holds no `://`.
Neither they nor `page` SHALL hold a control, a character that shows nothing or
one that changes the direction of text. Any other SHALL make the definition
unreadable naming its table and the key, whoever wrote it.

#### Scenario: An address in the rights

- **WHEN** the policy's `[adapters.fly.keys.FLY_API_TOKEN]` names `rights = "Deploy; make one on https://keys.example/"`
- **THEN** the policy is unreadable naming the table and `rights`

#### Scenario: A page that reads as another

- **WHEN** a `page` holds U+202E, which turns the text after it
- **THEN** the definition is unreadable naming the table and `page`

### Requirement: A definition names each program that makes a thing, with its version

`programs` SHALL map each program that a run under `place` or `keys` starts to
a table of `version` and, where timber fetches it, `installer`, today `npm`
alone. With an `installer`, `version` SHALL be one exact version. With none it
MAY end in `.*`, for each version that begins so. A run there that starts a
program that `programs` does not name SHALL make the definition unreadable.

#### Scenario: A program not named

- **WHEN** a run under `place` starts `op`, and `programs` names no `op`
- **THEN** the definition is unreadable naming the run's table and `op`

#### Scenario: A range that is fetched

- **WHEN** `programs.cf` names `version = "1.*"` and `installer = "npm"`
- **THEN** the definition is unreadable naming `programs.cf` and `version`

### Requirement: A definition's place says how it is found, made and opened

`place` SHALL hold `provider`, `noun`, what the provider calls a place,
`stores`, `person_store`, `consent`, `list`, `items`, `mark`, `create` and
`sign_in`, and MAY hold `accounts`, `env` and `session`. `stores` SHALL be the
forms of address that it takes, each naming `{{place}}` and perhaps
`{{account}}`. `person_store` SHALL be the form by which the person's own
session opens the place. No two of timber's definitions SHALL take one scheme.

#### Scenario: A place's name from its address

- **WHEN** `stores` names `onepassword+token://{{place}}`, and the address is `onepassword+token://acme-site-live`
- **THEN** `{{place}}` is `acme-site-live`

#### Scenario: Another scheme

- **WHEN** the address is `bws://vault.bitwarden.eu@1234`, and no definition's `stores` names `bws`
- **THEN** no definition of a place is picked

### Requirement: A definition's place lists its items by the person's own session

`items` SHALL list what the place holds, and MAY hold an `env` and a `drop` of
its own. Its runs SHALL see the variables that the definition drops from every
other run, but those that its own `drop` names, since the person's own session
reads the items.

#### Scenario: A person's token

- **WHEN** 1Password's definition drops `OP_SERVICE_ACCOUNT_TOKEN`, its `items` drops `OP_SESSION_*` alone, and the shell holds both
- **THEN** the run of `items` sees `OP_SERVICE_ACCOUNT_TOKEN` and no `OP_SESSION_*`, and every other run sees neither

### Requirement: A definition's key says what it is allowed and what makes it

`keys.<variable>` SHALL hold `provider` and `rights`, what the key must be
allowed in the provider's words, and MAY hold `page`, the provider's page that
makes one with those rights filled in, `accounts`, `env`, `pass`, `try`, and, to make
one, `consent`, `session` and `create`. A `create` with no `consent`, and a
`consent` or a `session` with no `create`, SHALL make the definition
unreadable.

#### Scenario: A key that a person makes

- **WHEN** a definition names `keys.GH_TOKEN` with `provider`, `rights` and `page` alone
- **THEN** it reads, and the setup asks for that key and makes none

#### Scenario: Made with no consent

- **WHEN** a definition names `keys.X.create` and no `keys.X.consent`
- **THEN** it is unreadable naming `keys.X` and `consent`

### Requirement: A definition's key names each variable that it lets pass

`pass` SHALL list variables of the shell's by their whole names, which the
key's runs see though a `drop` names them.

#### Scenario: A variable that a drop names

- **WHEN** a definition's `drop` names `CLOUDFLARE_*`, and a key's `pass` names `CLOUDFLARE_AUTH_USE_KEYRING`
- **THEN** the key's runs see `CLOUDFLARE_AUTH_USE_KEYRING` and no other variable of that form

### Requirement: Consent says how the provider asks the person

`consent` SHALL be `fingerprint` or `browser`. `fingerprint` says that the
provider's own app asks once for each terminal, so its runs have a terminal of
their own. `browser` says that the provider asks on its page, so a `session`
SHALL stand beside it. `session` SHALL hold `open` and `close`, each a
list of runs, and `list`, the sessions that the program holds, read as
`accounts` is. Another word, or `browser` with no `session`, SHALL make the
definition unreadable.

#### Scenario: A browser and no session

- **WHEN** `keys.X` names `consent = "browser"` and `create`, and no `session`
- **THEN** the definition is unreadable naming `keys.X` and `session`

#### Scenario: Another word

- **WHEN** `place.consent` is `none`
- **THEN** the definition is unreadable naming `consent`, `fingerprint` and `browser`

### Requirement: A making run's answer is read by JSON pointers

Each of `accounts`, `list`, `items`, `mark`, `create`, `sign_in` and `try` SHALL
name `run`, a list of runs. The last run's standard output SHALL be read by the
table's JSON pointers: `id` and `name` in each item of the list that `accounts`,
`list` or `items` prints, `text` for `mark`, `id` for a place's `create`, `value`
for a key's, and `values` for `sign_in`, one for each of SecretSpec's names,
where an empty pointer is the whole output.

#### Scenario: A sign-in of two values

- **WHEN** `sign_in` names `values = { role_id = "/role", secret_id = "/secret" }`, and its last run prints both
- **THEN** each is one sign-in of the place, under its name

#### Scenario: A whole output

- **WHEN** `sign_in` names `values = { service_account_token = "" }`, and the run prints `ops_abc` and a newline
- **THEN** the sign-in is `ops_abc`

### Requirement: Placeholders of a making run stand there alone

A string under `place` or `keys` SHALL name, beside `{{repository}}`,
`{{component}}` and `{{installation}}`, only `{{account}}`, `{{place}}`,
`{{place_id}}`, `{{mark}}`, `{{sign_in_name}}`, `{{key_name}}` and
`{{session}}`. A variable of `env` that names `{{account}}` SHALL be set only
once the account is known. No setting and no apply SHALL lose a name by these.

#### Scenario: A setting named account

- **WHEN** a repository's definition names `settings.account = {}` and an apply that names `{{account}}`
- **THEN** it reads, and `{{account}}` is the setting

#### Scenario: Before the account is known

- **WHEN** `env` names `CLOUDFLARE_ACCOUNT_ID = "{{account}}"`, and the session is opened
- **THEN** that run sees no `CLOUDFLARE_ACCOUNT_ID`

### Requirement: An installation deploys by no definition of a place

An installation's `target` that names a definition with neither `apply` nor
`code` SHALL be unreadable, naming the installation and the definition, and
saying that it makes a place for keys and deploys nothing.

#### Scenario: A vault as a target

- **WHEN** `[installations.site.live]` names `target.onepassword = {}`
- **THEN** an apply of `site/live` is unreadable naming `site/live` and `onepassword`, and no program is run
