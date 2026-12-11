## ADDED Requirements

### Requirement: An installation's `address` is one https URL, carried as written

An installation's `address` SHALL be text naming one https URL where the
installation answers, and the profile SHALL answer it with the
installation exactly as written, never put into another form
(`an-installations-address-is-declared-in-its-policy`). Each installation
SHALL carry its own address, and the profile SHALL compare no
installation's address with another's.

#### Scenario: An address carried as written

- **WHEN** the file declares `web`, and `[installations.web.staging]` names `channel = "beta"` and `address = "https://staging.acme.example"`
- **THEN** the installations answer `staging` of `web` with the address `https://staging.acme.example`, as written, with no `/` added

#### Scenario: An address with a port, a path and a query

- **WHEN** `[installations.site]` names `channel = "stable"` and `address = "https://acme.example:8443/app?tenant=demo"`
- **THEN** the installations answer `site` with the address `https://acme.example:8443/app?tenant=demo`, as written

#### Scenario: Two installations of one component, each at its own address

- **WHEN** the file declares `web`, `[installations.web.staging]` names `channel = "beta"` and `address = "https://staging.acme.example"`, and `[installations.web.demo]` names `channel = "stable"` and `address = "https://demo.acme.example"`
- **THEN** the installations answer `demo` of `web` at `https://demo.acme.example` and `staging` of `web` at `https://staging.acme.example`

### Requirement: An installation that writes no `address` has none

An installation whose table writes no `address` SHALL be read as written,
and the installations answer SHALL carry it with no address, never one
the profile made from its name, its target or the repository.

#### Scenario: A file from before `address`

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`, and no `address`
- **THEN** the installations answer `site` with its target and no address

### Requirement: An `address` outside its form is unreadable

An `address` that is no text, that does not start `https://`, that holds
a space or a control character, that does not parse as a URL with a
host, or that names a user or a password SHALL make the channels and the
installations unreadable, naming the installation's table and `address`,
saying that an address is one https URL with a host and no user or
password, and never repeating the address as written
(`no-credential-in-the-repository`).

#### Scenario: Two addresses in a list

- **WHEN** `[installations.site]` names `address = ["https://a.acme.example", "https://b.acme.example"]`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`, saying an address is one https URL with a host and no user or password

#### Scenario: An address over http

- **WHEN** `[installations.site]` names `address = "http://site.acme.example"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address with no scheme

- **WHEN** `[installations.site]` names `address = "site.acme.example"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address holding a space

- **WHEN** `[installations.site]` names `address = "https://site.acme.example/a b"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address with no host

- **WHEN** `[installations.site]` names `address = "https://"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address that is no URL

- **WHEN** `[installations.site]` names `address = "https://[::1"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`

#### Scenario: An address holding a password

- **WHEN** `[installations.site]` names `address = "https://deploy:hunter2@site.acme.example"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `address`, and the words hold no `hunter2`

## MODIFIED Requirements

### Requirement: The installations' words are read

An installation's keys SHALL be C.10's words, `runs` and `address`, and
no others: its `channel`, `policy` (`auto` or `manual`, `auto` where
unwritten), `after`, a list of installation names of the same component,
`target`, `runs`, what runs its apply (`an-apply-runs-wherever-the-operator-binds-it`),
`address`, and, where the installation is manual, `approvers`, the
signers that may say yes, read as a channel's `approvers` is (C.10, as
ruled at boomdrivedev/blueprints 088430c).

#### Scenario: An installation naming its target

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming what runs its apply

- **WHEN** `[installations.site]` names `channel = "stable"`, `target.nix_cache = { attic = "fleet:site" }` and `runs = { kind = "timber/apply" }`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming its address

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `address = "https://site.acme.example"`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation with a target's own key

- **WHEN** `[installations.site]` names `channel = "stable"` and `bucket = "example-site"`
- **THEN** the channels are unreadable naming `[installations.site]` and `bucket`, and saying a target's settings sit in the target's table

#### Scenario: A target naming two profiles

- **WHEN** `[installations.site]` names `channel = "stable"` and a `target` table with the keys `nix_cache` and `bucket`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `target`

#### Scenario: A target whose profile names no table

- **WHEN** `[installations.site]` names `target = { nix_cache = "fleet:site" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `target`

#### Scenario: Approvers in a manual installation's table

- **WHEN** `[signers.ci]` is declared and `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["ci"]`
- **THEN** the channels answer lists `prod` bound to `stable`, and the policy for `prod` names `ci` as the one signer that may ask

#### Scenario: Approvers on an installation that moves on its own

- **WHEN** `[installations.site]` names `channel = "stable"` and `approvers = ["ci"]`, and no `policy`
- **THEN** the channels are unreadable naming `[installations.site]` and `approvers`

#### Scenario: An unknown policy word

- **WHEN** `[installations.prod]` names `policy = "sometimes"`
- **THEN** the channels are unreadable naming `[installations.prod]` and `sometimes`

### Requirement: An installation's words outside C.10 are unreadable

Any `policy` but `auto` or `manual`, or a `channel` the file does not
declare, give or make, SHALL be unreadable naming the table.
`approvers` on an installation that is not manual SHALL be unreadable
naming the table and the key, since no one says yes to it. Any key but
`channel`, `policy`, `after`, `target`, `runs`, `address` and `approvers`
SHALL be unreadable naming the table and the key, since a target's own
settings sit in the target's table and nowhere else (C.10).

#### Scenario: A channel the file does not give

- **WHEN** `[installations.site]` names `channel = "nightly"`, which the file neither declares, gives nor makes
- **THEN** the channels are unreadable naming `[installations.site]`

#### Scenario: A workflow named beside the installation's words

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `workflow = "deploy.yml"`
- **THEN** the channels are unreadable naming `[installations.site]` and `workflow`

#### Scenario: A domain named beside the installation's address

- **WHEN** `[installations.site]` names `channel = "stable"`, `address = "https://site.acme.example"` and `domain = "site.acme.example"`
- **THEN** the channels are unreadable naming `[installations.site]` and `domain`
