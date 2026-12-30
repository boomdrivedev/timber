# Spec Delta

## ADDED Requirements

### Requirement: The cloudflare_workers adapter says what its key must be allowed

For `CLOUDFLARE_API_TOKEN` the definition SHALL name the provider Cloudflare,
the right `Workers Scripts Write, on one account`, and Cloudflare's page that
makes an account's token with that right and the key's name filled in.

#### Scenario: The page

- **WHEN** the setup asks for the key of `site/live`
- **THEN** the page is on `https://dash.cloudflare.com/`, and its address holds `workers_scripts` with `edit` and the key's name, encoded

### Requirement: The cloudflare_workers adapter makes its key with that right alone

The definition SHALL make the key with Cloudflare's `cf`, at one exact version
that npm fetches: a token that the account owns, with the one permission
`Workers Scripts Write` on the one account that the person picked. It SHALL
take the token from the answer's `value`.

#### Scenario: A key made

- **WHEN** the person allows it in the browser, and Cloudflare answers one account
- **THEN** `cf accounts tokens create` is given one policy, with one permission group and that account as its one resource, and no output holds the token

#### Scenario: A person who may not make tokens

- **WHEN** Cloudflare refuses the token, since the person's role in the account may not make one
- **THEN** the setup says so in Cloudflare's words, closes its session, and asks for the key with its rights and its page

### Requirement: The cloudflare_workers adapter signs in under a profile of timber's

The definition's session SHALL be a named profile of `cf`, made with `cf auth
create` and ended with `cf auth delete`, and never the profile `default`, which
is the person's own. It SHALL ask for no scope but those that name the account,
make an account's token and write Workers scripts.

#### Scenario: The person's own profile

- **WHEN** the setup makes a key
- **THEN** no run is `cf auth login` or `cf auth logout`, and each run of `cf` that uses the session names timber's profile

### Requirement: The cloudflare_workers adapter tries its key on the account

The definition's `try` SHALL ask Cloudflare for the Workers scripts of the
account, with the key in `CLOUDFLARE_API_TOKEN` and no profile. It proves that
the key is known and reaches that account's scripts, and SHALL be said to prove
no more.

#### Scenario: A key of another account

- **WHEN** a pasted key reaches no Workers scripts on the account
- **THEN** it is not stored, and the setup says that Cloudflare refused it there

### Requirement: The making of cloudflare_workers' key is proven by hand

A test tagged `check-setup-cloudflare` SHALL make a key in the account that
`TIMBER_TOOLS_SETUP_CLOUDFLARE` names, try it, delete it, and end its session.
It SHALL ask Cloudflare for the name of the permission that the definition gives
by its id, and fail where `rights` does not begin with that name. It SHALL refuse
to run without the setting. No gate task SHALL run it
(`no-gate-check-needs-a-persons-sign-in`).

#### Scenario: Run without the setting

- **WHEN** `moon run command:setup-cloudflare` runs with the setting unset
- **THEN** it fails naming `TIMBER_TOOLS_SETUP_CLOUDFLARE`, and no `cf` is started

#### Scenario: Another permission under the id

- **WHEN** Cloudflare names the id `Workers Scripts Read`, and `rights` begins `Workers Scripts Write`
- **THEN** the test fails naming both, before it makes a key

### Requirement: The cloudflare_workers adapter's key is made with nothing of the shell's

Each run of `session`, `accounts` and `create` SHALL see no variable of the
shell's that begins `CLOUDFLARE_`, `CF_` or `WRANGLER_`, so `cf` uses timber's
profile and no token of the person's; but for `CLOUDFLARE_AUTH_USE_KEYRING`,
which holds no secret and says that `cf` keeps its sign-ins in the keychain. `try` SHALL see the key that it tries in
`CLOUDFLARE_API_TOKEN`, and no other token.

#### Scenario: A token in the shell, and a session

- **WHEN** the shell sets `CLOUDFLARE_API_TOKEN`, and the setup makes a key
- **THEN** no run that opens or closes the session, reads the accounts or makes the key sees it

#### Scenario: A person who keeps sign-ins in the keychain

- **WHEN** the shell sets `CLOUDFLARE_AUTH_USE_KEYRING` to `true`, and the setup makes a key
- **THEN** each run of `cf` sees it, so timber's session is in no plain file

#### Scenario: A token in the shell, and the new key

- **WHEN** the shell sets `CLOUDFLARE_API_TOKEN` to `old`, and the setup tries the new key `new`
- **THEN** the run sees `CLOUDFLARE_API_TOKEN` as `new`
