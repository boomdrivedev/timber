# installation-making Specification

## Purpose
How `timber init` makes what an installation lacks, the place of its keys, a
provider's key and the sign-in that opens the place, by the programs that a
definition of timber's own names, once a person agrees and the provider itself
has asked them.

## Requirements

### Requirement: The setup makes a thing only by a definition that timber ships

The setup SHALL make a place and its sign-in by timber's definition whose
`stores` take the place's address, and a key by timber's definition of the
adapter that the installation's target names. Where a host or the repository
defines that adapter, or no definition of timber's makes the thing, the setup
SHALL ask for it
(`timbers-setup-makes-each-installations-github-environment`). <!-- boom: allow environment -->

#### Scenario: From nothing to a whole place

- **WHEN** a new repository's `site/live` names `CLOUDFLARE_KEY`, no vault stands at its address, and the person agrees
- **THEN** one run makes the vault, the key in it, the fingerprint key and a sign-in where `site/live` runs, keeps the address, and exits 0

#### Scenario: The repository's own adapter

- **WHEN** the repository defines `[adapters.cloudflare_workers]`, and `site/live` lacks its key
- **THEN** the setup asks for the key, and runs no program that makes one

### Requirement: A key is made only for a place that timber can make

The setup SHALL make a key only where the `stores` of a definition of timber's
take the place's address. At any other address, a file's or another host's, it
SHALL list and make no key, and ask for it.

#### Scenario: A store that the repository chose

- **WHEN** the policy names `store = "dotenv://site/keys.env"` and `site/live` deploys by timber's `cloudflare_workers`
- **THEN** no key is made and none is listed, and the ask names `dotenv://site/keys.env` first

### Requirement: The setup lists what it will make and asks once

Before it makes anything, the setup SHALL list each place, key and sign-in that
it is about to make, by installation, each with its provider, its account where
it is known and what it is allowed, and ask once whether to make them. A key's
line SHALL name the place that it goes into, with the place's account where it
stands, and say whose it is where its mark is not of timber's for this
repository. A no, or
no answer, SHALL make none, and each SHALL be asked for as where no definition
makes it.

#### Scenario: A yes

- **WHEN** `site/live` lacks its vault, `CLOUDFLARE_KEY` and its sign-in
- **THEN** the setup names all three with 1Password's account and `Workers Scripts Write`, asks once, and makes them on a yes

#### Scenario: A vault that timber did not make

- **WHEN** the vault `acme-site-live` stands, its description says nothing of timber, and `CLOUDFLARE_KEY` is missing
- **THEN** the key's line names the vault and its account and says `which timber did not make`, before the question

#### Scenario: A no

- **WHEN** the place stands, `CLOUDFLARE_KEY` is missing, and the person answers no
- **THEN** nothing is made, and the key is asked for, hidden, with its rights and its page

### Requirement: With no person there nothing is made

With no terminal, with `--json` and with `--sign-in-stdin`, the setup SHALL
make no place, no key and no sign-in, open no session, and name each that is
missing.

#### Scenario: An agent's run from nothing

- **WHEN** the setup runs with no terminal, and no vault stands for `site/live`
- **THEN** it names the vault, `CLOUDFLARE_KEY` and the sign-in as missing, starts no provider's program but those that read, and exits as the installation's answer says

### Requirement: The provider itself asks the person in the same run

Before it makes a thing, the setup SHALL have the provider ask the person anew,
as the definition's `consent` says: for `fingerprint`, by giving the runs a new
terminal of their own; for `browser`, by opening a session of timber's own.
Where that cannot be had, or the person refuses it, the setup SHALL make
nothing there and ask for the thing.

#### Scenario: A 1Password already unlocked

- **WHEN** the person used `op` in the same terminal a minute before, and agrees to a vault
- **THEN** the runs start in another terminal than timber's, where 1Password asks for the fingerprint again

#### Scenario: The runs of one place

- **WHEN** the setup starts three programs, one after another, for one place
- **THEN** all three have the same terminal, also where the end of the first closed each hold on it, and another place's have another

#### Scenario: Refused on the page

- **WHEN** the person refuses on Cloudflare's page
- **THEN** no key is made, the setup says so in the provider's words, and asks for the key

### Requirement: A place is made only where the account has none of its name

The setup SHALL make a place only where the provider's listing holds none of
its name in the account, and SHALL write the mark into it as it makes it. Where
the listing holds two or more of the name, the installation SHALL be refused
naming the place and the account. A place that stands SHALL be left as it is.

#### Scenario: One that stands

