# adapter-definitions Specification

## Purpose
An adapter definition: a table of TOML that tells timber which programs
an installation's apply runs and how it reads what runs, from timber's
own, the host's or the repository's definitions, so that an installation
names an adapter and its settings and never a command line.

## Requirements

### Requirement: A definition holds its keys and no other

A target's definition SHALL be a table of `settings`, `credentials`,
`credential`, `pass_env`, `env`, `at_revision`, `folder`, `state`, `packages`, `apply`,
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

### Requirement: The apply is a list of runs

`apply` SHALL be a non-empty list of runs, each a non-empty list of
strings: the program, found on `PATH`, and its arguments, each one
argument as written once its placeholders are filled. No run SHALL pass
through a shell.

#### Scenario: An apply of no runs

- **WHEN** a definition names `apply = []`
- **THEN** the definition is unreadable naming `apply`

#### Scenario: An argument that holds a space

- **WHEN** a run is `["tool", "--note", "{{note}}"]` and the installation gives `note = "two words"`
- **THEN** the program `tool` is given two arguments, `--note` and `two words`

### Requirement: A definition's settings are named, each required or given a default

`settings` SHALL map each setting's name to a table holding at most
`type` and `default`, a value of the setting's type. A setting with no
default SHALL be required. A default of a string or an output MAY name
`{{component}}` and `{{installation}}`. A setting named `credentials` or `credential`, one
whose table holds any other key, or a default of another type SHALL make
the definition unreadable naming it.

#### Scenario: A default from the component

- **WHEN** a definition names `settings.stack = { default = "{{component}}" }`, and an installation of the component `control-plane` gives no `stack`
- **THEN** the setting `stack` is `control-plane`

#### Scenario: A setting named credentials

- **WHEN** a definition names `settings.credentials = {}`
- **THEN** the definition is unreadable naming `settings.credentials`

#### Scenario: A default of another type

- **WHEN** a definition names `settings.draft = { type = "boolean", default = "no" }`
- **THEN** the definition is unreadable naming `settings.draft`

#### Scenario: An output's default from the component

- **WHEN** a definition names `settings.archive = { type = "output", default = "{{component}}.tar.gz" }`, and an installation of the component `site` gives no `archive`
- **THEN** the setting `archive` names the output `site.tar.gz`

### Requirement: An installation's target table gives the definition's settings and no other

An installation's table under `target.<adapter>` SHALL hold the
definition's settings, each of its type, and `credentials`, or
`credential` where the definition names one. A key the definition does
not name, a setting of another type, or a required setting left out
SHALL answer desired, current and apply unreadable, naming the
installation and the key, and no program SHALL be run (45).

#### Scenario: A key the adapter does not read

- **WHEN** an installation's `target.alchemy` names `stage = "production"` and `region = "eu"`
- **THEN** desired, current and apply answer unreadable naming the installation and `region`, and no program is run

#### Scenario: A required setting left out

- **WHEN** an installation's `target.alchemy` names no `stage`
- **THEN** apply answers unreadable naming the installation and `stage`, and no program is run

### Requirement: Placeholders name the settings and what timber gives

A string of a run, of `env` or of `folder` SHALL name `{{<setting>}}`,
`{{component}}`, `{{installation}}`, `{{scratch}}`, an empty folder of
the operation's own, and `{{repository}}`, `{{repository_owner}}` and
`{{repository_name}}`; an apply's run and `env` SHALL also name
`{{index}}`, `{{version}}`, `{{tag}}`, `{{files}}`, `{{notes}}` and
`{{at}}`, and a role of `runs` those its code fills in it. Any other
placeholder SHALL make the definition unreadable naming it.

#### Scenario: A placeholder that names nothing

- **WHEN** a definition's apply names `{{region}}`, and `settings` names no `region`
- **THEN** the definition is unreadable naming `{{region}}`

#### Scenario: The version in an apply's run

- **WHEN** a definition's apply names `["tool", "--version", "{{version}}"]`, and the version `1.2.0` is applied
- **THEN** `tool` is given `--version` and `1.2.0`

### Requirement: A run is named the installation's channel

`{{channel}}` SHALL be the channel that the installation follows, a branch's own
where it follows a pattern, in a run, `env` and `folder`, and in a string setting
of the installation's table. Each run SHALL see it as `TIMBER_CHANNEL`. A
definition's own setting named `channel` SHALL win over the placeholder
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: An address for each bolt

- **WHEN** `preview` follows `alpha/*` with `path = "previews/{{channel}}"`, and is applied for `bolt/x`
- **THEN** `{{path}}` fills to `previews/alpha/x`, and each run sees `TIMBER_CHANNEL=alpha/x`

### Requirement: A run is named the channel in a form that holds no slash

`{{channel_slug}}` and `TIMBER_CHANNEL_SLUG` SHALL be given where `{{channel}}`
and `TIMBER_CHANNEL` are: the channel in small letters, digits and dashes, at
most 40 characters, its first `/` a dash. Where anything else of the name is
changed or cut, or the name ends as such a hash does, the slug SHALL end in a
dash and the first 8 hex digits of the name's SHA-256
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: A plain channel

- **WHEN** an installation follows `beta`, or `preview` is applied for `bolt/reads-its-store`
- **THEN** `{{channel_slug}}` fills to `beta`, or to `alpha-reads-its-store`

#### Scenario: Two names that read alike

- **WHEN** the channels are `alpha/a/b` and `alpha/a-b`
- **THEN** the slugs are `alpha-a-b-f35feb49` and `alpha-a-b`

#### Scenario: Names too long to keep

- **WHEN** two channels of 60 characters differ in the last one alone
- **THEN** each slug has at most 40 characters, and the two differ

### Requirement: An apply's placeholders name the verified version

In an apply, `{{index}}` SHALL be the verified index's digest,
`{{version}}` its version, `{{tag}}` its tag, `{{files}}` the folder of
its files, and `{{at}}` the moment the apply's first run starts, in
RFC 3339 in UTC to the second, from the host's clock, the same in every
run of the apply (90).

#### Scenario: One moment for every run

- **WHEN** an apply of two runs starts its first run at `2026-12-08T10:00:00Z`, and its second a minute later
- **THEN** both runs see `TIMBER_AT` `2026-12-08T10:00:00Z`

### Requirement: A read knows no version

A read's runs, a role its code runs outside an apply, and `folder` SHALL
name no placeholder of the version, `{{index}}`, `{{version}}`,
`{{tag}}`, `{{files}}`, `{{notes}}` or `{{at}}`, since the core asks
current before it judges the head's claims; one that names one SHALL
make the definition unreadable naming the placeholder and `read`, the
role or `folder` (42, `a-reconciler-verifies-before-every-apply`).

#### Scenario: A read that names the files

- **WHEN** a definition's `read.run` names `{{files}}`
- **THEN** the definition is unreadable naming `{{files}}` and `read`

#### Scenario: A role run outside an apply that names the tag

- **WHEN** a definition names `code = "github_release"`, and its role `latest` names `{{tag}}`
- **THEN** the definition is unreadable naming `{{tag}}` and `latest`

### Requirement: The read names its runs and where its answer holds what runs

`read` SHALL be a table of `run`, a non-empty list of runs, and `index`
and `at`, each a JSON pointer, all three required, beside `move`, which may be left out. The last run's
standard output SHALL hold the answer, one JSON document: `index` points at
the digest the installation runs, and `at` at the time it converged, as
text (89, 91).

#### Scenario: A read with no time

- **WHEN** a definition's `read` names `run` and `index` and no `at`
- **THEN** the definition is unreadable naming `read` and `at`

### Requirement: A read's answer is the last document that it prints

