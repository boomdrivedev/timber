## MODIFIED Requirements

### Requirement: Status needs no seam

`timber status` SHALL answer in any checkout of a repository, bound to
the landing, the policy and the keeper alone, by the host's bindings
file or, where the host has none, as 118 binds a host with no file, and
SHALL ask no store, signer or target (60). It SHALL take `--branch` (by
default `main`) for the channels, `--component` to narrow both parts,
`--revision` to narrow the record's part, `--drive`, and `--json`.

#### Scenario: Status from the installed binary

- **WHEN** the built binary runs `timber status --json` in a repository whose drive's store holds one publish of it, and whose head its landing has not landed
- **THEN** it prints that publish's component, version, revision and index's digest in the record's part, the landing's refusal of the head in the channels' part and the environments' part alike, and exits 0

#### Scenario: A broken bindings file

- **WHEN** the built binary runs `timber status --json` on a host whose bindings file is not well formed
- **THEN** the channels' part is unreadable naming the file with the parser's words, the record's part answers, and the exit is 0

#### Scenario: Status in no repository

- **WHEN** the built binary runs `timber status` in a directory that is no git repository
- **THEN** it exits 3 naming the directory

### Requirement: A host with no bindings file is bound to the defaults

A host with no bindings file SHALL be bound as 118 binds it, to the
given store, landing and its remote, signer and teller, and the keeper
of the drive's store (host-bindings), for `publish`, `verify`, `sync`,
`push`, `rebuild`, `promote` and `status` alike. Where the file is
there, each command SHALL be bound to the seams it names and the given
ones for the tables it leaves out, and render a broken file's
unreadable answer in its own form, as text or with `--json` (58, 59).

#### Scenario: Publish with nothing bound

- **WHEN** the built binary runs `timber publish HEAD` in a repository on a host with no bindings file, whose branch has not landed `HEAD`
- **THEN** it exits 1 refusing `HEAD` as not landed, no tag, layout, key or bindings file is written, and the drive's store holds the refusal

#### Scenario: Verify with nothing written

- **WHEN** the built binary runs `timber verify 0.1.0 --json` on a host with no bindings file and no given layout yet
- **THEN** it exits 3 unreadable naming the given layout's path, and no directory is made

#### Scenario: Several remotes and no origin

- **WHEN** the built binary runs `timber publish HEAD` on a host with no bindings file, in a checkout whose remotes are `github` and `gitlab`
- **THEN** it exits 3 naming both remotes and `[landing]` in the bindings file, and nothing is written

#### Scenario: A broken file as JSON

- **WHEN** the built binary runs `timber verify 0.1.0 --json` on a host whose bindings file is not well formed
- **THEN** it prints one JSON document saying unreadable, naming the file and carrying the parser's words, and exits 3

#### Scenario: Status with no file

- **WHEN** the built binary runs `timber status --json` on a host with no bindings file, in a repository whose drive's store holds one publish and one promotion of it
- **THEN** it prints that publish and the promoted channel, and exits 0

### Requirement: Rebuild takes a landed revision

`timber rebuild [revision]` SHALL take the landed revision whose
policy file declares the components, by default the local branch's
head, `--branch` (by default `main`), `--drive` and `--json`; it SHALL
be bound by the host's bindings file as verify is, never making the
store it names, and SHALL answer each publish and report it rebuilt as
recorded or held, or the refusal its record gave, appending no promotion
(57, 63).

#### Scenario: Rebuild after the record is deleted

- **WHEN** a version is published, the drive's store is deleted, and `timber rebuild --json` runs
- **THEN** it prints the version's publish as recorded, exits 0, and `timber status --json` then prints what it printed before the deletion

### Requirement: Promote is bound by the host's signing and ledger, or the givens

`timber promote` SHALL be bound by the host's bindings file, its
`[signing]` or, where it leaves it out or there is no file, the given
host key (118), and the keeper of the drive's store, never making the
store it is bound to.

#### Scenario: A promote with a ledger and a signer written

- **WHEN** `timber promote` runs on a host whose file names a `[signing]` signer
- **THEN** the promotion is signed by that signer and appended to the chain in the drive's store, and the store it is bound to is not made

### Requirement: Promote takes a version and a channel

`timber promote <version> --to <channel>` SHALL take the version,
bare of its component's prefix, the channel, `--from <version>` where
the asker expects the channel at a version, `--component` (needed only
where more than one is declared), `--branch` (by default `main`),
`--drive` and `--json`; `timber promote --back --to <channel>` SHALL
take no version and promote the version the channel's head moved from.

