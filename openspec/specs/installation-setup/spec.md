# installation-setup Specification

## Purpose
What timber's setup, `timber init`, does for each installation of the
policy, from what `[secrets]` says of its keys: the check of its place, the
keys and the fingerprint key that the place holds, the place's sign-in
where the installation's deploy runs, and the address that it keeps there.

## Requirements

### Requirement: The setup covers each installation of the landed policy

The setup SHALL read the policy at the governed branch's landed head and
cover each installation it declares, by component and then name. It SHALL
do for each only what is missing, so a run with nothing missing changes
nothing (`timbers-setup-makes-each-installations-github-environment`). <!-- boom: allow environment -->

#### Scenario: A second run

- **WHEN** the setup runs twice at one landed head, and the first run left nothing missing
- **THEN** the second asks nothing, writes nothing to a place, GitHub or the host, and says each is there

#### Scenario: A head not landed

- **WHEN** the landing answers that `main` has not landed its head
- **THEN** the setup is refused naming the branch and the revision, and nothing is read from or written to a place, GitHub or the host

### Requirement: The setup goes by the default branch's policy

`timber init` for another branch than the default one SHALL be refused before any
place is asked, since the default branch's policy alone names each installation
(`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`).

#### Scenario: A bolt's setup

- **WHEN** `timber init --branch bolt/x` runs
- **THEN** it is refused, no target and no place is asked, and nothing is made or removed

### Requirement: An installation's keys are those its target and its tools name

An installation's keys SHALL be the credentials that its target names and
the `credential` of each integration that is told of its deploys, less each
that is the job's own token: a `github_release` target's, and that of
timber's `github`, where `github-actions` runs the installation. For an
installation with no key the setup SHALL read no place, ask for nothing,
keep no address and need no `[secrets]`.

#### Scenario: A GitHub release

- **WHEN** the installation `github`, run by `ci = "github-actions"`, names a GitHub release target with a credential, and the policy holds no `[secrets]`
- **THEN** its GitHub environment is made with its mark, no secret and no address, and nothing is refused <!-- boom: allow environment -->

#### Scenario: Two keys

- **WHEN** the installation `production` of `control-plane` names a target with the credentials `WORKOS_API_KEY` and `CLOUDFLARE_API`
- **THEN** its keys are `CLOUDFLARE_API` and `WORKOS_API_KEY`

#### Scenario: A tool's key

- **WHEN** `site/production` names a target with the credential `CF_PRODUCTION`, and `[integrations.tracker]` names `deployments = true` and `credential = "TRACKER"`
- **THEN** its keys are `CF_PRODUCTION` and `TRACKER`

#### Scenario: GitHub's key on a host

- **WHEN** `[integrations.github]` names `deployments = true` and `credential = "DEPLOYS"`, `site/production` is run by a kind, and `site/staging` by `github-actions`
- **THEN** `DEPLOYS` is a key of `site/production`, and none of `site/staging`

### Requirement: An installation with a key needs `[secrets]`

Where the policy at the landed head holds no `[secrets]`, an installation
with a key SHALL be refused naming `[secrets]`, its `store` and its
`sign_in`, with nothing asked and nothing made for it.

#### Scenario: No table

- **WHEN** `site/live` names the credential `CLOUDFLARE_SITES`, and the policy holds no `[secrets]`
- **THEN** `site/live` is refused naming `[secrets]`, and GitHub holds nothing new for it

### Requirement: A name that a place cannot take is refused, and one that no key takes is unreadable

A component's or an installation's name SHALL be ASCII letters, digits,
`-`, `_` and `.`, beginning with a letter or a digit. An installation with
another SHALL be refused naming it. Where its target names a credential by
no SecretSpec name, or by timber's own, the target's answer SHALL be the
installation's, unreadable, with the name's text in no words, since it may
be the credential. Nothing SHALL be made for either.

#### Scenario: A key with a hyphen

- **WHEN** an installation's target names the credential `cloudflare-sites`
- **THEN** the installation is unreadable naming it and the form a name takes, holds no `cloudflare-sites`, and nothing is asked for

#### Scenario: timber's own key

- **WHEN** an installation's target names the credential `TIMBER_FINGERPRINT_KEY`
- **THEN** the installation is unreadable, saying that the name is timber's own

### Requirement: The setup checks that it can read each place

Before it asks for a key or writes anything for an installation with a key,
the setup SHALL read through SecretSpec, at the address of the installation's
place, which of its keys are there. Where SecretSpec cannot read the place and
the setup made none there, the installation SHALL be unreadable naming the
address, with SecretSpec's words, and nothing SHALL be asked, made or kept for
it.