The answer SHALL be the last whole JSON document that begins at a line's first
character and ends with a line, and what stands around it SHALL count as the
program's words. An output that holds no such document, or whose last one holds
nothing at a pointer, SHALL be unreadable with what was printed, each key that
timber read hidden and at most 500 characters of it.

#### Scenario: A program that speaks before its answer

- **WHEN** the read's last run prints `Refreshing credentials` on a line and then the document that holds `index` and `at`
- **THEN** current answers the digest at `index` of that document

#### Scenario: A program that prints words alone

- **WHEN** the read's last run prints `Error: no stage` and exits 0
- **THEN** current answers unreadable, saying that it printed no JSON document and `Error: no stage`

#### Scenario: A last document that is no record

- **WHEN** the read's last run prints a document that holds `index`, and then `{"url": "https://app.example.com"}`
- **THEN** current answers unreadable, naming the pointer and what the last document holds

### Requirement: The read may say which move the tool last took

`read` MAY hold `move`, a JSON pointer to the move that the deploy tool last took,
by the SHA-256 of its signed payload. An answer that holds nothing or `null` there
SHALL say that it took none, and one that holds no digest SHALL be unreadable.
timber SHALL ask it before an apply's proof is gathered (`version-proof`), and
SHALL judge nothing by it.

#### Scenario: A tool with a memory

- **WHEN** a definition names `move = "/timber/move"`, and the read's last run prints a digest there
- **THEN** the proof of the next apply goes back to that move

#### Scenario: A definition that names none

- **WHEN** a definition's `read` holds no `move`
- **THEN** the read is not run for it

### Requirement: The definition says how its credentials are handed

`credentials` SHALL be `path` or `value`. With it, an installation's
`credentials` SHALL map variables to SecretSpec names, or, where the
definition names `credential`, the installation's `credential` SHALL
name one (`installation-credentials`). `path` hands the path of a file
in memory that holds the credential alone, gone when the operation ends.
`value` hands the text, its trailing whitespace trimmed. Each SHALL
reach the operation's own runs alone (`timber-keeps-no-credential`).

#### Scenario: A credential by its path

- **WHEN** a definition names `credentials = "path"`, an installation names `credentials = { AWS_SHARED_CREDENTIALS_FILE = "NETWORK_STAGING" }`, and the installation's store holds `NETWORK_STAGING`
- **THEN** each run is given `AWS_SHARED_CREDENTIALS_FILE` set to the path of a file that holds the credential byte for byte and is on no disk, and no file is at that path once the operation ends

#### Scenario: A credential by its value

- **WHEN** a definition names `credentials = "value"`, an installation names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`, and the store holds the token and a newline
- **THEN** each run of the operation is given `CLOUDFLARE_API_TOKEN` set to the token without the newline, and the token is in no argument and no answer

#### Scenario: Credentials an adapter does not take

- **WHEN** a definition names no `credentials`, and an installation's table names `credentials`
- **THEN** desired, current and apply answer unreadable naming the installation and `credentials`

### Requirement: A credential's variable is the installation's own

A variable an installation's `credentials` names SHALL NOT be `PATH`,
`HOME` or `TMPDIR`, one the definition's `env` sets, or one beginning
`TIMBER_`. One that is SHALL answer desired, current and apply
unreadable, naming the installation and the variable.

#### Scenario: A credential in PATH

- **WHEN** an installation names `credentials = { PATH = "CF_PRODUCTION" }`
- **THEN** apply answers unreadable naming the installation and `PATH`, and no program is run

### Requirement: A run sees a few of the host's variables and those that are named

Of the host's variables a run SHALL see `PATH`, `HOME`, `TMPDIR`, those of the
locale, of certificates and of a proxy, as timber's reference lists them, and
those that `pass_env` of the installation's own table names, and no other. This
SHALL hold for its installer, its runs and each read, for each adapter, whoever
defines it, and whichever branch wrote the version (`an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@bebb593f4dac`).

#### Scenario: A variable that nobody named

- **WHEN** timber runs with `FLY_REGION`, `SITE_REGION` and `HTTPS_PROXY` set, the definition names `pass_env = ["FLY_REGION"]`, and the installation names none
- **THEN** each run sees `HTTPS_PROXY` and `PATH`, and neither `FLY_REGION` nor `SITE_REGION`

#### Scenario: A variable that an installation names

- **WHEN** the table of `production` names `pass_env = ["SITE_REGION"]`, and that of `staging` names none
- **THEN** each run of `production` sees `SITE_REGION`, and no run of `staging` does

### Requirement: A run sees where a setup keeps its tools

A run SHALL see, unnamed, `PROTO_HOME`, the folder in which the setup `proto` keeps
its tools, and `PROTO_BUILTIN_REGISTRY_NAMESPACE`, by which proto finds its plugins
there. It SHALL see no other variable of a setup's: `nix` and `devenv` give their
tools on `PATH`, and `DEVENV_ROOT` names the checkout. With the few alone, a deploy
SHALL find the tools of each setup that timber's action installs.

#### Scenario: A proto folder of the run's own

- **WHEN** a job's `PROTO_HOME` names a folder of that run's, the program is started by proto from there, and nobody names the variable
- **THEN** the deploy finds the program, and timber says nothing of `PROTO_HOME`

#### Scenario: Each setup

- **WHEN** a site is deployed with nothing but the few set, and with the tools of `proto`, of `nix` or of `devenv` in a folder of the run's own
- **THEN** its deploy finds that setup's tool

#### Scenario: A version that a variable gives proto

- **WHEN** `PROTO_BUN_VERSION` is set where timber runs
- **THEN** no run sees it, and proto takes the version that the commit's `.prototools` pins

### Requirement: pass_env names whole variables

`pass_env` SHALL be a list of variables, each by its whole name, in a definition,
in each installation's table and in an integration's that names it for a tell. A prefix ending `*`, a name beginning
`TIMBER_` and a value that is no list of strings SHALL be unreadable. A
definition that names `drop` SHALL be unreadable, saying to write `pass_env`.

#### Scenario: A definition that still names drop

- **WHEN** the repository's `[adapters.fly]` names `drop = ["FLY_*"]`
- **THEN** it is unreadable naming `[adapters.fly]`, `drop` and `pass_env`, and no program is run

#### Scenario: A prefix

- **WHEN** an installation names `pass_env = ["AWS_*"]`
- **THEN** its apply is unreadable naming `pass_env` and `AWS_*`, and no program is run

### Requirement: What timber sets for a run stands over the host's

Beside the host's variables each run SHALL see the definition's `env`, then the
installation's credentials, and, for an apply's run, `TIMBER_INDEX`,
`TIMBER_VERSION`, `TIMBER_TAG`, `TIMBER_FILES` and `TIMBER_AT`, set to the values
of their placeholders, and `TIMBER_PROOF`. No run SHALL see a `TIMBER_` variable
of the host's, nor one named as a credential of the installation (118,
`timber-keeps-no-credential`).

#### Scenario: A setting that the definition gives

- **WHEN** a definition names `env = { ALCHEMY_HOME = "{{scratch}}" }`, and timber runs with `ALCHEMY_HOME` set
- **THEN** `ALCHEMY_HOME` of each run is the operation's own empty folder

#### Scenario: The version in an apply's variables

- **WHEN** the version `1.2.0` of the component `web`, at index `i2`, is applied
- **THEN** each run of the apply sees `TIMBER_INDEX` `i2`, `TIMBER_VERSION` `1.2.0` and `TIMBER_TAG` `web-v1.2.0`, and no run of the read sees any of them

#### Scenario: A credential of the job's own variables

- **WHEN** a job's own variables hold `CF_PRODUCTION`, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`
- **THEN** each run sees `CLOUDFLARE_API_TOKEN` and no `CF_PRODUCTION`

### Requirement: A definition's pass_env asks and passes nothing

