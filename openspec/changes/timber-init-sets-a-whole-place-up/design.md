# Design

## Context

See proposal.md for why. The rules are
`timbers-setup-makes-each-installations-github-environment@e9c48f023f68`, <!-- boom: allow environment -->
`a-repository-names-once-where-its-deploys-keys-are@a75e1184e6d9` and
`timber-meets-each-system-through-an-adapter@f7b08d953a1b`.

What stands, and is taken over as it is:

- The setup reads each place through SecretSpec, asks for each key and sign-in
  hidden, makes the fingerprint key, and puts the sign-in and then the address
  where the deploy runs, on GitHub or in weir's store on this host.
- From its start the terminal shows nothing that is typed (`ae55e130f`).
- `timber init --key` says why it leaves the computer's own key out, but on an
  attached host.

Facts, read on 2026-12-30:

| fact | from |
|---|---|
| 1Password asks for a fingerprint once for each terminal, and then not for 10 minutes after each use | 1Password, "1Password app integration security" |
| `op service-account create --raw` prints the token alone, once; its vaults cannot be changed later | `op` 2.34.0's help; 1Password, "Get started with service accounts" |
| SecretSpec 0.22 opens `onepassword+token://` by the person's session where it is given no token, and hands `op` an account only from `onepassword://<account>@<vault>` | its source, `provider/onepassword.rs` |
| `cf` files its keychain entry by the profile's name, whatever folder its settings are in | `cf` 1.4.0's source |
| `cf auth login` and `cf auth logout` take no profile; `cf auth create` and `cf auth delete` do, and the second revokes the sign-in at Cloudflare | the same, and its help |
| `cf`'s own login asks for the scope `account_api_tokens:create` | the same |
| a token that the account owns can be made at a page whose address holds its rights | Cloudflare, "API token template URLs" |

## Goals / Non-Goals

**Goals:**

- A second provider is a definition in TOML, with no code.
- A run cut off at any point is finished by the next, with no sign-in left.
- A second run starts no provider's program.

**Non-Goals:**

- A definition of a host's or a repository's that makes a thing.
- Proof that a key has each right that it needs. The first deploy finds that.

## Decisions

### 1. The keys of a definition that makes a thing

The plain form first. An adapter that makes a **place** has the table `place`.
An adapter that deploys can say, for each variable that its key goes in, how to
get that key, under `keys.<variable>`. `programs` says which program runs, and
at which version.

#### 1Password: a place and its sign-in

```toml
# timber's own onepassword adapter: a vault for an installation's keys, and a
# service account that reads that vault alone.

[adapters.onepassword]
drop = ["OP_*"]

[adapters.onepassword.programs]
op = { version = "2.*" }

[adapters.onepassword.place]
provider = "1Password"
word = "vault"
stores = [
  "onepassword+token://{{place}}",
  "onepassword://{{account}}@{{place}}",
  "onepassword://{{place}}",
]
person_store = "onepassword://{{account}}@{{place}}"
consent = "fingerprint"
env = { OP_BIOMETRIC_UNLOCK_ENABLED = "true" }

[adapters.onepassword.place.accounts]
run = [["op", "account", "list", "--format=json"]]
id = "/account_uuid"
name = "/url"

[adapters.onepassword.place.listing]
run = [["op", "vault", "list", "--account", "{{account}}", "--format=json"]]
id = "/id"
name = "/name"

[adapters.onepassword.place.mark]
run = [["op", "vault", "get", "{{place_id}}", "--account", "{{account}}", "--format=json"]]
text = "/description"

[adapters.onepassword.place.creation]
run = [["op", "vault", "create", "{{place}}", "--description", "{{mark}}", "--account", "{{account}}", "--format=json"]]
id = "/id"

[adapters.onepassword.place.sign_in]
run = [["op", "service-account", "create", "{{sign_in_name}}", "--vault", "{{place}}:read_items", "--account", "{{account}}", "--raw"]]
values = { service_account_token = "" }
```

#### Cloudflare: a key, beside the adapter's `apply`

