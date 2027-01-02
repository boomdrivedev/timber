# cloudflare-workers-adapter Specification

## Purpose
timber's own adapter for a site served by Cloudflare, `cloudflare_workers`:
a definition timber ships, with no code, which deploys a version's archive
of a site's static files to a Worker at the version's revision, the Worker
and its custom domains named by the site's Wrangler configuration, marks
the deploy finished, and reads the version the Worker runs from that mark.

## Requirements

### Requirement: timber ships the cloudflare_workers adapter that an installation names

timber SHALL ship a definition named `cloudflare_workers`, with no
code, read by the same reader as a host's or a repository's, and bound
on every host under that name. A host's or a repository's
`[adapters.cloudflare_workers]` SHALL stand over it
(`timber-ships-an-adapter-for-each-place-a-site-is-served@a68585b3d739`).

#### Scenario: The shipped definition reads

- **WHEN** timber's own `cloudflare_workers` definition is read
- **THEN** it reads with no refusal, names no code, applies at the version's revision, its settings `archive` and `folder`, its credentials handed by value, and it names a read

#### Scenario: An installation that names cloudflare_workers

- **WHEN** the repository's file names `[installations.site.live.target.cloudflare_workers]` with `folder = "site"`, and neither the host nor the repository defines `cloudflare_workers`
- **THEN** an apply of `live` runs timber's own `cloudflare_workers` definition

### Requirement: The cloudflare_workers adapter's settings

`folder` SHALL default to the checkout's root, `.`, and `archive` to
`<component>.tar.gz`, the version's file artifact that holds the site's
files at its root. Every run SHALL run in `folder`, where the site's
lockfile and its Wrangler configuration are. Credentials SHALL be handed
by value, each in the variable the installation names, such as
`CLOUDFLARE_API_TOKEN`.

#### Scenario: A site in a folder of its own

- **WHEN** an installation of the component `site` names `target.cloudflare_workers = { folder = "site" }`
- **THEN** every run runs in `site` of the checkout, and the archive is `site.tar.gz`

### Requirement: The cloudflare_workers adapter deploys the archive at the version's revision

The definition SHALL name `packages = "bun"`. Its apply SHALL then run, in order,
at the index's revision: the check that the packages hold a wrangler; `mkdir
<scratch>/site`; `tar -xzf <files>/<archive> -C <scratch>/site`; `bun x
--no-install --bun wrangler deploy --assets <scratch>/site --tag <version>
--message <index>`; and the run that marks the deploy finished. The site's Wrangler
configuration names the Worker and its domains. The apply SHALL stop at the first
run that fails.

#### Scenario: A site deployed

- **WHEN** the version `0.2.0` of `site`, at index `sha256:<i2>`, whose file artifact `site.tar.gz` holds the built site, is applied
- **THEN** `bun` is run with `install`, `--frozen-lockfile` and `--ignore-scripts`, `tar` unpacks `site.tar.gz` into a folder of the operation's own, and `bun` runs `x`, `--no-install`, `--bun`, `wrangler`, `deploy`, `--assets` that folder, `--tag`, `0.2.0`, `--message` and `sha256:<i2>`, and then runs the script that marks the deploy finished, handed `sha256:<i2>`

#### Scenario: A lockfile that does not match

- **WHEN** the site's `bun.lock` does not fit its `package.json`
- **THEN** the apply is refused saying to run `bun install` and commit the lockfile, and neither `tar` nor wrangler is run

#### Scenario: A checkout at another revision

- **WHEN** the checkout's head is not the revision the index names
- **THEN** the site goes out by the lockfile and the Wrangler configuration of the index's revision, and the checkout stays as it is

### Requirement: The cloudflare_workers adapter runs the wrangler of the lockfile alone

Each run of wrangler SHALL be `bun x --no-install --bun wrangler`, so none is
fetched. The first run of the apply and of the read SHALL look for wrangler among
the site's packages, from `folder` up to the repository's root. Where there is
none, it SHALL exit other than zero, saying to add wrangler to the site and to
publish a version of that commit, and no other run SHALL be made.

#### Scenario: A lockfile with no wrangler

- **WHEN** the site's lockfile names no wrangler, and the host's `PATH` holds one
- **THEN** the apply is refused saying to run `bun add --dev wrangler`, and no wrangler is run

### Requirement: The cloudflare_workers adapter builds nothing

The version's files are built and signed before a deploy, so an apply through
timber's own definition SHALL be refused where the Wrangler configuration that
`folder` has names a `build.command`, at its top or in an environment. The
refusal SHALL name the file and the key, before the first read and with no
credential handed to a program. A configuration that cannot be read, or that is
no file of the version's, SHALL be refused naming it.

#### Scenario: A build command in the settings

- **WHEN** `site/wrangler.jsonc` of the version's commit names `build = { command = "bun run build" }`
- **THEN** the apply is refused naming `site/wrangler.jsonc` and `build.command`, and neither `bun`, `mkdir` nor `tar` is run

#### Scenario: A configuration that a build tool made

- **WHEN** `.wrangler/deploy/config.json` in `folder` points to a configuration that names a build command
- **THEN** the apply is refused naming that configuration

#### Scenario: A configuration above the checkout

- **WHEN** neither `folder` nor a folder above it in the checkout holds a configuration, and one above the checkout does
- **THEN** the apply is refused naming that file

### Requirement: No run of cloudflare_workers reads the host's own Cloudflare or Wrangler settings

Each run SHALL see no variable of the host's beginning `CLOUDFLARE_`,
`CF_` or `WRANGLER_`, SHALL see `XDG_CONFIG_HOME` inside the operation's
own folder and `WRANGLER_SEND_METRICS` set to `false`, so no login or
setting of the host's wrangler is read; a credential the installation
names is set after (`timber-keeps-no-credential`).

#### Scenario: A host signed in to Cloudflare

- **WHEN** timber runs with `CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_API_TOKEN` set, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }`
- **THEN** each run but the install, which sees no token, sees no `CLOUDFLARE_ACCOUNT_ID`, sees `CLOUDFLARE_API_TOKEN` set to the installation's credential `CLOUDFLARE_SITES`, and sees `WRANGLER_SEND_METRICS` set to `false`