A definition serves each installation of its adapter, live or a preview. So a
name in its `pass_env` SHALL pass no variable to a run, whatever it is and
whoever wrote the definition: it says what the adapter's programs may need, which
an installation then names. For a version that a bolt wrote, the name of a
credential of the policy's SHALL NOT pass by the installation's table either.

#### Scenario: Another installation's key

- **WHEN** `flake` names `credentials = { TOKEN = "FLAKE_RELEASES" }`, that variable, `GITHUB_TOKEN` and `AWS_PROFILE` are set, and the preview of `bolt/x` is applied through the repository's own definition
- **THEN** its runs see none of the three

#### Scenario: Five names of a definition's

- **WHEN** `[adapters.folder]` names five variables in `pass_env`, `ACME_MADE_UP` among them, each is set, and `live` and `preview` deploy by it
- **THEN** neither the runs of `live` nor those of `preview` see any of them

#### Scenario: One that the preview's table names

- **WHEN** the table of `preview` names `pass_env = ["ACME_MADE_UP"]` too
- **THEN** the runs of a bolt's version on `preview` see that one, and none of the other four

### Requirement: timber says what it held back from a deploy's program

Where a definition names variables that are set and that the installation's table
does not name, the apply SHALL say so in one line, on standard error once its programs
ended well, and in its answer where one fails. The line SHALL name each, never its
value, and `pass_env` of the installation's own table as where to name it. One
that `env` or a credential sets, or, for a bolt's version, a credential's name
in the policy, SHALL NOT be in it.

#### Scenario: Two held back

- **WHEN** `[adapters.folder]` names `AWS_ROLE_ARN`, `ACME_MADE_UP` and `AWS_PROFILE`, the first two are set, and `site/preview` is applied for `bolt/x`
- **THEN** standard error holds one line that names the two, `pass_env` and `[installations.site.preview.target.folder]`, and no `AWS_PROFILE`

### Requirement: What each terminal sets is held back with no word

The line SHALL stand only where a variable can matter to a deploy. So one that each
terminal or login sets SHALL NOT be in it, whoever names it in a definition: `TERM`,
`COLORTERM`, `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `NO_COLOR`, `FORCE_COLOR`,
`USER`, `LOGNAME` and `SHELL`. No definition that timber ships and that deploys SHALL
name `CI`, which each job sets. An installation MAY name each of them.

#### Scenario: A deploy from a terminal

- **WHEN** `live` is applied through `cloudflare_workers` where `TERM` and `USER` alone are set of what it names
- **THEN** timber says nothing of what it held back

### Requirement: A deploy's program that fails is answered with pass_env beside it

Where a program of an apply, its installer among them, ran and failed, the answer
SHALL hold after the program's words, unchanged, one line of timber's that names
`pass_env` and the address of the reference on what a run sees. It SHALL claim no
cause. This SHALL hold for each adapter, `clan` and `dash0` among them.

#### Scenario: A deploy that fails

- **WHEN** a run of an apply exits 1 printing `no such stage`
- **THEN** the answer holds `no such stage`, then one line with `pass_env` and `https://timber.dev/guides/integrations/targets/#what-a-run-sees`

### Requirement: A read that fails names what was held back

Where a program of a read ran and failed, and a variable was held back from it, the
answer SHALL hold after the program's words the line that names each and where to
name it, as an apply's does. Where none was, it SHALL hold no such line.

#### Scenario: A read with no profile

- **WHEN** `[adapters.folder]` names `AWS_PROFILE`, it is set, the installation does not name it, and the read exits 1 printing `no such stage`
- **THEN** the answer holds `no such stage`, then a line that names `AWS_PROFILE` and `pass_env`

### Requirement: A repository's own program that fails is answered with what its folder holds

Where a program of the repository's own definition fails in the version's folder, or
a script there cannot start, in an apply or a read of it, the answer SHALL hold after
the program's words one line that says what the folder holds: what git tracks alone,
and so no file that git ignores. Where the definition names no `packages`, the line
SHALL name `packages = "bun"`. It SHALL claim no cause.

#### Scenario: A file that git ignores

- **WHEN** the program of `[adapters.fly]` reads `.env`, which git ignores, and exits 1 printing `no .env here`
- **THEN** the answer holds `no .env here`, then the line that says that no file that git ignores is in the folder

#### Scenario: A program that no PATH has

- **WHEN** the definition's program is `flyctl`, and the host has none
- **THEN** the answer says that it cannot start, and nothing of the folder

### Requirement: Each of timber's own adapters names what it may need

Each definition that timber ships SHALL name in `pass_env` each variable of the
host's that its programs may need beside the few, so timber can say what it held
back: `alchemy` those of AWS by a role, a profile or a key, and of Docker;
`nix_cache` those of Nix and `SSH_AUTH_SOCK`.

#### Scenario: A role's variables

- **WHEN** a job sets `AWS_SESSION_TOKEN` and `GITHUB_TOKEN`, and `live`, whose table names no `pass_env`, applies a version of `main` through `alchemy`
- **THEN** the install, the deploy and the read see neither, and timber says that it held back `AWS_SESSION_TOKEN`

#### Scenario: A role that the installation names

- **WHEN** the table of `live` names `pass_env = ["AWS_SESSION_TOKEN"]`
- **THEN** the install, the deploy and the read see `AWS_SESSION_TOKEN`, and none sees `GITHUB_TOKEN`

### Requirement: A run's folder is the checkout's

Each run SHALL run in the checkout `timber apply` runs in, or in the
apply's worktree where it makes one, or in the folder
`folder` names inside either once its placeholders are filled. A
`folder` that is absolute, or that leaves the checkout, SHALL answer the
operation unreadable naming `folder`, and no program SHALL be run.

#### Scenario: A program's folder

- **WHEN** a definition names `folder = "{{folder}}"`, and an installation gives `folder = "workers/control-plane"`
- **THEN** every run runs in `workers/control-plane` of the checkout

#### Scenario: A folder outside the checkout

- **WHEN** an installation gives `folder = "../elsewhere"` to that definition
- **THEN** apply answers unreadable naming `folder`, and no program is run

### Requirement: A definition's packages are installed from the program's lockfile

A definition MAY name `packages = "bun"`. Before the first run of its
read and of its apply, timber SHALL then run `bun install
--frozen-lockfile --ignore-scripts` where the program's lockfile is: in
the folder the runs run in, or in the nearest folder above it in the
checkout whose `bun.lock` holds that folder as a workspace. So each
package is as it is locked, and no install script runs. Any other
`packages`, or one beside `code`, SHALL make the definition unreadable
naming it.

#### Scenario: Packages before the runs

- **WHEN** a definition names `packages = "bun"`, and its program's folder holds `package.json` and `bun.lock` and no `node_modules`
- **THEN** an apply runs `bun` with `install`, `--frozen-lockfile` and `--ignore-scripts` in that folder, and then its own runs

#### Scenario: A program of a workspace

- **WHEN** the program's folder `workers/app` holds no lockfile, and the `bun.lock` of the checkout's root holds the workspace `workers/app`
- **THEN** the install runs in the checkout's root

### Requirement: Packages with no lockfile that fits are refused

Where no lockfile fixes the program's packages, or the lockfile does not
fit the packages that `package.json` names, the operation SHALL be
refused, naming the folder and saying to run `bun install` there and
commit the lockfile. No run of the definition SHALL be run.

#### Scenario: No lockfile

- **WHEN** a version is applied whose program's folder holds `package.json`, with no `bun.lock` there or above that holds it
- **THEN** the apply is refused saying to run `bun install` and commit `bun.lock`, and no program is run, `bun` among them

#### Scenario: A lockfile that does not fit

