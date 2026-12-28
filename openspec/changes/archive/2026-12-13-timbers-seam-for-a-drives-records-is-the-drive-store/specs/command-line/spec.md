## RENAMED Requirements

- FROM: `### Requirement: Publish prints the policy it handed the keeper`
- TO: `### Requirement: Publish prints the policy it handed the drive store`

## MODIFIED Requirements

### Requirement: Status needs no seam

`timber status` SHALL answer in any checkout of a repository, bound to
the landing, the policy and the drive store alone, by the host's bindings
file or, where the host has none, as 118 binds a host with no file, and
SHALL ask no store, signer or target (60). It SHALL take `--branch` (by
default `main`) for the channels, `--component` to narrow both parts,
`--revision` to narrow the record's part, `--drive`, and `--json`.

#### Scenario: Status from the installed binary

- **WHEN** the built binary runs `timber status --json` in a repository whose drive's store holds one publish of it, and whose head its landing has not landed
- **THEN** it prints that publish's component, version, revision and index's digest in the record's part, the landing's refusal of the head in the channels' part and the installations' part alike, and exits 0

#### Scenario: A broken bindings file

- **WHEN** the built binary runs `timber status --json` on a host whose bindings file is not well formed
- **THEN** the channels' part is unreadable naming the file with the parser's words, the record's part answers, and the exit is 0

#### Scenario: Status in no repository

- **WHEN** the built binary runs `timber status` in a directory that is no git repository
- **THEN** it exits 3 naming the directory

### Requirement: A host with no bindings file is bound to the defaults

A host with no bindings file SHALL be bound as 118 binds it, to the
given store, landing and its remote, and signer, and the drive store of the
drive's store (host-bindings), for `publish`, `verify`, `sync`, `push`,
`rebuild`, `promote`, `follow` and `status` alike. Where the file is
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

### Requirement: Promote is bound by the host's bindings and signs nothing

`timber promote` SHALL be bound by the host's bindings file or the
givens: the landing, the policy, the store opened and never made, the
drive store of the drive's store, and every signer profile verify-only. It
SHALL sign nothing, and SHALL read and make no host key (118,
`only-the-gate-accepts-or-promotes`).

#### Scenario: A promote with a ledger and a signer written

- **WHEN** `timber promote --signed` runs with a move a member signed on a host whose file names a `[signing]` signer
- **THEN** the move is appended to the chain in the drive's store, that signer signs nothing, and the store it is bound to is not made

### Requirement: Policy is bound as status is, writes nothing, and exits 0 when it answers

`timber policy` SHALL be bound as status is, asking the landing, the
policy and the drive store's signed policies. It SHALL also bind each signer
profile to verify alone, which opens no connection for a member's
listing. Without `--signed` it SHALL write nothing (60, core.32). It SHALL
exit 0 whenever an answer is made, and with the answer's own code where
the branch's head cannot be resolved or has not landed.

#### Scenario: Policy asks nothing else

- **WHEN** `timber policy` runs on a host whose bindings file names a store and a signer
- **THEN** it asks the store nothing, signs nothing, writes nothing, and exits 0

#### Scenario: A store that cannot be reached

- **WHEN** `timber policy` runs while the drive store answers the signed policies as last read
- **THEN** it shows each channel's counted approvers as read, saying when the signed policies were last read, and exits 0

### Requirement: Each command that records or reads takes its drive

`publish`, `promote`, `follow`, `apply`, `rebuild` and `status` SHALL
each take their drive from `--drive`, else `TIMBER_DRIVE`, else `local`,
and each other command that the drive store binds SHALL take its drive from
`TIMBER_DRIVE`, else `local`. Each of the six SHALL answer which drive
it read or recorded in where its binding was made: last in its text, and
with `--json` as a member `drive` of its document.

#### Scenario: A drive from the environment

- **WHEN** `TIMBER_DRIVE=d1 timber status --json` runs
- **THEN** its answer's `drive` is `d1`, read from the store `timber_d1`

#### Scenario: A drive named on the command line

- **WHEN** `timber status --drive d1 --json` runs with `TIMBER_DRIVE` naming another drive
- **THEN** its answer's `drive` is `d1`, and its member `store` is `timber_d1`

#### Scenario: Follow records in the drive it names

- **WHEN** `timber follow 0.2.0 --drive d1 --json` runs with `TIMBER_DRIVE` naming another drive, and moves `beta`
- **THEN** `beta`'s promotion is appended to the chain in the store `timber_d1`, and its answer's `drive` is `d1`

### Requirement: Publish prints the policy it handed the drive store

`timber publish` SHALL print, after the root's line and before the
components, one line naming the landed revision and how many
installations and channels its policy declares, or the policy's answer
where it handed the drive store none; and with `--json`, the core's answer as
its member `policy` (57).

#### Scenario: The policy's line

- **WHEN** `timber publish` offers `0.2.0` of a revision whose policy declares two installations and three channels
- **THEN** a line before `0.2.0`'s names the revision, two installations and three channels, and `--json` holds the policy as `policy`, value for value