- **WHEN** the account holds the vault `acme-site-live`
- **THEN** none is made, and its keys are read

#### Scenario: Two of one name

- **WHEN** the account holds two vaults named `acme-site-live`
- **THEN** `site/live` is refused naming the vault and the account, and nothing is made

### Requirement: A sign-in is made only for a place with this repository's mark

The setup SHALL make a sign-in only for a place whose mark names this
repository, as `made by timber init for <owner>/<name>`. For any other place it
SHALL ask for the sign-in and say why it made none.

#### Scenario: A vault of a person's

- **WHEN** the vault `acme-site-live` was made by hand, with no mark, and `site/live` lacks its sign-in
- **THEN** the setup makes none, says that timber did not make the vault, and asks for a sign-in that reads it alone

#### Scenario: Another repository's

- **WHEN** the vault's mark names `acme/blog`, and the setup runs for `acme/shop`
- **THEN** it makes no sign-in, names `acme/blog`, and asks for one

### Requirement: Each computer gets a sign-in of its own

A sign-in that the setup makes SHALL read its place alone, and bear a name with
the installation and where it is kept: this computer's name, or GitHub. The
setup SHALL make one only where none is kept beside the address, and put it as
it puts one a person gives.

#### Scenario: A second computer

- **WHEN** `timber init` made a sign-in for `site/live` on one computer, and the person runs it on another
- **THEN** the second makes the one thing missing there, a sign-in with that computer's name, and no place and no key

#### Scenario: A place shared by two that run apart

- **WHEN** `site/live` runs on this computer and `api/live` in GitHub Actions, at one address, and both lack a sign-in
- **THEN** two are made, one named for this computer and one for GitHub

### Requirement: The person picks the account

Where the address names the account, the setup SHALL use that one. Where the
provider's answer holds one account, it SHALL use it and name it. Where it holds
several, it SHALL ask the person which, by name, once in a run for each
provider. Where it holds none, it SHALL make nothing there and say so.

#### Scenario: Two accounts

- **WHEN** `op` knows two accounts, and the address names none
- **THEN** the person picks one by its name before anything is listed as about to be made, and is asked once in the run

### Requirement: A key is tried at its provider before it is kept

Where the definition names a `try` for a key, the setup SHALL run it with the
key in its variable, for one it made and one a person pasted alike, before it
stores the key. One that this refuses SHALL not be stored, and SHALL be
asked for again with the provider's words, and nothing of the key in them.

#### Scenario: A wrong key pasted

- **WHEN** the person pastes a key that the provider does not know
- **THEN** the place holds nothing under its name, the setup says what the provider said, and asks again

#### Scenario: A key just made

- **WHEN** the provider made a key and refuses its first use for some seconds
- **THEN** the setup tries again for at most 30 seconds before it counts the key as refused

### Requirement: A session is timber's own and ends before the setup does

A session that the setup opens SHALL bear a name that no other run and no
sign-in of the person's has, and the setup SHALL close it, by that name, before
it ends. It SHALL keep a record of an open one on this computer, with no secret,
and the next run SHALL close each one recorded before it opens any. It SHALL
drop a record only once the session is closed or known to be gone.

#### Scenario: The person is signed in already

- **WHEN** the person's own `cf` is signed in, and the setup makes a key
- **THEN** after the setup their own sign-in is as it was, and timber's is ended

#### Scenario: A profile of the person's named as timber's are

- **WHEN** the person's `cf` holds a profile `timber-init`, and they refuse on the provider's page
- **THEN** that profile is as it was, and no run named it

#### Scenario: A run cut off

- **WHEN** a run was killed while its session was open, and the setup runs again
- **THEN** it closes that session first, also where nothing is missing

#### Scenario: One that is gone

- **WHEN** a record names a session that the provider's program no longer lists, and closing it fails
- **THEN** the record is dropped, the setup says nothing of it, and another session can be opened

#### Scenario: One that may be open

- **WHEN** a run was killed while the provider asked the person, and the next cannot reach the provider's program
- **THEN** the setup says that the session may be open, keeps its record, and does not exit 0

#### Scenario: One that does not close

- **WHEN** closing fails
- **THEN** the setup names the provider and the session, keeps its record, opens no other there, and does not exit 0

### Requirement: No value that the setup made is shown, written or passed

A value that a making run prints SHALL go from its output into the place or
where the deploy runs, and into no screen, file or argument. Words of a program
that hold it SHALL not be repeated.

#### Scenario: Every output read