- **WHEN** `package.json` names a package that `bun.lock` does not hold
- **THEN** the apply is refused saying to run `bun install` and commit the lockfile, and no run of the apply is run

### Requirement: An install runs before a credential is held for a run

The packages SHALL be installed before the operation holds any credential of
the installation for its runs, as a value or as a file. The refusal of a
lockfile SHALL name the program's folder by its place in the repository.

#### Scenario: A credential that cannot be held

- **WHEN** a definition names `packages`, and a credential of the installation cannot be held for its runs
- **THEN** the installer has run and was handed none, the apply answers unreadable, and no run of the definition is run

#### Scenario: A program in a folder

- **WHEN** a version is applied in a worktree of its own, and its program's folder `app` has no `bun.lock`
- **THEN** the refusal names the repository's `app`, and not the worktree

### Requirement: An install is handed no key and says why it failed

The install SHALL see what a read's run sees, less every credential of
the installation, by its variable and by its name, and SHALL have no
terminal. One that fails SHALL answer unreadable in the last 20 lines of
its standard error, and no run of the definition SHALL be run. In them
each credential, the value of each of the host's variables whose name
says it holds a secret, and the user and password of an address SHALL be
hidden (`an-agent-never-holds-a-key-and-a-tool-holds-one-for-one-run`).

#### Scenario: The installer's variables

- **WHEN** an installation names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`, and the host sets both variables
- **THEN** the install sees neither, and each run of the apply sees `CLOUDFLARE_API_TOKEN`

#### Scenario: A registry that refuses

- **WHEN** the install exits 1 saying `GET https://ci:pa55@npm.example.com/a - 401`
- **THEN** the apply answers unreadable carrying `GET https://[hidden]@npm.example.com/a - 401`, and no run of the apply is run

### Requirement: An apply at the version's revision makes a worktree there

Where a definition names `at_revision = true`, its apply SHALL make a detached
worktree at the revision that the verified index names, once the version is
judged, and make its runs there. The checkout `timber apply` runs in SHALL stay
as it is, and nothing of it SHALL go into the deploy. An index that names no
revision SHALL be refused naming the index, with no program run. The runs of a
host's definition, or of timber's own, that names none SHALL be made in the checkout.

#### Scenario: A checkout at another revision

- **WHEN** the definition names `at_revision = true`, the index names the revision `r2`, and the checkout's head is `r3`
- **THEN** each run of the apply is made in a worktree at `r2`, and the checkout stays at `r3`

#### Scenario: A checkout with a change

- **WHEN** a tracked file of the checkout holds a change
- **THEN** the apply goes on, no run of it sees the change, and the file is as it was

#### Scenario: A definition that asks for no revision

- **WHEN** a host's definition does not name `at_revision`
- **THEN** no worktree is made, and each run is made in the checkout

### Requirement: The worktree of an apply stands outside the checkout

A program looks for its packages and its settings in each folder above its own. So
a worktree SHALL stand in timber's state folder, `$XDG_STATE_HOME/timber` or
`~/.local/state/timber`, in a folder of its repository's own, and beside it an
empty `node_modules`, without which bun gets a package that no folder holds from
its registry. Where neither variable is set, the apply SHALL be unreadable.

#### Scenario: A package that the checkout has alone

- **WHEN** the checkout has the package `helper` installed, the version's program asks for it, and its lockfile does not name it
- **THEN** the program does not find `helper`, and the deploy fails

#### Scenario: A configuration that a later merge put at the root

- **WHEN** a version holds `wrangler.toml` at its root, and the checkout, at a later commit, holds `wrangler.json` there
- **THEN** the version goes out by its own `wrangler.toml`

### Requirement: A state folder inside the checkout is refused

Where timber's state folder lies in the checkout, or in the main checkout of a linked
one, a worktree in it would have that checkout above it. So an apply that makes one
SHALL be refused, naming the folder, the checkout and `XDG_STATE_HOME`, with no
folder made there and no program run.

#### Scenario: A state folder of the repository's

- **WHEN** `XDG_STATE_HOME` names `.state` of the checkout, and an apply would make a worktree
- **THEN** it is refused saying to name a folder outside the checkout, and `.state` is not made

### Requirement: The worktree of an apply goes away with it

The worktree SHALL be removed once the apply ends, whether it put the version
live, failed, found it running or was declined, but one that holds state. One
that cannot be removed SHALL be said in one line. A worktree that a killed apply
left SHALL be removed by the next that makes one, as `installation-apply` says of
a preview's, and both SHALL be made in one way and under one folder.

#### Scenario: A version that runs already

- **WHEN** the read before the deploy, made in a worktree, answers the version's index
- **THEN** nothing is deployed, the report is read in that worktree, and it is gone after

#### Scenario: A deploy that fails

- **WHEN** a run of the apply exits 1
- **THEN** the apply answers in its words, and `git worktree list` names no worktree of an apply

#### Scenario: A kill

- **WHEN** timber is killed while the deploy runs, and the same apply runs again
- **THEN** the version goes out, and `git worktree list` names no worktree of an apply

### Requirement: The worktree of an apply holds every file of the version

The worktree SHALL hold every file that the version's commit holds, whatever
part of the tree the checkout is set to hold. A version whose commit holds a
submodule, whose files timber does not fetch, SHALL be refused naming the
submodule, with no worktree made and no program run.

#### Scenario: A sparse checkout

- **WHEN** the checkout is a sparse one without `pages/`, and the version's commit holds `pages/one.txt`
- **THEN** the apply's runs find `pages/one.txt`, and the checkout stays without it

#### Scenario: A submodule

- **WHEN** the version's commit holds the submodule `libraries/shared`
- **THEN** the apply is refused naming `libraries/shared`, and nothing goes out

### Requirement: A definition names where its program keeps state on a disk

A definition whose runs are made at the version's revision MAY name `state`, a
folder inside the one that its runs run in, which names nothing of the version.
`state` that is no string, that names the version, or that a host's definition
names beside no `at_revision = true` SHALL make the definition unreadable. One
that fills to an absolute path, or that leaves the checkout, SHALL answer the
apply unreadable naming `state`.

#### Scenario: State without a worktree

- **WHEN** a host's definition names `state = "state"` and no `at_revision`
- **THEN** it is unreadable naming `state` and `at_revision`

#### Scenario: State of the repository's own

- **WHEN** the repository's own definition names `state = "state"` and no `at_revision`
- **THEN** it is read, and its apply runs in a worktree that stays where a run wrote state

### Requirement: A deploy whose state is in a folder is refused

Before a run or an install, an apply SHALL look for a file in the definition's
`state`, filled for the installation: in the version's commit, in the checkout,
and in each worktree that an earlier deploy left. Where one is there, it SHALL
be refused naming the place, and saying to keep the state in a store that the
program reaches from anywhere. State of another stage SHALL stop nothing.

#### Scenario: State in the checkout

- **WHEN** `state` fills to `.alchemy/state/web/production`, and that folder of the checkout holds a file
- **THEN** the apply is refused naming that folder, and no program is run

#### Scenario: A person's own stage

- **WHEN** the checkout holds `.alchemy/state/web/dev` alone, and `production` is applied
- **THEN** the version goes out

### Requirement: A worktree in which a deploy left state is never removed

A worktree SHALL stay for as long as the folder that `state` names, up to its
first placeholder, holds a file that a run wrote, whether the deploy went well,
failed or was killed. The apply SHALL name the state's path: in its report's
note, or after the words of the run that failed.

#### Scenario: A deploy that writes state

- **WHEN** a deploy goes well and writes `.alchemy/state/web/production/one.json` in its worktree
- **THEN** the apply answers the version live with a note naming that folder, the file stays, and the next apply is refused naming it

#### Scenario: A kill