#### Scenario: One key of two there

- **WHEN** the place holds `CLOUDFLARE_API` and not `WORKOS_API_KEY`
- **THEN** the setup says the place holds 1 of 2 keys, and names `WORKOS_API_KEY` as missing

#### Scenario: A place that cannot be read

- **WHEN** no vault stands at the address of `site/live`, and no definition of timber's makes one there
- **THEN** `site/live` is unreadable naming the address with SecretSpec's words, no key and no sign-in is asked for, and no address is kept

### Requirement: Keys are read and stored through SecretSpec alone

The setup SHALL reach a place through SecretSpec alone, by the person's own
session with the provider, under the project `timber` and the profile
`default`, whatever the shell's own SecretSpec variables name. Each read
and write SHALL give SecretSpec the reason `timber init
<component>/<installation>`
(`a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec`).

#### Scenario: Another provider in the shell

- **WHEN** the setup runs with `SECRETSPEC_PROVIDER` and `SECRETSPEC_PROFILE` set in the shell
- **THEN** each key is read at the address the policy gives, under `default`

### Requirement: timber's code names no provider of a place

No code of timber's SHALL name a provider of places, or depend on which one an
address names: what differs between two is in the definitions that timber
ships (`installation-making`). At an address that no such definition takes, the
setup SHALL make no place and no sign-in, and run no provider's program
(`a-repository-names-once-where-its-deploys-keys-are`).

#### Scenario: Two providers

- **WHEN** a repository's `store` moves from `onepassword+token://acme-{installation}` to `dotenv:///srv/keys/{installation}`, and the setup runs after each
- **THEN** each run does the same steps, and at the second address, which no definition takes, it makes no place and no sign-in

### Requirement: Each missing key is asked for at a terminal

In a terminal, the setup SHALL ask for each key the place lacks and that it
did not make, naming the key and its installation, with the input hidden, and
store the answer in the place. It SHALL take no empty answer. A key whose ask
is cancelled SHALL stay missing. With no terminal, or with `--json`, it SHALL
ask nothing and name each missing key.

#### Scenario: A key pasted

- **WHEN** the place lacks `WORKOS_API_KEY`, and the person pastes a value at the ask
- **THEN** the place holds the value under `WORKOS_API_KEY`, and no output holds it

#### Scenario: An ask cancelled

- **WHEN** the person cancels the ask for `WORKOS_API_KEY`
- **THEN** the place holds nothing under it, the setup goes on, and it ends as with a key missing

#### Scenario: An agent's run

- **WHEN** the setup runs with no terminal, and a place lacks `WORKOS_API_KEY`
- **THEN** it asks nothing, names `WORKOS_API_KEY` with its installation, and does the rest of its work

### Requirement: What is typed while the setup runs is never shown

