# cloudflare-workers-adapter Specification

## Purpose
timber's own adapter for a site served by Cloudflare, `cloudflare_workers`:
a definition timber ships, with no code, which deploys a version's archive
of a site's static files to a Worker at the version's revision, the Worker
and its custom domains named by the site's Wrangler configuration.

## Requirements

### Requirement: timber ships the cloudflare_workers adapter that an installation names

timber SHALL ship a definition named `cloudflare_workers`, with no
code, read by the same reader as a host's or a repository's, and bound
on every host under that name. A host's or a repository's
`[adapters.cloudflare_workers]` SHALL stand over it
(`timber-ships-an-adapter-for-each-place-a-site-is-served@a68585b3d739`).

#### Scenario: The shipped definition reads

- **WHEN** timber's own `cloudflare_workers` definition is read
- **THEN** it reads with no refusal, names no code, applies at the version's revision, its settings `archive` and `folder`, its credentials handed by value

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

The adapter's apply SHALL run, in order, in the checkout at the revision
the verified index names: `bun install --frozen-lockfile`, so wrangler is
the version the site's lockfile fixes; `mkdir <scratch>/site`;
`tar -xzf <files>/<archive> -C <scratch>/site`; and `bun x --bun
wrangler deploy --assets <scratch>/site --tag <version> --message
<index>`. The Worker and its custom domains are those of the site's
Wrangler configuration at that revision. The apply SHALL stop at the
first run that fails.

#### Scenario: A site deployed

- **WHEN** the version `0.2.0` of `site`, at index `sha256:<i2>`, whose file artifact `site.tar.gz` holds the built site, is applied with the checkout at the index's revision
- **THEN** `bun` is run with `install` and `--frozen-lockfile`, `tar` unpacks `site.tar.gz` into a folder of the operation's own, and `bun` runs `x`, `--bun`, `wrangler`, `deploy`, `--assets` that folder, `--tag`, `0.2.0`, `--message` and `sha256:<i2>`

#### Scenario: A lockfile that does not match

- **WHEN** `bun install --frozen-lockfile` exits 1
- **THEN** the apply answers unreadable carrying bun's words, and neither `tar` nor wrangler is run

#### Scenario: A checkout at another revision

- **WHEN** the checkout's head is not the revision the index names
- **THEN** the apply is refused naming both revisions, and no program is run

### Requirement: No run of cloudflare_workers reads the host's own Cloudflare or Wrangler settings

Each run SHALL see no variable of the host's beginning `CLOUDFLARE_`,
`CF_` or `WRANGLER_`, SHALL see `XDG_CONFIG_HOME` inside the operation's
own folder and `WRANGLER_SEND_METRICS` set to `false`, so no login or
setting of the host's wrangler is read; a credential the installation
names is set after (`timber-keeps-no-credential`).

#### Scenario: A host signed in to Cloudflare

- **WHEN** timber runs with `CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_API_TOKEN` set, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }`
- **THEN** each run sees no `CLOUDFLARE_ACCOUNT_ID`, sees `CLOUDFLARE_API_TOKEN` set to the installation's credential `CLOUDFLARE_SITES`, and sees `WRANGLER_SEND_METRICS` set to `false`

### Requirement: The cloudflare_workers adapter reads nothing of what runs

The definition SHALL name no `read`. wrangler keeps the index as the
deployed version's message, which it answers only by the version's id, a
second call that a read's runs cannot make from the first's answer. So
current and report SHALL answer unreadable, saying the adapter reads
nothing of what runs, and every apply SHALL deploy.

#### Scenario: Current of a deployed site

- **WHEN** current is asked of an installation through `cloudflare_workers`
- **THEN** it answers unreadable saying the `cloudflare_workers` adapter reads nothing of what runs, and no program is run