### Requirement: The cloudflare_workers adapter marks a deploy that finished

wrangler moves the traffic to a version before it attaches the site's
routes and custom domains. So, once `wrangler deploy` ends well, the
apply's last run, one script of `bun`, SHALL deploy the version that
takes all of the traffic once more, by its id at 100%, with the
deployment message `converged <index>`. It SHALL mark nothing, exit
other than zero and say why where the traffic is split, or where that
version's own message is not the index.

#### Scenario: A deploy that finished

- **WHEN** `wrangler deploy` exits 0, and the version `<id>`, whose message is `sha256:<i2>`, takes all of the traffic
- **THEN** the script runs `wrangler versions deploy <id>@100% --message "converged sha256:<i2>" --yes`, and the apply answers that it was applied

#### Scenario: A deploy that failed after the traffic moved

- **WHEN** `wrangler deploy` moves the traffic to the new version, and exits 1 attaching the custom domain
- **THEN** the apply answers unreadable carrying wrangler's words, and the deploy is not marked

#### Scenario: Another version takes the traffic

- **WHEN** `wrangler deploy` exits 0, and the version that takes all of the traffic has another message than the index
- **THEN** the apply answers unreadable naming that version and its message, and the deploy is not marked

### Requirement: The cloudflare_workers adapter reads the mark of the latest deployment

The site's packages are installed before the read too, so it runs the
wrangler the site's lockfile fixes where nothing was installed. The read
SHALL run one script of `bun`, which asks `wrangler
deployments status --json` once. It SHALL answer the index from a latest
deployment whose message is `converged <index>` and whose one version
takes 100% of the traffic, and that deployment's `created_on` as the
time it converged (`timber-meets-each-system-through-an-adapter@bf91dc200fd8`).

#### Scenario: Current of a deployed site

- **WHEN** the latest deployment's message is `converged sha256:<i2>`, its one version takes 100%, and it was created at `2026-12-22T21:09:00.5Z`
- **THEN** current answers `sha256:<i2>`, and report answers it converged at `2026-12-22T21:09:00.5Z`

#### Scenario: A folder where nothing is installed

- **WHEN** current is asked in a checkout whose site has no `node_modules`
- **THEN** the site's packages are installed from its lockfile, no install script is run, and the site's own wrangler is asked

#### Scenario: The index already runs

- **WHEN** an apply's index is the one the read answers
- **THEN** no version is deployed, and the apply exits 0

#### Scenario: A site applied

- **WHEN** an apply of a site ends well and its mark is read back
- **THEN** the apply exits 0, and its report is signed

### Requirement: The cloudflare_workers adapter never guesses what runs

Where the latest deployment has another message or none, or its traffic
is split, the read SHALL exit other than zero and say which on standard
error, so current and report answer unreadable and an apply deploys. A
failure of wrangler's SHALL be answered in its own words, cut to what matters,
but for a Worker that does not exist, where nothing is live.

#### Scenario: A deploy that did not finish is read

- **WHEN** the latest deployment's message is `sha256:<i2>`, with no mark
- **THEN** current answers unreadable naming that message, and the next apply deploys

#### Scenario: A deployment with no message

- **WHEN** the latest deployment, made in Cloudflare's dashboard, has no message
- **THEN** current answers unreadable saying the latest deployment has no message

#### Scenario: Split traffic

- **WHEN** the latest deployment's traffic is split between two versions
- **THEN** current answers unreadable naming each version and its percentage

#### Scenario: A Worker that does not exist

- **WHEN** `wrangler deployments status` exits 1 with Cloudflare's code for a Worker that the account does not hold, `[code: 10007]`
- **THEN** current and report answer absent, and the apply goes on to deploy

#### Scenario: A key or an account that Cloudflare does not take

- **WHEN** `wrangler deployments status` exits 1 with another code or with none, as for a key not taken, an account not reached or no network
- **THEN** current answers unreadable in wrangler's words, and never absent

### Requirement: The cloudflare_workers adapter's archive names one output

`archive` SHALL be a setting of the type `output`, the name of the one
output of the component whose file holds the site, by default
`<component>.tar.gz`. An apply SHALL read it as it reads each setting
that names an output (`installation-apply`).

#### Scenario: The archive is typed

- **WHEN** timber's own `cloudflare_workers` definition is read
- **THEN** its setting `archive` is of the type `output`, with a default, and `folder` is a string

#### Scenario: A path in place of a name

- **WHEN** an installation names `archive = "../site.tar.gz"`
- **THEN** apply answers unreadable naming the installation, `archive` and `../site.tar.gz`, and no program is run

#### Scenario: A version without the archive

- **WHEN** a version with no file of `site.tar.gz` is handed to the adapter for an installation of `site` that names no `archive`
- **THEN** its apply is refused naming `site.tar.gz` and the version, and `bun` is not run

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
which holds no secret and says that `cf` keeps its sign-ins in the keychain. The
key's `pass_env` names it, and what `cf` needs to open the browser. `try` SHALL see the key that it tries in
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