```toml
[adapters.cloudflare_workers.programs]
cf = { version = "1.4.0", installer = "npm" }

[adapters.cloudflare_workers.keys.CLOUDFLARE_API_TOKEN]
provider = "Cloudflare"
rights = "Workers Scripts Write, on one account"
page = "https://dash.cloudflare.com/?to=/:account/api-tokens&permissionGroupKeys=%5B%7B%22key%22%3A%22workers_scripts%22%2C%22type%22%3A%22edit%22%7D%5D&name={{key_name}}"
consent = "browser"
env = { CLOUDFLARE_ACCOUNT_ID = "{{account}}" }

[adapters.cloudflare_workers.keys.CLOUDFLARE_API_TOKEN.session]
opening = [["cf", "auth", "create", "{{session}}", "--scopes", "account:read", "account_api_tokens:create", "workers-scripts.write"]]
closing = [["cf", "auth", "delete", "{{session}}"]]

[adapters.cloudflare_workers.keys.CLOUDFLARE_API_TOKEN.accounts]
run = [["cf", "accounts", "list", "--profile", "{{session}}"]]
id = "/id"
name = "/name"

[adapters.cloudflare_workers.keys.CLOUDFLARE_API_TOKEN.creation]
run = [[
  "cf", "accounts", "tokens", "create",
  "--profile", "{{session}}",
  "--name", "{{key_name}}",
  "--policies",
  '[{"effect":"allow","permission_groups":[{"id":"e086da7e2179491d91ee5f35b3ca210a"}],"resources":{"com.cloudflare.api.account.{{account}}":"*"}}]',
]]
value = "/value"

[adapters.cloudflare_workers.keys.CLOUDFLARE_API_TOKEN.trial]
run = [["cf", "workers", "scripts", "search"]]
```

#### What each new key says

| key | what it says |
|---|---|
| `programs.<name>` | a program that a making run starts: its `version`, exact or ending in `.*`, and the `installer` that fetches it, where one does |
| `place` | the adapter makes a place for keys |
| `keys.<variable>` | the key that an installation hands in that variable |
| `provider` | the provider's name, as a person reads it |
| `word` | the provider's own word for a place, such as vault |
| `stores` | the forms of `[secrets] store` that the definition takes |
| `person_store` | the address by which the person's own session opens the place |
| `rights` | what the key must be allowed, in the provider's words |
| `page` | the provider's page that makes the key, with its rights filled in |
| `consent` | how the provider asks the person: `fingerprint` or `browser` |
| `session` | timber's own sign-in with the provider: `opening` and `closing` |
| `accounts` | the accounts that the person has there |
| `listing` | the places that the account has |
| `mark` | where the place says who made it |
| `creation` | what makes the place, or the key |
| `sign_in` | what makes the sign-in, and under `values` each of SecretSpec's names for it |
| `trial` | a first use of the key, before it is kept |

`run`, `env`, `drop`, and a JSON pointer as a value have the meaning that they
have in a definition today. A pointer of `accounts` and of `listing` is read in
each item of a list, and every other in the whole answer.

What timber fills: `{{account}}`, `{{place}}`, `{{place_id}}`, `{{mark}}`,
`{{sign_in_name}}`, `{{key_name}}` and `{{session}}`. In `page` each is
percent-encoded.

A second agent argued these keys against the code, the rules and two further
providers before they stood here. Not taken, for each:

- `sign_in` and `sign_out` for the session. `sign_in` is already what opens a
  place, in `[secrets]` and in `place`.
- `program` for one run, as a tell has it. A sign-in of HashiCorp Vault needs
  several runs, and `run` is the form that `read` has.
- `addresses`. An installation's `address` is where it is served.
- `tools` and `package`. A tool is what an integration tells, and `packages`
  names an installer.
- `check`. It is what `require` asks for, and a command.
- `own_terminal = true`. It says what timber does and not why. `consent` says
  who asks, and a definition without it can make nothing.
- `creation.id` for a key. `{{key_name}}` names it at the provider.

### 2. How the provider is made to ask

Each `consent` has one means, and a definition that has neither makes nothing.

- **`fingerprint`.** 1Password asks once for each terminal. So all the runs of
  one place share one new pseudo-terminal, as their controlling terminal, with
  their output on pipes, and 1Password asks once there though the person used
  `op` a minute before. `OP_BIOMETRIC_UNLOCK_ENABLED` keeps `op` from a
  password that it would ask on a terminal that no one sees. Each run has five
  minutes, at which it is ended. SecretSpec's own `op` runs in timber's
  terminal, where 1Password may ask a second time.
- **`browser`.** The session's `opening` has timber's terminal, and Cloudflare
  shows its consent page.

Not taken: `op signout` before the runs. 1Password does not say that it ends
the app's yes, and it would end the person's own session.

### 3. The order of one run

1. Close each session that an earlier run left (decision 5).
2. For each installation, as today: check its names, read where it runs, and
   read its place through SecretSpec.
3. Where the place cannot be read, or its sign-in is missing, and a definition
   takes the address: in a terminal, pick the account and read `listing` and
   `mark`. This is the first moment that 1Password asks. Nothing is written.