- **WHEN** timber is killed after a run wrote state, and another apply makes a worktree
- **THEN** the first worktree stays, until the state is moved away

### Requirement: A repository's own adapter runs at the version's revision

An apply through a definition of the repository's own SHALL be as one of
`at_revision = true`, whatever the definition says and whether it takes a key or
none. Each read of it, the first among them, SHALL be made in the apply's
worktree and never in the checkout. An apply that cannot have the version's files
SHALL be refused before the first read.

#### Scenario: A definition that says otherwise

- **WHEN** `[adapters.fly]` of the repository names `at_revision = false` and no `credentials`, the version is of `r2`, and the checkout is at `r3`
- **THEN** the read before the deploy, the deploy and the report run in a worktree at `r2`

#### Scenario: A script that is not in git

- **WHEN** the checkout is at `r2` and holds a script that git does not track, which the read names
- **THEN** the script is not run, and the read fails

#### Scenario: A version with no revision

- **WHEN** the version's index names no revision
- **THEN** the apply is refused naming the index, and no program is run

### Requirement: An apply's reads are made at the version's revision

Where a definition of timber's own or of a host names `at_revision = true`, the read before the deploy SHALL
be made in the checkout where its head is the version's revision and no tracked
file holds a change, and in the apply's worktree everywhere else, as in a bare
repository. The report SHALL be read in the worktree where the apply made one, and
in the checkout otherwise. No read SHALL be made before the version is judged, and
none SHALL name a placeholder of the version.

#### Scenario: A Worker that a later merge renamed

- **WHEN** the version's commit names the Worker `shop`, the checkout's head names `store`, and `store` answers that it runs the version
- **THEN** `shop` is asked, deployed and reported, and `store` is neither asked nor changed

#### Scenario: A checkout as the version landed

- **WHEN** the checkout's head is the version's revision, no tracked file holds a change, and the read answers the version's index
- **THEN** the read and the report run in the checkout, and no worktree is made

### Requirement: The checkout's status is read with no lock

Where timber has git read whether a tracked file of a checkout holds a change, git
SHALL take no lock on that checkout's index.

#### Scenario: A commit made meanwhile

- **WHEN** a person commits in the checkout while an apply reads its status
- **THEN** the commit finds no lock of timber's, and the index is as the person left it

### Requirement: A commit that the clone lacks is unreadable

Where the repository of the checkout does not hold the version's commit, no
worktree SHALL be made and no run of the definition run. The answer SHALL be
unreadable, naming the commit and saying in one line which command of git gets
it from the clone's remote.

#### Scenario: A clone without the commit

- **WHEN** the index names `r2`, and the clone, whose remote is `origin`, does not hold it
- **THEN** the apply answers unreadable naming `r2` and `git fetch origin r2`

### Requirement: A checkout given to an adapter is held to the revision

Where a target was given a checkout in place of the one it is bound in, as for a
bolt's preview, an apply with `at_revision = true` SHALL make no worktree and run
there. It SHALL be refused naming both revisions where that checkout's head is
another than the index's, and naming the checkout where a tracked file of it
holds a change, with no run of the definition run.

#### Scenario: Given at another revision

- **WHEN** the target is given a checkout at `r3`, and the index names `r2`
- **THEN** apply is refused naming `r2` and `r3`, and no run of the definition is run

### Requirement: An apply hands its runs the version's files

Before its first run, an apply SHALL write each file artifact the
verified index holds, read through the store by its digest, under its
name in `{{files}}`, a folder of the apply's own; an artifact the store
does not hold SHALL answer the apply unreadable naming it, with no
program run (42, 90).

#### Scenario: The version's files

- **WHEN** the version's index holds the file artifacts `worker` and `page`, and its apply runs
- **THEN** each run sees `TIMBER_FILES` naming a folder that holds `worker` and `page`, each with the bytes the store holds under its digest

### Requirement: An apply runs its runs in order and stops at the first that fails

An apply of a definition that names `apply` SHALL run each run in order.
The first run that exits other than zero SHALL answer the apply
unreadable, naming the program and carrying its standard error verbatim,
and no later run SHALL be run (59, 90). The apply SHALL answer converged
once every run exits zero.

#### Scenario: A run that fails

- **WHEN** a definition names two runs, and the first exits 1 printing `no such stage` on its standard error
- **THEN** apply answers unreadable naming the first run's program and carrying `no such stage`, and the second run is not run

### Requirement: An answer says which run of an adapter failed

Where a run of an adapter fails or cannot start, timber's own words SHALL say what
the run was for, before its command: `could not read` for a read, `could not deploy
with` for a run that puts the version there, and `could not install packages with` for
the installer. Each SHALL be unreadable, and the end that the store holds SHALL say
the same, with the exit code.

#### Scenario: A deploy that exits 3

- **WHEN** the apply of the adapter `window` runs `sh -c ./deploy`, which exits 3
- **THEN** the answer and the run's end `unreadable` begin `the target (window) could not deploy with sh -c ./deploy`, and the end names exit code 3

#### Scenario: A read that exits 3

- **WHEN** a run of the adapter's read exits 3
- **THEN** the answer says `could not read`

### Requirement: An apply's runs have timber's terminal where it runs in one

Where a person is there to ask, each run of an apply SHALL have timber's
terminal: the run's standard input and output SHALL be timber's own, so the
person sees what it shows and answers what it asks, and its standard error
SHALL be shown there as it is kept. In every other apply, each run's standard
input SHALL be `/dev/null` and its output SHALL be kept. A read's runs and a
code's roles SHALL never have the terminal, since timber reads what they print.

#### Scenario: An apply in a terminal

- **WHEN** a definition names `apply = [["tool", "deploy"]]`, and a person runs `timber apply` in a terminal without `--yes`
- **THEN** the standard input and output of `tool` are the terminal, so it shows its plan and reads the person's answer there, and the apply answers as `tool` exits

#### Scenario: The same apply with no terminal

- **WHEN** the same apply runs with no terminal, as in a job
- **THEN** the standard input of `tool` is `/dev/null`, and its output is kept

#### Scenario: A read in a terminal

- **WHEN** `timber apply` runs in a terminal, and the definition's read runs
- **THEN** no run of the read has the terminal, and timber reads the last run's standard output

### Requirement: The command alone says whether an apply's runs ask a person

`timber apply` SHALL hand its target whether a person is there to ask, and no
run SHALL find it out for itself. One is there where timber's standard input
and standard output are a terminal, it runs in no CI job, and the run carries
no yes. `--yes` is one, and so is a start that the file of `--params` gives.

#### Scenario: An apply that carries its yes, in a terminal

- **WHEN** `timber apply --yes`, or an apply whose start `--params` gives, runs in a terminal
- **THEN** the standard input of each run is `/dev/null`, and it asks nobody

### Requirement: A definition says what an apply's run is given in a terminal and in a job

A definition MAY name `asking`, a table of at most `terminal` and `job`,
each a list of strings. An apply's run MAY name `{{asking}}` as a whole
argument but its program: one argument for each item of
`asking.terminal` where the run has timber's terminal, and of `asking.job`
in every other run. So one apply runs the same runs in both places,
and only the asking differs. Any other `{{asking}}` or `asking`, or
`asking` beside `code`, SHALL make the definition unreadable naming it.

#### Scenario: Yes in a job alone

- **WHEN** a definition names `apply = [["tool", "deploy", "{{asking}}"]]` and `asking = { job = ["--yes"] }`
- **THEN** `tool` is given `deploy` alone where a person runs `timber apply` in a terminal without `--yes`, and `deploy` and `--yes` where it runs with no terminal, in a job, with `--yes` or by `--params`

#### Scenario: Asking inside an argument

- **WHEN** a run of the apply names `"--approve={{asking}}"`
- **THEN** the definition is unreadable naming `{{asking}}`

