# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: timber makes no place and names no provider`
- TO: `### Requirement: timber's code names no provider of a place`

## MODIFIED Requirements

### Requirement: timber's code names no provider of a place

No code of timber's SHALL name a provider of places, or depend on which one an
address names: what differs between two is in the definitions that timber
ships (`installation-making`). At an address that no such definition takes, the
setup SHALL make no place and no sign-in, and run no provider's program
(`a-repository-names-once-where-its-deploys-keys-are`).

#### Scenario: Two providers

- **WHEN** a repository's `store` moves from `onepassword+token://acme-{installation}` to `dotenv:///srv/keys/{installation}`, and the setup runs after each
- **THEN** each run does the same steps, and at the second address, which no definition takes, it makes no place and no sign-in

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

## ADDED Requirements

### Requirement: An ask says what a key must be allowed and where it comes from

The ask for a key SHALL first name the whole address of the place that it goes
into. Where the definition of an installation's target says it, the ask SHALL
name the key's provider, what the key must be allowed, and the page that
makes one. Where a host's or the repository's definition says it, the ask SHALL begin with
which of them does, whether it names a page or none. Where none says it, the ask
SHALL name the target that needs the key. With no terminal, and with `--json`, the answer SHALL hold the same beside
the missing key.

#### Scenario: A key of Cloudflare's

- **WHEN** `site/live` deploys by `cloudflare_workers`, lacks `CLOUDFLARE_KEY`, and the person is asked for it
- **THEN** the ask names `CLOUDFLARE_KEY`, `site/live`, Cloudflare, `Workers Scripts Write, on one account`, and the address of Cloudflare's page

#### Scenario: The repository's words, with no page

- **WHEN** the repository's `[adapters.fly.keys.FLY_API_TOKEN]` names `provider = "Cloudflare"` and no `page`, and `FLY_KEY` is missing
- **THEN** the ask says that the repository's definition of `fly` says it before it names Cloudflare, and `--json` gives `repository` as `named_by`

#### Scenario: An adapter that says nothing

- **WHEN** `api/live` deploys by `[adapters.fly]` of the repository's, which names no `keys`, and lacks `FLY_KEY`
- **THEN** the ask names `FLY_KEY`, `api/live` and `fly`, and no page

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