- **WHEN** the setup makes a key and a sign-in, and one later step fails
- **THEN** no output of timber's, no file that it wrote and no argument that it passed holds either value

### Requirement: A making program is handed no other provider's secret

A run that makes a thing, and one that fetches its program, SHALL see no
variable of the shell's beside the few that every run sees, those that its own
definition names for it in `pass_env`, and those by which npm finds packages.

#### Scenario: A token of 1Password's beside Cloudflare's program

- **WHEN** the shell sets `OP_SERVICE_ACCOUNT_TOKEN` and `CLOUDFLARE_API_TOKEN`, and the setup makes a vault and a key
- **THEN** no run of `npm`, `cf` or `op` that makes them sees either

### Requirement: A making program runs outside the checkout at its named version

Each program SHALL run in an empty folder outside the checkout. One with no
`installer` SHALL be taken from the first entry of `PATH` that lies outside the
checkout, its links followed, and SHALL answer the version that the definition
names. One with an `installer` SHALL be fetched at that version. Where neither
can be had, the setup SHALL say what is missing and ask for the thing.

#### Scenario: A program in the checkout

- **WHEN** the checkout's `node_modules/.bin`, first on `PATH`, holds an `op`, and another stands outside
- **THEN** the one outside is run

#### Scenario: Another version

- **WHEN** the definition names `op` at `2.*`, and the one on `PATH` answers `1.12.0`
- **THEN** no vault is made, and the setup names `op`, both versions, and asks

### Requirement: No program is given a value as an argument

Before a key is made, asked for or, as the fingerprint key is, made in the
place, the setup SHALL read by the definition's `items` whether the place holds
an item of SecretSpec's name for it. Where one stands, or the items cannot be
read, the setup SHALL make, ask for and store no such key, and say which item to
delete, since SecretSpec changes an item that stands by a run that is given the
value as an argument.

#### Scenario: An item with no value

- **WHEN** the vault holds an item `secretspec/timber/default/CLOUDFLARE_KEY` with no value
- **THEN** the setup makes no key at Cloudflare, asks for none, names the item and the vault, says to delete it, and exits 1

### Requirement: What was made and not kept is named

Where the setup made a key or a sign-in and could not keep it, it SHALL say so,
name it as its provider lists it, with the account, and say to delete it there.
It SHALL not make another for that installation in the same run.

#### Scenario: A place that refuses the key

- **WHEN** Cloudflare made the key and 1Password refuses to store it
- **THEN** the setup names the key as Cloudflare lists it and its account, says to delete it, and counts it as missing

### Requirement: What a run was cut off at is named by the next

Before a key or a sign-in is made, the setup SHALL record on this computer,
with no value, the name and the account that its provider lists it by, and make
nothing that it cannot record. It SHALL drop the record once the thing is kept,
or known not to be made. The next run SHALL name each thing whose record a run
left, in its text and among the warnings of `--json`, until a run with a person
there named it.

#### Scenario: Cut off as the provider makes the key

- **WHEN** Ctrl-C ends the setup while `cf` makes the key, and `cf` goes on to its end
- **THEN** the next run makes another key, and says that an earlier run was cut off as it made the first, with its name and account at Cloudflare, and to delete the older of that name

#### Scenario: A cut run, and then `--json`

- **WHEN** a run was cut off as it made a sign-in, and `timber init --json` runs after it
- **THEN** its `warnings` name the sign-in, and the next run at a terminal names it too

### Requirement: A second run makes and asks nothing that stands

A run that finds the place, its keys, its sign-in and its address there SHALL
start no making program, have no provider ask the person by one, and ask
nothing. A run cut off SHALL be finished by the next, which makes only what is
still missing.

#### Scenario: All stands

- **WHEN** `timber init` made a whole place, and runs again
- **THEN** it asks nothing, makes nothing, and exits 0

#### Scenario: Cut off after the place

- **WHEN** a run ended after it made the vault, and before the key
- **THEN** the next lists the key and the sign-in alone, and makes both

### Requirement: A pasted key's account is the one that it reaches

Where `try` needs an account and no session was opened, the setup SHALL ask
the provider, with the pasted key, which accounts it reaches. Where the answer
is not one account, it SHALL ask the person for the account's id, which is
shown as it is typed, since it is no secret.

#### Scenario: One account

- **WHEN** the person pastes a key that reaches one account
- **THEN** the key is tried on that account, and no account is asked for

#### Scenario: A key that may not list accounts

- **WHEN** the provider names no account for the pasted key
- **THEN** the person is asked for the account's id once, and the key is tried on it