### Requirement: A push adapter answers the head it is handed

A definition's desired SHALL answer the head the core read from the
channel's chain, once the installation's table is read, and run no
program (88).

#### Scenario: The head handed

- **WHEN** desired is asked of an installation that names a definition's adapter, with a head that answers `i2`
- **THEN** it answers `i2`, and no program is run

### Requirement: Current and report run the read

Where a definition names `read`, current SHALL run the read and answer
the digest at `index`; report SHALL answer it with the text at `at`. A
run that fails, an answer that is no JSON, or a pointer that finds
nothing, no digest or no text SHALL answer unreadable with the reason
and the program's words where it gave some, never a guess (89, 91).

#### Scenario: A stage that runs a version

- **WHEN** the read's last run prints `{"timber": {"index": "sha256:<i2>", "at": "2026-12-08T10:00:00Z"}}`, and the definition names `index = "/timber/index"` and `at = "/timber/at"`
- **THEN** current answers `sha256:<i2>`, and report answers it converged at `2026-12-08T10:00:00Z`

#### Scenario: A stage that records no index

- **WHEN** the read's last run prints `{"url": "https://example.com"}`
- **THEN** current and report answer unreadable naming `/timber/index`

### Requirement: A definition with no read holds no marker

Where a definition names no `read` and no `code`, current and report
SHALL answer unreadable, saying the adapter reads nothing of what runs,
and never a digest (119).

#### Scenario: An adapter that reads nothing

- **WHEN** a version is applied through a definition that names no `read`, and current and report are asked
- **THEN** each answers unreadable saying the adapter reads nothing of what runs

### Requirement: An operation's folders are removed after it

The folders an operation makes, `{{scratch}}`, an apply's `{{files}}`
and the one that holds its proof, SHALL be removed once its last run
exits, whatever it answers.

#### Scenario: A failed apply's folders

- **WHEN** an apply's run fails
- **THEN** neither its `{{scratch}}` nor its `{{files}}` folder remains, nor the file that `TIMBER_PROOF` named

### Requirement: The repository's definition stands over the host's, and the host's over timber's own

An adapter's name SHALL be answered by the repository's definition at
the landed revision where it writes one, else by the host's, else by
timber's own, a code profile or a definition timber ships. The one that
stands SHALL be taken whole; no key SHALL be taken from another
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: The repository's definition over timber's own

- **WHEN** timber ships `alchemy`, and the repository's file at the landed head defines `[adapters.alchemy]` with an apply of its own
- **THEN** an apply of an installation naming `alchemy` runs the repository's apply alone

#### Scenario: The host's definition over timber's code

- **WHEN** the host's bindings file defines `[adapters.dash0]`
- **THEN** an apply of an installation naming `dash0` runs the host's definition, and not timber's Dash0 target

#### Scenario: A name no source defines

- **WHEN** an installation names `target.fly`, and neither the repository, nor the host, nor timber defines `fly`
- **THEN** apply is absent naming `fly`, and no program is run

#### Scenario: The host's definition over timber's shipped definition

- **WHEN** timber ships `nix_cache`, and the host's bindings file defines `[adapters.nix_cache]` with an apply of its own
- **THEN** an apply of an installation naming `nix_cache` runs the host's apply alone

### Requirement: A setting's type is a string, a boolean, an output or a list of outputs

A setting's `type` SHALL be `string`, where it is not written,
`boolean`, `output` or `outputs`; any other SHALL make the definition
unreadable naming the setting. A placeholder SHALL name a string setting
or an output setting, and one that names a setting of another type SHALL
make the definition unreadable naming the placeholder.

#### Scenario: A type the reader does not know

- **WHEN** a definition names `settings.replicas = { type = "number" }`
- **THEN** the definition is unreadable naming `settings.replicas`

#### Scenario: A placeholder of a boolean

- **WHEN** a definition names `settings.draft = { type = "boolean", default = false }` and an apply naming `{{draft}}`
- **THEN** the definition is unreadable naming `{{draft}}`

#### Scenario: A placeholder of an output

- **WHEN** a definition names `settings.archive = { type = "output" }` and an apply `["tar", "-xzf", "{{files}}/{{archive}}"]`, and an installation gives `archive = "site.tar.gz"`
- **THEN** `tar` is given `-xzf` and the path of `site.tar.gz` in the folder of the version's files

### Requirement: A boolean setting is true or false

An installation SHALL give a `boolean` setting as `true` or `false`.
Any other value SHALL answer desired, current and apply unreadable,
naming the installation and the setting, with the value in no words, and
no program SHALL be run. One left out SHALL be its default.

#### Scenario: A boolean given as text

- **WHEN** a definition names `settings.draft = { type = "boolean", default = false }`, and an installation gives `draft = "yes"`
- **THEN** apply answers unreadable naming the installation and `draft`, and no program is run

#### Scenario: A boolean left out

- **WHEN** that installation gives no `draft`
- **THEN** its table reads `draft` as false

### Requirement: An outputs setting names outputs every system keeps by their names

An installation SHALL give an `outputs` setting as a list of output
names, possibly empty, each once, each letters, digits, `.`, `-` and
`_`, neither beginning nor ending with `.`. Any other SHALL answer
desired, current and apply unreadable, naming the installation, the
setting and the name at fault, and no program SHALL be run.

#### Scenario: A name with a space

- **WHEN** a definition names `settings.assets = { type = "outputs" }`, and an installation gives `assets = ["flume linux"]`
- **THEN** apply answers unreadable naming `assets` and `flume linux`, and no program is run

#### Scenario: A name given twice

- **WHEN** an installation gives `assets = ["flume.tar.gz", "flume.tar.gz"]`
- **THEN** apply answers unreadable naming `assets`, and no program is run

#### Scenario: No output

- **WHEN** an installation gives `assets = []`
- **THEN** its table reads, naming no output

### Requirement: An apply refuses an output the version holds no file of

Before its first run, an apply SHALL be refused, naming the output and
the version, where an `output` or an `outputs` setting names an output of
which the version's index holds no file artifact, and no program SHALL be
run (42).

#### Scenario: An output the version does not carry

- **WHEN** an installation gives `assets = ["flume-x86_64-linux.tar.gz"]`, and the index of the version applied holds no file artifact of that output
- **THEN** apply is refused naming `flume-x86_64-linux.tar.gz` and the version, and no program is run

#### Scenario: One output the version does not carry

- **WHEN** a setting `archive` of the type `output` is `site.tar.gz`, and the index of the version applied holds no file artifact of that output
- **THEN** apply is refused naming `site.tar.gz` and the version, and no program is run

### Requirement: A definition may name its one credential's variable

A definition that names `credentials` MAY name `credential`, the
variable its one credential is handed in. Its installations SHALL then
name
`credential`, a SecretSpec name, and no `credentials`. A `credential` that is `PATH`, `HOME`
or `TMPDIR`, one `env` sets, or one beginning `TIMBER_` SHALL make the
definition unreadable naming it.

#### Scenario: A token in the definition's variable

- **WHEN** a definition names `credentials = "value"` and `credential = "GH_TOKEN"`, an installation names `credential = "FLUME_RELEASES"`, and the store holds `ghp_abc` for it
- **THEN** each run is given `GH_TOKEN` set to `ghp_abc`, and no argument holds `ghp_abc`

#### Scenario: Credentials where the definition names the variable

- **WHEN** that definition's installation names `credentials = { GH_TOKEN = "FLUME_RELEASES" }`
- **THEN** desired, current and apply answer unreadable naming the installation and `credentials`

#### Scenario: A credential's name with whitespace

- **WHEN** that definition's installation names `credential = "flume releases"`
- **THEN** apply answers unreadable naming the installation and `credential`, and no program is run