Where it can ask, the setup SHALL have the terminal show nothing typed,
from before it reads its bindings until its last hidden question is
answered. It SHALL drop what was typed before a question, not take it as
the answer. At each end, a signal that can be caught among them, it SHALL
drop what is unread and put the terminal back as it was
(`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A key pasted too early

- **WHEN** a person pastes a value while the setup still looks at the place, and another at the ask
- **THEN** the terminal shows neither, and the place holds the second alone

#### Scenario: Esc at the ask

- **WHEN** the person cancels the last ask with Esc
- **THEN** the setup ends as with a key missing, and the terminal shows what is typed as before

#### Scenario: A run killed

- **WHEN** SIGTERM ends the setup while it looks, or while an ask stands
- **THEN** the terminal is as it was before the run, and what was pasted and not read is gone

### Requirement: The setup makes each place's fingerprint key

Where the place of an installation with a key lacks
`TIMBER_FINGERPRINT_KEY`, the setup SHALL make it through SecretSpec, 32
random bytes in hexadecimal, with a terminal or none. One that is there
SHALL stay as it is. It SHALL be in no output
(`each-report-names-a-fingerprint-of-each-credential-it-used@d7b5525be1e4`).

#### Scenario: The first run

- **WHEN** a place holds no `TIMBER_FINGERPRINT_KEY`, and the setup runs twice
- **THEN** the first run makes it, and the second leaves the same value there

#### Scenario: Two places

- **WHEN** two installations have places of their own, and the setup runs
- **THEN** each place holds a fingerprint key of its own, and the two differ

### Requirement: Each place's sign-in is asked for once, hidden

In a terminal, the setup SHALL ask for each name in `sign_in` that the
installation's deploy lacks where it runs and that the setup did not make,
with the input hidden, naming the name, the place's address, and that the
sign-in must read that place alone. It SHALL ask once in a run for each place
and name, whatever number of installations share the place. It SHALL take no
empty answer.

#### Scenario: Two installations of one place

- **WHEN** `store` holds no `{installation}`, `sign_in` names `access_token`, and `site/live` and `api/live` both lack it
- **THEN** it is asked for once, and put where each of the two deploys runs

#### Scenario: A provider with a session of its own

- **WHEN** `sign_in` is empty
- **THEN** no sign-in is asked for, and the address is kept

#### Scenario: No terminal

- **WHEN** the setup runs with no terminal, and `site/live` lacks its sign-in
- **THEN** it asks nothing, names the sign-in and `site/live` as missing, and keeps no new address for it

### Requirement: The address is kept only with a sign-in for it

The setup SHALL keep the address that it checked where the installation's
deploy runs, after every sign-in for it is there. Where the kept address is
another, or none, it SHALL count no sign-in as there. It SHALL ask for each
again, put them only once all are given, and then write the address, so no
sign-in stands beside another's address
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: A changed address

- **WHEN** the kept address of `site/live` is `vault://a.acme.dev/kv`, and the policy now gives `vault://b.acme.dev/kv`
- **THEN** each sign-in is asked for again and put, the kept address becomes the new one, and the setup names both addresses

#### Scenario: A run cut short

- **WHEN** a run ended after it put a sign-in and before it wrote the address
- **THEN** the next run asks for the sign-in again, puts it over the old one, and writes the address

#### Scenario: A changed address, and the ask cancelled

- **WHEN** the address changed, and the person cancels the ask for the sign-in
- **THEN** the kept address stays the old one, and the sign-in is named as missing

#### Scenario: One of two sign-ins given

- **WHEN** the address changed, `sign_in` names `role_id` and `secret_id`, and the person gives the first and cancels the second
- **THEN** neither is put, the kept address stays the old one, and both are named as missing

### Requirement: No secret leaves the setup but to its place

No output, refusal, or file of the setup's, and no argument of a program
that timber runs, SHALL hold a key's value or a sign-in. The setup SHALL
hand a sign-in to a program on its stdin alone, and keep no value after it
ends (`timber-keeps-no-credential`,
`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: Every output read

- **WHEN** the setup stores a key and puts a sign-in on GitHub, and runs again with `--json`
- **THEN** neither run's stdout or stderr, and no argument of a program timber ran, holds the key's value or the sign-in

### Requirement: Each installation in GitHub Actions has a place of its name on GitHub

For each installation run by `ci = "github-actions"`, the setup SHALL make
the repository's GitHub environment `<component>-<installation>` where <!-- boom: allow environment -->
there is none, and set its variable `TIMBER_INSTALLATION` to
`<component>/<installation>` before any secret. The component SHALL be
`repository` where the repository declares none
(`each-installation-in-github-actions-has-a-github-environment-of-its-own`). <!-- boom: allow environment -->

#### Scenario: One made

- **WHEN** the repository holds none named `site-live`, and `live` of `site` is run by `ci = "github-actions"`
- **THEN** the GitHub environment `site-live` is made, and its `TIMBER_INSTALLATION` is `site/live` <!-- boom: allow environment -->

#### Scenario: No component declared

- **WHEN** the repository declares no component, and its installation `live` is run by `ci = "github-actions"`
- **THEN** the GitHub environment `repository-live` is made, and its `TIMBER_INSTALLATION` is `repository/live` <!-- boom: allow environment -->

### Requirement: The place on GitHub admits the default branch alone

The setup SHALL set each GitHub environment it makes or that carries its <!-- boom: allow environment -->
mark to admit the branch GitHub names as the repository's default, and no
other branch and no tag, before it puts a secret there. Every other rule a
person set on it SHALL stay
(`a-github-environment-that-holds-a-key-admits-the-default-branch-alone`). <!-- boom: allow environment -->

#### Scenario: One made

- **WHEN** the repository's default branch is `trunk`, and the setup makes the GitHub environment `site-live` <!-- boom: allow environment -->
- **THEN** `site-live` admits the branch `trunk` alone, and held that rule before its secret was put

#### Scenario: A wider rule narrowed

- **WHEN** the marked GitHub environment `site-live` admits `main` and the tags `v*`, and asks for a reviewer <!-- boom: allow environment -->
- **THEN** after the setup it admits `main` alone, and still asks for that reviewer

### Requirement: The place on GitHub holds the sign-in and the address

The GitHub environment of an installation with a key SHALL hold each <!-- boom: allow environment -->
sign-in as the secret `TIMBER_SIGN_IN_<NAME>`, the name in capitals, and
the place's address as the variable `SECRETSPEC_PROVIDER`.

#### Scenario: The names

- **WHEN** `sign_in` names `service_account_token`, and the setup puts it for `site/live`, whose place is `onepassword+token://acme-site-live`
- **THEN** the GitHub environment `site-live` has the secret `TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN` and the variable `SECRETSPEC_PROVIDER` of `onepassword+token://acme-site-live` <!-- boom: allow environment -->

### Requirement: Another secret in the place is named and left

Where a marked GitHub environment holds a secret that is no sign-in the <!-- boom: allow environment -->
policy names, the setup SHALL leave it, name it, and count the installation
as refused, since its secrets are the place's sign-in alone
(`each-installation-in-github-actions-has-a-github-environment-of-its-own`). <!-- boom: allow environment -->

#### Scenario: A secret of a person's

- **WHEN** the marked GitHub environment `site-live` holds the secret `TIMBER_CREDENTIALS` <!-- boom: allow environment -->
- **THEN** the setup leaves it, puts the sign-in beside it where that is missing, names `TIMBER_CREDENTIALS` as one for a person to delete, and ends as refused

#### Scenario: A sign-in the policy no longer names

- **WHEN** `sign_in` named `token` and now names `access_token`, and the place holds `TIMBER_SIGN_IN_TOKEN`
- **THEN** the setup names `TIMBER_SIGN_IN_TOKEN` as one for a person to delete

### Requirement: The setup changes only what carries its mark on GitHub

The setup SHALL change or remove only a GitHub environment that holds the <!-- boom: allow environment -->
variable `TIMBER_INSTALLATION`. An installation whose joined name one
without it has, ignoring case, SHALL be refused naming it, before a key or
a sign-in of the installation's is asked for
(`timbers-setup-changes-only-the-github-environments-it-marked`). <!-- boom: allow environment -->

#### Scenario: An unmarked one of the name

- **WHEN** the repository holds the GitHub environment `Site-Live` with no `TIMBER_INSTALLATION`, and the policy declares `live` of `site` <!-- boom: allow environment -->
- **THEN** the installation is refused naming `Site-Live`, whose rule, secrets and variables stay as they were, and nothing is asked for it

#### Scenario: One of another tool

- **WHEN** the repository holds the GitHub environments `sluice` and `github-pages`, with no mark <!-- boom: allow environment -->
- **THEN** the setup changes and removes neither

### Requirement: A marked place that no installation needs is removed

The setup SHALL list each marked GitHub environment whose name and mark are not <!-- boom: allow environment -->
those of one installation that the landed policy declares as run by
`ci = "github-actions"`, beside what it will make. It SHALL remove them only
after the person's yes, before it makes anything, and name each. With no yes it
SHALL remove none and say that each stands, which changes no exit code. It SHALL
remove nothing at a provider, and nothing where the policy cannot be read.

#### Scenario: An installation gone from the policy

- **WHEN** the GitHub environment `site-preview` is marked `site/preview`, the policy no longer declares `preview` of `site`, and the person says yes to the list that names it <!-- boom: allow environment -->
- **THEN** it is removed, the answer names it, and the keys at `site/preview`'s address stay

#### Scenario: Nobody to agree

- **WHEN** the same run has no terminal, or `--json`, or the person says no
- **THEN** `site-preview` stands as it was, and the answer says that it stands and that no installation needs it

#### Scenario: A name taken over by another installation

- **WHEN** the GitHub environment `a-b-c` is marked `a/b-c`, the policy declares `c` of `a-b` and no `b-c` of `a`, and the person says yes <!-- boom: allow environment -->
- **THEN** it is removed with its sign-in, and one is made anew for `a-b/c`

#### Scenario: A removal that failed

- **WHEN** the person says yes, GitHub refuses to remove `a-b-c`, marked `a/b-c`, and the policy declares `c` of `a-b`
- **THEN** the answer names the one left with GitHub's words, and `a-b/c` is refused naming it, with nothing asked for it and nothing made

#### Scenario: A policy that cannot be read

- **WHEN** the policy at the landed head cannot be read
- **THEN** the setup is unreadable with the policy's words, and nothing on GitHub is removed

### Requirement: Two installations of one joined name are refused

Where two installations of the policy have joined names,
`<component>-<installation>`, that are equal ignoring case, the setup SHALL
be refused naming each, and SHALL make and remove nothing: they would share
one place, and GitHub keeps one of a name in a repository.

#### Scenario: Two names that join alike

- **WHEN** `a` declares `b-c` and `a-b` declares `c`
- **THEN** the setup is refused naming `b-c` of `a` and `c` of `a-b`, and nothing is made or removed

### Requirement: The repository's drive is set where it is missing

Where an installation is run by `ci = "github-actions"` and the setup's
drive is not `local`, the setup SHALL set the repository's variable
`TIMBER_DRIVE` to the drive where the repository holds none. One that names
another drive SHALL be left, and the setup SHALL name both and end as
refused.

#### Scenario: None set

- **WHEN** the setup's drive is `d1`, and the repository holds no `TIMBER_DRIVE`
- **THEN** the repository's `TIMBER_DRIVE` is `d1`

#### Scenario: Another drive's

- **WHEN** the setup's drive is `d1`, and the repository's `TIMBER_DRIVE` is `d2`
- **THEN** it stays `d2`, and the answer names `d1` and `d2` and exits as refused

#### Scenario: The drive local

- **WHEN** the setup's drive is `local`
- **THEN** `TIMBER_DRIVE` is not written, and the answer says that no drive is named

### Requirement: A host's sign-in and address are kept in weir's store

For an installation with a key that no CI service runs, the setup SHALL
keep each sign-in and the address in weir's store on the machine where it
runs, as secrets of the tool `timber`, each under a name of the repository
and the installation, and read each back. It SHALL write neither to a file
(`a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec`).

#### Scenario: A deploy that a kind runs

- **WHEN** the installation `live` of `docs`, run by `runs = { kind = "timber/apply" }`, names a key, and this machine keeps nothing for it
- **THEN** weir's store on this machine holds the sign-in the person gave and the address, and nothing of either is written on GitHub

#### Scenario: An installation that names no runner

- **WHEN** an installation with a key names no `runs`
- **THEN** its sign-in is kept in this machine's weir store, as one that a kind runs

#### Scenario: Two repositories on one machine

- **WHEN** `acme/shop` and `acme/blog` each declare `live` of `site`, applied on one machine
- **THEN** each has a sign-in and an address of its own in weir's store

### Requirement: Another CI service's place is the person's

For an installation with a key run by a CI service other than
`github-actions`, the setup SHALL check its place, ask for its keys and
make its fingerprint key, ask for no sign-in, and be refused naming the
service, since timber knows no place there for the sign-in.

#### Scenario: Another service

- **WHEN** an installation with a key names `runs = { ci = "buildkite" }`
- **THEN** its missing keys are asked for, no sign-in is, and it is refused naming `buildkite`

### Requirement: Each installation is set up on its own

A refusal, an absence or an unreadable answer for one installation SHALL
be that installation's answer, and the setup SHALL go on to the next.

#### Scenario: One refused of three

- **WHEN** the second of three installations is refused for an unmarked GitHub environment of its name <!-- boom: allow environment -->
- **THEN** the first and the third are set up, and the answer names the second with its refusal

### Requirement: The setup's calls to GitHub are proven by hand

A test tagged `check-setup-github` SHALL run `timber init` against the
GitHub repository named in `TIMBER_TOOLS_SETUP_GITHUB`, by the operator's
token named there, with the keys in a file of its own scratch folder and no
provider's service, and remove what it made. It SHALL refuse to run without
the setting, naming it. No gate task SHALL run it
(`no-gate-check-needs-a-persons-sign-in`).

#### Scenario: Run without the setting

- **WHEN** `moon run command:setup-github` runs with `TIMBER_TOOLS_SETUP_GITHUB` unset
- **THEN** it fails naming `TIMBER_TOOLS_SETUP_GITHUB`, and nothing reaches GitHub

#### Scenario: Made, left and removed

- **WHEN** it runs naming a repository that no channel depends on
- **THEN** GitHub holds the installation's GitHub environment with its mark, the default branch alone and the address; a second run changes nothing; a policy without the installation removes it; and an unmarked one the test made is left until the test removes it <!-- boom: allow environment -->

### Requirement: The refusal of one joined name is held word for word

A test SHALL hold the whole sentence that refuses two installations of one
joined name, as the command line prints it. `timber init`, `timber init
actions` and `timber check` SHALL each say it alike, and `timber init` SHALL
say it whatever runs the two.

#### Scenario: Two that a job runs

- **WHEN** `a` declares `b-c` and `a-b` declares `c`, each run by `ci = "github-actions"`, and each of the three commands runs
- **THEN** each says "the installation b-c of a and installation c of a-b join into one name, a-b-c, whatever its case, and would share one place for their keys and one on GitHub: name them apart"

#### Scenario: Two that a host applies

- **WHEN** the same two are each run by a kind, and `timber init` runs
- **THEN** it says the same sentence

### Requirement: An ask says what a key must be allowed and where it comes from

Where the definition of an installation's target says it, the ask SHALL
name the key's provider, what the key must be allowed, and the page that
makes one. Where a host's or the repository's definition says it, those words
SHALL begin with which of them does, whether it names a page or none. Where none
says it, the ask SHALL name the target that needs the key. With no terminal, and
with `--json`, the answer SHALL hold the same beside the missing key.

#### Scenario: A key of Cloudflare's

- **WHEN** `site/live` deploys by `cloudflare_workers`, lacks `CLOUDFLARE_KEY`, and the person is asked for it
- **THEN** the ask names `CLOUDFLARE_KEY`, `site/live`, Cloudflare, `Workers Scripts Write, on one account`, and the address of Cloudflare's page

#### Scenario: The repository's words, with no page

- **WHEN** the repository's `[adapters.fly.keys.FLY_API_TOKEN]` names `provider = "Cloudflare"` and no `page`, and `FLY_KEY` is missing
- **THEN** the ask says that the repository's definition of `fly` says it before it names Cloudflare, and `--json` gives `repository` as `named_by`

#### Scenario: An adapter that says nothing

- **WHEN** `api/live` deploys by `[adapters.fly]` of the repository's, which names no `keys`, and lacks `FLY_KEY`
- **THEN** the ask names `FLY_KEY`, `api/live` and `fly`, and no page

### Requirement: An ask names first where the key goes

The ask for a key SHALL first name the whole address of the place that it goes
into, before what the key must be allowed.

#### Scenario: A place on another host

- **WHEN** the policy names `store = "vault://their-host/kv/{installation}"`, and `site/live` lacks `CLOUDFLARE_KEY`
- **THEN** the ask begins with `CLOUDFLARE_KEY for site/live goes into vault://their-host/kv/site-live`

### Requirement: A key goes to no file that git could commit

Where the address keeps a key in a file as plain text, as `dotenv://` and
`file://` do, the ask SHALL say so and name the file. Where that file lies in a
checkout of git's, and git tracks it, does not ignore it or cannot say, the
setup SHALL ask for no key, write none there, the fingerprint key among them,
and refuse the installation naming the file and the reason. A link on the way
SHALL be followed first.

#### Scenario: A file that git ignores

- **WHEN** the policy names `store = "dotenv://site/keys.env"`, git ignores that file, and `CLOUDFLARE_KEY` is missing
- **THEN** the ask says `It will stand in plain text in site/keys.env`

#### Scenario: A file that git tracks

- **WHEN** the same file is tracked
- **THEN** the setup asks for no key, writes nothing to it, says that git tracks it, and exits 1

### Requirement: A page is shown whole and never opened

The setup SHALL show a key's page whole, with its host named apart, and SHALL
never open it.

#### Scenario: The repository's page

- **WHEN** the repository's `[adapters.fly.keys.FLY_API_TOKEN]` names `https://fly.io/dashboard/personal/tokens`, and `FLY_KEY` is missing
- **THEN** the ask shows that address whole and `fly.io`, says first that the repository's definition gives it, and no browser is started

### Requirement: GitHub unread stops no setup that needs nothing of it

Where the policy declares no installation that `github-actions` runs, and
GitHub's places cannot be read, as on a computer with no sign-in to GitHub, the
setup SHALL say in one line that it did not look there for a place to remove,
and why. That line SHALL change no exit code. Where an installation runs there,
the unread answer SHALL count as before.

#### Scenario: No sign-in to GitHub

- **WHEN** a policy's one installation is run by a kind, the repository is on GitHub, the computer has no sign-in to GitHub, and nothing else is missing
- **THEN** the installation is set up whole, one line says that GitHub was not read for a place to remove, and the setup exits 0

#### Scenario: An installation at GitHub

- **WHEN** `github-actions` runs one installation, and the computer has no sign-in to GitHub
- **THEN** that installation is unreadable in the words of GitHub's `gh`, and the setup exits 3