4. List all that is missing and can be made, and ask once.
5. Make each place. Then make each key that the provider can make, all of one
   provider's in one session, try it and store it. Then ask for each other key.
6. Make the fingerprint key, the place on GitHub, the sign-in and the address,
   in the order that stands today.
7. Say what was made.

A run that finds all there never reaches step 3, so it starts no making
program. An installation that shares a place shares what was made for it.

```console
$ timber init
site/live lacks:
  the vault acme-site-live, in 1Password at acme.1password.com
  CLOUDFLARE_KEY, a key of Cloudflare's: Workers Scripts Write, on one account
  a sign-in for this computer, which reads that vault alone
make them? [y/N] y
your browser opens Cloudflare: allow it there
made the vault acme-site-live, in 1Password at acme.1password.com
made CLOUDFLARE_KEY for site/live, in Cloudflare's account Acme
made a sign-in for this computer to acme-site-live
site/live is run by the kind timber/apply: its place holds 1 of 1 key, and its sign-in is in this host's weir store
```

### 4. What a person's no leads to

A no leads to the asks that stand today, now with the rights and the page. So
"make it or paste one" is one question for the run, and not one for each key.
A person who wants to paste one key alone answers no, and the next run offers
the rest again.

Not taken: a choice for each key. With five installations it is ten questions.

### 5. A session that was cut off

Before `opening`, timber writes a record in its state folder: the adapter, the
variable and the session's name, `timber-init`, with no secret. It removes the
record once `closing` ends well. The record is locked while its run lives, so a
second `timber init` waits for it and never closes a session in use. `cf auth
delete` fails for a profile that does not exist, so a record whose `opening`
never finished would fail to close for good: timber then opens nothing, says so,
and the person's own `cf auth delete timber-init` or a finished `opening` under
the same name mends it. To keep that rare, the record says whether `opening`
ended, and one that did not is closed and dropped whatever `closing` answers.

### 6. Values

A making run's standard output goes to a pipe and into `Hidden`, which is wiped
as it drops. Its standard error is kept apart and searched for the value, plain
and in JSON's escapes, before any word of it is said, as `profiles/sent.rs`
does for a request.

### 7. Where the code goes

| part | place |
|---|---|
| the new keys in the list that the policy's reader holds, refused there in words of their own | `timber-verify`, `policy/keys.rs`, `policy/integrations.rs` |
| the reader of `programs`, `place` and `keys` | `timber-command`, a new `profiles/target/adapter/making.rs` beside `definition.rs` |
| the 1Password definition | `profiles/target/adapter/onepassword.toml` |
| the runs: the programs, the terminal, the pointers, the values | a new `profiles/setup/making/` behind a trait `Maker`, faked as `Forge` is |
| the order and the words | `commands/init/setup.rs`, with the list and the question in a module of its own |

The core stays as it is: it names no outside system and asks for no key.
timber's code names neither 1Password nor Cloudflare outside the two files in
TOML and their tests.

### 8. The sign-in from standard input

`timber init --sign-in-stdin <component>/<installation>`: one line for each name
of `sign_in`. It replaces one that stands, since a person who pipes one means
it. A flag that names the installation keeps one sign-in from going to a place
that it does not open.

Not taken: a sign-in read from standard input wherever it is no terminal. A run
in a job would wait for it, or take what it was never meant to read.

### 9. A computer with no sign-in to GitHub

The setup reads GitHub's places whenever the remote is on GitHub, for one that
no installation needs. With no installation there, an unread answer becomes a
line and no exit code. It stays unreadable where an installation runs there.

## Risks / Trade-offs

- [Cloudflare's own command may refuse to make an account's token by its login.
  Its issue 616 left that open, though its login asks for the scope] → the
  hand-run test comes before the definition is done; where it fails, the
  definition keeps `provider`, `rights`, `page` and `trial`, and the setup asks.
- [`op vault list` shows only the vaults that the person may see] → a vault of
  another's with the same name can stand beside timber's. Each then has its own
  id, and the setup reads the mark by id.
- [npm fetches `cf` at one version, and the packages below it by range] → the
  runs start in an empty folder, with install scripts off. The version is moved
  only with the hand-run test.
- [Cloudflare's page or command changes] → the making fails, and the setup asks
  for the key as it does today.
- [A person whose role may not make tokens or service accounts] → the provider
  refuses, and the setup asks, with the provider's words.
- [Two fingerprints in one run] → accepted: each is 1Password's own.

## Migration Plan

Nothing stored or signed changes its form. A place that a person made stays as
it is: it has no mark, so its sign-in is asked for as today. A policy or a
bindings file that names `programs`, `place` or `keys` in an adapter is
unreadable today, and stays so with other words.