#### Scenario: A credential in PATH

- **WHEN** a definition names `credentials = "value"` and `credential = "PATH"`
- **THEN** the definition is unreadable naming `credential` and `PATH`

### Requirement: The checkout's repository is given to every run

`{{repository}}` SHALL be the checkout's repository as the binding reads
it from its remote, `<owner>/<name>`, `{{repository_owner}}` its owner
and `{{repository_name}}` its name. Where it is unread, current, report
and apply of a definition that names one SHALL answer unreadable with
the reason, and no program SHALL be run.

#### Scenario: The repository in a run

- **WHEN** the checkout's remote is `git@github.com:acme/web.git`, and a definition's apply names `["tool", "--repo", "{{repository}}", "--owner", "{{repository_owner}}"]`
- **THEN** `tool` is given `--repo`, `acme/web`, `--owner` and `acme`

#### Scenario: A checkout whose repository is unread

- **WHEN** the checkout has no remote, and a definition's read names `{{repository}}`
- **THEN** current answers unreadable with the reason, and no program is run

### Requirement: No answer shows a script

An answer that names a command run SHALL show `<script>` for each argument of
more than one line. A failed read of a definition that timber ships SHALL name
the installation, and give on one line what matters of its program's words: the
line with its service's error code, else the first; and, unless the
definition's own script says why, what to check.

#### Scenario: A script that fails

- **WHEN** the run `["bun", "-e", "<a script of many lines>"]` of an apply exits 1 saying `no such version`
- **THEN** the answer names `bun -e <script>`, carries `no such version`, and holds no line of the script

### Requirement: An apply hands its runs the version's notes

Before its first run, an apply of a definition that names `{{notes}}`
SHALL write the version's notes, read through the store by digest, to a
file of the apply's own, which `{{notes}}` names and which is removed
after the apply. An index that names no notes, or notes that are not
UTF-8, SHALL refuse the apply naming the version and its notes, and no
program SHALL be run (134).

#### Scenario: The notes in an apply's run

- **WHEN** a definition's apply names `["tool", "--notes-file", "{{notes}}"]`, and the version applied holds its notes
- **THEN** `tool` is given `--notes-file` and a file holding the notes' bytes, which is gone once the apply ends

#### Scenario: A version whose index names no notes

- **WHEN** the version's index names no artifact of the ecosystem `notes`
- **THEN** apply is refused naming the version and its notes, and no program is run

### Requirement: A definition may name timber's code and its runs by role

A definition MAY name `code`, a code of timber's own, today
`github_release` alone, and SHALL then name `runs`, a table of each run
that code asks for by its role, and no `apply` or `read`. A `code`
timber holds none of, a role missing or one the code does not ask for,
or settings lacking one the code reads or of another type SHALL make the
definition unreadable naming it
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A code timber does not hold

- **WHEN** the host's `[adapters.fly]` names `code = "fly"` and `runs`
- **THEN** every command bound by the file is unreadable naming `[adapters.fly]` and `fly`

#### Scenario: A role left out

- **WHEN** a definition names `code = "github_release"`, and its `runs` names no `latest`
- **THEN** the definition is unreadable naming `runs` and `latest`

#### Scenario: A code and an apply

- **WHEN** a definition names `code = "github_release"` and `apply`
- **THEN** the definition is unreadable naming `apply`

#### Scenario: A setting the code reads, of another type

- **WHEN** a definition names `code = "github_release"` and `settings.draft = {}`
- **THEN** the definition is unreadable naming `settings.draft`

### Requirement: A code fills its own placeholders, a list as whole arguments

A role's run MAY name the placeholders its code fills in that role. A
placeholder that the code fills with a list SHALL stand as a whole
argument, filling one argument for each item and none for an empty list;
one inside a longer argument SHALL make the definition unreadable naming
it and the role.

#### Scenario: A list of files

- **WHEN** the role `upload` is `["gh", "release", "upload", "{{tag}}", "--clobber", "{{lacking}}"]`, and the code fills `{{lacking}}` with two files
- **THEN** `gh` is given `release`, `upload`, the tag, `--clobber` and each file as an argument of its own

#### Scenario: A list inside an argument

- **WHEN** the role `upload` names `"--files={{lacking}}"`
- **THEN** the definition is unreadable naming `{{lacking}}` and `upload`

### Requirement: A code answers current, report and apply through the definition's runs

Current, report and apply of a definition that names `code` SHALL be
answered by that code, which runs each role it picks as every run of a
definition is run, through `pass_env`, `env`, the credentials and the
folder, and reads what each printed and how it exited. desired SHALL
answer the head, once the table is read, and no program SHALL be run
(88, 89, 91).

#### Scenario: A host's run for a role

- **WHEN** the host's `[adapters.github_release]` is timber's own definition with the role `latest` running `/opt/gh/bin/gh` in place of `gh`, and current is asked
- **THEN** `/opt/gh/bin/gh` is run with the role's arguments, seeing the variables that the definition sets

#### Scenario: The head of a code definition

- **WHEN** desired is asked of an installation naming `github_release`, with a head that answers `i2`
- **THEN** it answers `i2`, and no program is run

### Requirement: A file in memory that cannot be made stops the operation

Under `path`, where the host cannot hold the credential's file in
memory, the operation SHALL answer unreadable naming the credential,
with the system's words. No run of the definition SHALL be run, and the
credential SHALL be written to no disk in its place.

#### Scenario: No memory for the file

- **WHEN** a definition hands credentials by path, and the host refuses the file in memory
- **THEN** apply answers unreadable naming the credential with the host's words, no run of the definition is run, and no file on a disk holds the credential

### Requirement: An output setting names one output every system keeps by its name

An installation SHALL give an `output` setting as the name of one output,
letters, digits, `.`, `-` and `_`, neither beginning nor ending with `.`,
the form an `outputs` setting gives each of its names. Any other value,
or a default that fills to one, SHALL answer desired, current and apply
unreadable, naming the installation, the setting and the name at fault,
and no program SHALL be run.

#### Scenario: A name with a slash

- **WHEN** a definition names `settings.archive = { type = "output" }`, and an installation gives `archive = "dist/site.tar.gz"`
- **THEN** apply answers unreadable naming the installation, `archive` and `dist/site.tar.gz`, and no program is run

#### Scenario: A list in place of a name

- **WHEN** an installation gives `archive = ["site.tar.gz"]`
- **THEN** apply answers unreadable naming the installation and `archive`, and no program is run

### Requirement: An integration's definition holds `release`, `runs` and `tells` alone

A definition that names `release`, the adapter that an integration's
releases install, or `tells` SHALL be an integration's. It SHALL hold those
two and, beside `release`, `runs`, in the form of an installation's. `tells`
SHALL hold `deployment` alone. Any other key, a `release` that is no name of
an adapter, or a `runs` outside its form SHALL make the policy unreadable
naming the table and the key
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A release beside an apply

- **WHEN** the policy's `[adapters.tracker]` names `release = "tracker_version"` and `apply`
- **THEN** the policy is unreadable naming `[adapters.tracker]` and `apply`

#### Scenario: What runs its releases

- **WHEN** the policy's `[adapters.tracker]` names `release = "tracker_version"` and `runs = { ci = "github-actions" }`
- **THEN** a release of an integration of `tracker` that names no `runs` is run by `github-actions`

#### Scenario: A tell beside an apply

- **WHEN** the policy's `[adapters.tracker]` holds `tells.deployment` and `apply`
- **THEN** the policy is unreadable naming `[adapters.tracker]` and `apply`

### Requirement: An integration's definition is no target's and no host's

A definition that names `release` or `tells` in a host's bindings file SHALL
be unreadable, naming the file, the definition's table and the key, and that
the repository's policy defines an integration's adapter. An installation's
`target` that names such a definition of the policy's SHALL be unreadable
naming the definition's table and the key.

