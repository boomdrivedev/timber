# Spec Delta

## ADDED Requirements

### Requirement: Four commands hold the store for each act alone

Outside a job, `timber publish`, `timber follow`, `timber promote` and
`timber qualify` SHALL let go of the store, or of their socket to the
serving process, at the end of each act on it, and SHALL take a way to it
again at the next. So they SHALL hold no store while they build, sign,
call the registry or ask the landing for a check
(`a-call-that-can-wait-never-holds-a-queue`).

#### Scenario: A second command while a publish builds

- **WHEN** no serving process answers, `timber publish` has read `timber_local` and builds, signs or calls the registry, and a second command reads `timber_local`
- **THEN** the second command is answered at once, and the publish then records its version

#### Scenario: A second command while a qualify asks for a check

- **WHEN** no serving process answers, `timber qualify` has read `timber_local` and asks the landing to run a check, and a second command reads `timber_local`
- **THEN** the second command is answered at once

#### Scenario: Another promotion recorded meanwhile

- **WHEN** `timber promote` has read the head of `beta`, and another command appends a promotion to `beta` while the first signs its own
- **THEN** the first command's append is refused as not after the head, and the chain holds the other's promotion alone

#### Scenario: A job's publish

- **WHEN** `timber publish` runs in a job
- **THEN** it holds its store alone from its first act to its end

### Requirement: A recorded refusal holds no path of the computer

In every store, a `Refused` event SHALL hold a stand-in, such as
`<path>`, for each path of the computer and each secret in the refusing
source and in the words that the core hands the drive store verbatim,
since a drive that is local today sends its whole history once it joins a
cloud. The command SHALL print the words as they were said.

#### Scenario: A path in a synced store

- **WHEN** an act on the synced drive `d1` is refused with words that name `/Users/chuck/app`
- **THEN** the event of `timber_d1` holds the words with `<path>` in its place, and the command prints them whole

#### Scenario: A path in a store with no sync

- **WHEN** the same act is refused on the drive `local`
- **THEN** the event of `timber_local` holds the words with `<path>` in its place, and the command prints them whole

### Requirement: A publish's record names its layout's folder

In a store with no sync, a `Published` event SHALL name a layout by its
folder as it is, with no stand-in, since each reader of the version opens
the store that the event names.

#### Scenario: A layout named with a tilde

- **WHEN** a version is published on the drive `local` with `layout = "~/.local/share/timber/layout"`, and `timber status` and `timber apply` then run in another clone of the repository
- **THEN** status names the version in that layout, and the apply reads the version from it

### Requirement: A read of an event leaves out what its version lacks

timber SHALL read an event of its store without each property that the
event's version lacks, and SHALL hold the rest to the version, since a
version may gain a property (`a-released-schema-version-only-grows`). It
SHALL write no event with such a property.

#### Scenario: A channel's gate at version 1

- **WHEN** a `v1.Declared` event whose channel names a `policy` is written, and one is read
- **THEN** the write is refused naming the property, and the read gives the event without it

## MODIFIED Requirements

### Requirement: The serving process leads timber's stores

The host's one serving process SHALL lead timber's store for each drive
that a command asks of it, and sync it. Outside a GitHub Actions job, a
command SHALL ask the serving process for each act on a store, and SHALL
open the store alone, with no backend, only where no serving process
answers
(`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`),
and for its own length at most. In a job, a command SHALL hold the store
as `ci-job-sync` says.

#### Scenario: Two commands and the serving process

- **WHEN** the serving process runs, and two commands record a publish each in `timber_local` at once
- **THEN** both are recorded through the serving process, and neither command opens the store

#### Scenario: No serving process

- **WHEN** no serving process answers and `timber status` runs
- **THEN** status opens the store alone with no backend, and starts no serving process

#### Scenario: A serving process in a job

- **WHEN** in a GitHub Actions job a serving process answers, and `timber status --drive d1` reads the chain of `beta`
- **THEN** status does not ask the serving process, and opens `timber_d1` alone with the job's sync

### Requirement: Each refused act is a Refused event

Each refusal that a publish, a move, an apply or a signed policy's
record answers SHALL be one `v3.Refused` event naming the repository,
the act (`publish`, `promote`, `apply` or `policy`), and the branch, the
revision, the component, version, channel, installation and index where
the act names them, the refusing source, its words, and the moment. `accept` SHALL stay for events already written, and nothing
SHALL write it. An answer absent or unreadable SHALL record none.

#### Scenario: A publish refused

- **WHEN** a publish is refused because an output no verdict names, with the landing's words
- **THEN** the store holds one `v3.Refused` event of the act `publish` naming the revision, the source and its words

#### Scenario: The policy's move refused

- **WHEN** `timber follow` judges a version for `beta` whose artifact lacks a claim each version requires
- **THEN** the store holds one `v3.Refused` event of the act `promote` naming `beta`, the component, the version, the artifact and the claim found wanting

#### Scenario: A refusal of the act accept already written

- **WHEN** a store holds a `v1.Refused` event of the act `accept` that the gate wrote before
- **THEN** the store opens and reads the event as written, and no act records another of the act `accept`

#### Scenario: An apply unreadable

- **WHEN** apply cannot reach `srv`'s target
- **THEN** no `Refused` event is recorded

#### Scenario: A signed policy refused

- **WHEN** `timber policy --signed` is given a signed policy that a signer who is no counted approver signed
- **THEN** the store holds one `v3.Refused` event of the act `policy` naming the branch, the revision the signed policy names and the refusal's words
