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

The definition SHALL name `packages = "bun"`, for the wrangler the
lockfile fixes. Its apply SHALL then run, in order, at the index's
revision: `mkdir <scratch>/site`; `tar -xzf <files>/<archive> -C
<scratch>/site`; `bun x --bun wrangler deploy --assets <scratch>/site
--tag <version> --message <index>`; and the run that marks the deploy
finished. The site's Wrangler configuration names the Worker and its
domains. The apply SHALL stop at the first run that fails.

#### Scenario: A site deployed

- **WHEN** the version `0.2.0` of `site`, at index `sha256:<i2>`, whose file artifact `site.tar.gz` holds the built site, is applied with the checkout at the index's revision
- **THEN** `bun` is run with `install`, `--frozen-lockfile` and `--ignore-scripts`, `tar` unpacks `site.tar.gz` into a folder of the operation's own, and `bun` runs `x`, `--bun`, `wrangler`, `deploy`, `--assets` that folder, `--tag`, `0.2.0`, `--message` and `sha256:<i2>`, and then runs the script that marks the deploy finished, handed `sha256:<i2>`

#### Scenario: A lockfile that does not match

- **WHEN** the site's `bun.lock` does not fit its `package.json`
- **THEN** the apply is refused saying to run `bun install` and commit the lockfile, and neither `tar` nor wrangler is run

#### Scenario: A checkout at another revision

- **WHEN** the checkout's head is not the revision the index names
- **THEN** the apply is refused naming both revisions, and no version is deployed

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
failure of wrangler's SHALL be answered in its own words.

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

- **WHEN** `wrangler deployments status` exits 1 saying the Worker does not exist
- **THEN** current answers unreadable in Cloudflare's words, and the apply goes on to deploy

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