#### Scenario: In a host's file

- **WHEN** a host's bindings file defines `[adapters.tracker]` with `release = "tracker_version"`
- **THEN** every command bound by the file is unreadable naming the file, `[adapters.tracker]`, `release` and `.config/timber.toml`

#### Scenario: As an installation's target

- **WHEN** the policy defines `[adapters.tracker]` with `release`, and `[installations.cli.live]` names `target.tracker = {}`
- **THEN** an apply of `cli/live` is unreadable naming `[adapters.tracker]` and `release`, and no program is run

#### Scenario: A tell in a host's file

- **WHEN** a host's bindings file defines `[adapters.tracker.tells.deployment]`
- **THEN** every command bound by the file is unreadable naming the file, `[adapters.tracker]` and `tells`

### Requirement: A setting that fills a placeholder bears no name that timber gives

A string setting or an output setting that bears the name of a placeholder
that timber gives, such as `version` or `files`, SHALL make the definition
unreadable naming the setting. A boolean or a list of outputs, which fills
no placeholder, MAY bear one; a run of that definition that names the
placeholder SHALL then make the definition unreadable naming it.

#### Scenario: A list named files

- **WHEN** a definition names `settings.files = { type = "outputs" }`, and no run of it names `{{files}}`
- **THEN** the definition reads

#### Scenario: A string named version

- **WHEN** a definition names `settings.version = {}`
- **THEN** the definition is unreadable naming `settings.version`

#### Scenario: A run that names the list

- **WHEN** a definition names `settings.files = { type = "outputs" }` and an apply naming `{{files}}`
- **THEN** the definition is unreadable naming `{{files}}`

### Requirement: A definition names the program that tells a tool of a deploy

`[adapters.<name>.tells.deployment]` SHALL hold `program`, a non-empty list
of strings, the program found on `PATH` and its arguments. Where the program
takes a key, it SHALL hold `credentials`, `path` or `value`, and
`credential`, the variable that the key is handed in, with the meaning and
the refusals that an apply's definition gives them. Any other form SHALL make
the policy unreadable naming the table and the key.

#### Scenario: A program with a key

- **WHEN** the table names `program = ["tracker", "deploys", "add"]`, `credentials = "value"` and `credential = "TRACKER_TOKEN"`, and the place holds `abc` for the integration's `credential`
- **THEN** `tracker` is run with `deploys` and `add`, sees `TRACKER_TOKEN` set to `abc`, and no argument holds `abc`

#### Scenario: A program that takes no key

- **WHEN** the table names `program` alone
- **THEN** the program is run with no credential, and no place is read for it

#### Scenario: No program

- **WHEN** the table names `program = []`, or no `program`
- **THEN** the policy is unreadable naming `[adapters.tracker.tells.deployment]` and `program`

#### Scenario: A key in timber's variables

- **WHEN** the table names `credentials = "value"` and `credential = "TIMBER_TOKEN"`, or a `credential` and no `credentials`
- **THEN** the policy is unreadable naming the table and `credential`

### Requirement: A definition of a tell passes nothing of the host's

`pass_env` in `[adapters.<name>.tells.deployment]` SHALL make the policy
unreadable. The refusal SHALL hold the line to write and the table of each
integration that names the adapter, or `[integrations.<name>]` where none does.

#### Scenario: A tell that names pass_env

- **WHEN** `[adapters.tracker.tells.deployment]` names `pass_env = ["TRACKER_SITE"]`, and `[integrations.alerts]` names `adapter = "tracker"`
- **THEN** the policy is unreadable, and says to write `pass_env = ["TRACKER_SITE"]` in `[integrations.alerts]`

### Requirement: An apply hands its runs the version's proof

Before its first run, an apply SHALL write the proof that the verified version
carries (`version-proof`) to a file in a folder of the apply's own, apart from
`{{files}}`. `TIMBER_PROOF` SHALL name that file by its absolute path, the same
for each run of the apply. The runs of timber's own code by role SHALL see it
too.

#### Scenario: The proof in an apply's run

- **WHEN** an apply of `1.2.0` has two runs
- **THEN** each sees `TIMBER_PROOF` naming one file whose `indexes` holds the digest in `TIMBER_INDEX`, and `TIMBER_FILES` names a folder that holds the version's files alone

#### Scenario: A read and an install

- **WHEN** a definition names a `read` and an `install`, and `TIMBER_PROOF` is set where timber runs
- **THEN** neither the read's run nor the installer sees a `TIMBER_PROOF`

### Requirement: An apply with no proof runs no program

Where the verified version carries an unread answer in its proof's place, or
the proof cannot be written, the apply SHALL answer unreadable, naming the
version's proof and carrying that answer's words, with no program run.

#### Scenario: A proof that could not be read

- **WHEN** the store could not answer the claims of one file of `1.2.0`
- **THEN** the apply answers unreadable naming the proof of `1.2.0`, with the store's words, and no program is run

### Requirement: A code can keep the moves of what runs and say what it did not do

A definition that names `code` SHALL answer keeps-moves and keep-moves by that code,
and every other definition SHALL keep none. Before keep-moves runs the code, the
adapter SHALL write the version's proof and read its index as for an apply, and
SHALL write none of its files or notes. Where the code answers an apply or a
keep-moves with a line of what it did not do, the report of that version that follows
SHALL hold it as its note, and the report of any other version SHALL not.

#### Scenario: A code that keeps them

- **WHEN** keeps-moves is asked of an installation whose `github_release` table sets `proof = true`
- **THEN** it answers yes, and no program is run

#### Scenario: What the apply did not do

- **WHEN** the code answers an apply with a line of what it did not do, and report is asked
- **THEN** the report of the version applied holds that line as its note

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

`items` SHALL list what the place holds, and MAY hold an `env` and a `pass_env` of
its own. Its runs SHALL see the shell's variables that this `pass_env` names
beside those of every other run, since the person's own session reads the items.

#### Scenario: A person's token

- **WHEN** the `items` of 1Password's definition names `OP_SERVICE_ACCOUNT_TOKEN` alone, and the shell holds it and an `OP_SESSION_` variable
- **THEN** the run of `items` sees `OP_SERVICE_ACCOUNT_TOKEN` and no `OP_SESSION_` variable, and every other run sees neither

### Requirement: A definition's key says what it is allowed and what makes it

`keys.<variable>` SHALL hold `provider` and `rights`, what the key must be
allowed in the provider's words, and MAY hold `page`, the provider's page that
makes one with those rights filled in, `accounts`, `env`, `pass_env`, `try`, and, to make
one, `consent`, `session` and `create`. A `create` with no `consent`, and a
`consent` or a `session` with no `create`, SHALL make the definition
unreadable.

#### Scenario: A key that a person makes

- **WHEN** a definition names `keys.GH_TOKEN` with `provider`, `rights` and `page` alone
- **THEN** it reads, and the setup asks for that key and makes none

#### Scenario: Made with no consent

- **WHEN** a definition names `keys.X.create` and no `keys.X.consent`
- **THEN** it is unreadable naming `keys.X` and `consent`

### Requirement: A definition's key names each variable that its runs need

`keys.<variable>.pass_env` SHALL list variables of the shell's by their whole
names, which the key's runs see beside those that the definition names.

#### Scenario: A variable that a key names

- **WHEN** a key's `pass_env` names `CLOUDFLARE_AUTH_USE_KEYRING`, and the shell sets it and `CLOUDFLARE_ACCOUNT_ID`
- **THEN** the key's runs see `CLOUDFLARE_AUTH_USE_KEYRING` and no `CLOUDFLARE_ACCOUNT_ID`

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