#### Scenario: A promotion as JSON

- **WHEN** `timber promote 0.2.0 --to stable --json` runs over the fakes for an accepted version
- **THEN** the printed JSON is the core's answer value for value, naming the claim's digest, and the exit is 0

#### Scenario: A stale start

- **WHEN** `timber promote 0.3.0 --to stable --from 0.1.0` runs while `stable` is at 0.2.0
- **THEN** it exits 1 naming 0.2.0 as where `stable` is

#### Scenario: A version and --back together

- **WHEN** `timber promote 0.2.0 --back --to stable` is run
- **THEN** it exits 2 naming the arguments it cannot take together, and the core is not asked

#### Scenario: A promote with no ledger or signing written

- **WHEN** `timber promote` runs on a host whose file names no `[signing]` and no `[landing]`, in a checkout whose one remote is `origin`
- **THEN** the promotion is signed by the given host key as the host's name and appended to the chain in `timber_local`, and nothing is pushed to `origin`

### Requirement: Publish tells the host's gate where the host binds it to

Where the bindings file binds `[gate] publish = {}`, or holds no
`[gate]` and so binds the host's default (118), `timber publish`
SHALL, after the core's publish has answered, tell the gate of each
version the answer offered, in the same run: the component, the version
and the index digest the answer names, told by a publish, the gate
signing as the host's `[signing]` signer (95, 108, 130).

#### Scenario: One host, beta moves in the same run

- **WHEN** the policy lets the host's signer claim both provenance and acceptance, `beta` follows each publish and requires acceptance from that signer, the file binds `[gate] publish = {}`, and `timber publish` offers version 0.2.0
- **THEN** the same run prints 0.2.0 accepted by the host, the acceptance saying the host accepted what it offered, and `beta` promoted to 0.2.0's index; the drive's chain for `beta` holds the promotion; and the exit code is 0

#### Scenario: A file with no gate table tells the gate the same way

- **WHEN** the policy and the file are as in the scenario above, except that the file holds no `[gate]`
- **THEN** the run's answer, its exit code, the acceptance attached and `beta`'s chain are the same as with `[gate] publish = {}`

#### Scenario: Two landings, beta follows both

- **WHEN** two revisions land one after the other and `timber publish` runs after each on that one host
- **THEN** `beta` is at the second version, its chain holds two promotions, the second naming the first as its predecessor, and no other process ran

#### Scenario: The gate refuses what the host offered

- **WHEN** the file binds `[gate] publish = {}` and the policy does not let the host's signer claim acceptance
- **THEN** the version is offered, the gate's answer refuses it naming the first artifact and the claim found wanting, nothing is attached, `beta` does not move, the drive's store holds the refusal, and the exit code is that of a refusal

#### Scenario: A channel held

- **WHEN** the gate accepts the version and `beta`'s own policy requires a claim the version does not carry
- **THEN** the version is accepted, the answer for `beta` is held naming the claim, and the exit code is that of a refusal

#### Scenario: Accepted with no ledger bound

- **WHEN** the file binds `[gate] publish = {}` and no `[ledger]`, and `beta` follows each publish
- **THEN** the version is accepted and `beta` is promoted to its index, its chain held in the drive's store

#### Scenario: Unchanged is not told

- **WHEN** the publish answers a component unchanged since its last release
- **THEN** the gate is not asked, and that component's answer carries no gate answer

#### Scenario: The JSON answer carries the gate's

- **WHEN** `timber publish --json` tells the gate of 0.2.0 and the gate accepts it
- **THEN** the component's entry holds the publish's answer as before and a `gate` member holding the gate's answer, value for value as the core's gate answers it

## ADDED Requirements

### Requirement: Each command that records or reads takes its drive

`publish`, `promote`, `apply`, `rebuild` and `status` SHALL each take
their drive from `--drive`, else `TIMBER_DRIVE`, else `local`, and each
other command that the keeper binds SHALL take its drive from
`TIMBER_DRIVE`, else `local`. Each of the five SHALL answer which drive
it read or recorded in where its binding was made: last in its text, and
with `--json` as a member `drive` of its document.

#### Scenario: A drive from the environment

- **WHEN** `TIMBER_DRIVE=d1 timber status --json` runs
- **THEN** its answer's `drive` is `d1`, read from the store `timber_d1`

#### Scenario: A drive named on the command line

- **WHEN** `timber status --drive d1 --json` runs with `TIMBER_DRIVE` naming another drive
- **THEN** its answer's `drive` is `d1`, and its member `store` is `timber_d1`
